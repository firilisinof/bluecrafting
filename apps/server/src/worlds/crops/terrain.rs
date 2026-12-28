use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use blueprint::{DetectionStatus, Selection};
use tokio::{sync::Semaphore, task::spawn_blocking};

use super::{Jobs, Workspace, lookup};
use crate::library::{Error, Reply};

// bound scratch memory independently of map and model work
static DETECTORS: Semaphore = Semaphore::const_new(2);
type Key = (String, u32, u32);
const STALE: Error = (
    StatusCode::CONFLICT,
    "The selection changed. Detect terrain again.",
);

pub(super) fn routes() -> Router<Jobs> {
    Router::new()
        .route(
            "/api/worlds/{id}/crops/{revision}/terrain/{pass}",
            post(start).get(status).delete(cancel),
        )
        .route(
            "/api/worlds/{id}/crops/{revision}/terrain/{pass}/result",
            get(result),
        )
}

pub(super) struct Pass {
    id: u32,
    status: DetectionStatus,
    proposal: Option<Selection>,
}

impl Pass {
    pub fn cancel(&mut self) {
        self.status = DetectionStatus::Cancelled;
        self.proposal = None;
    }
}

impl Workspace {
    fn pass(&mut self, revision: u32, pass: u32) -> Reply<&mut Pass> {
        if self.revision != revision || self.volume.is_none() {
            return Err(STALE);
        }
        self.detection
            .as_mut()
            .filter(|p| p.id == pass)
            .ok_or(STALE)
    }

    fn running(&mut self, revision: u32, pass: u32) -> Reply<&mut Pass> {
        let p = self.pass(revision, pass)?;
        matches!(p.status, DetectionStatus::Running(_))
            .then_some(p)
            .ok_or(STALE)
    }
}

async fn start(
    State(jobs): State<Jobs>,
    Path((id, revision, pass)): Path<Key>,
    Json(sequence): Json<u32>,
) -> Reply<StatusCode> {
    let job = lookup(&jobs, &id).map_err(|_| STALE)?;
    let (volume, previous) = {
        let mut crop = job.crop.lock().unwrap();
        if crop.revision != revision
            || sequence != crop.sequence
            || crop.detection.as_ref().is_some_and(|p| p.id >= pass)
        {
            return Err(STALE);
        }
        let volume = crop.volume.clone().ok_or(STALE)?;
        crop.detection = Some(Pass {
            id: pass,
            status: DetectionStatus::Running(0),
            proposal: None,
        });
        (volume, Arc::clone(&crop.selection))
    };
    tokio::spawn(async move {
        let worker = job.clone();
        let outcome = async move {
            let permit = DETECTORS.acquire().await.ok()?;
            spawn_blocking(move || {
                let _permit = permit;
                extraction::detect(&volume, &previous, |percent| {
                    worker.check().map_err(|_| STALE)?;
                    worker.crop.lock().unwrap().running(revision, pass)?.status =
                        DetectionStatus::Running(percent);
                    Ok::<_, Error>(())
                })
                .ok()
            })
            .await
            .ok()?
        }
        .await;
        let mut current = job.crop.lock().unwrap();
        if let Ok(p) = current.running(revision, pass) {
            p.status = if outcome.is_some() {
                DetectionStatus::Ready
            } else {
                DetectionStatus::Failed
            };
            p.proposal = outcome;
        }
    });
    Ok(StatusCode::ACCEPTED)
}

async fn status(
    State(jobs): State<Jobs>,
    Path((id, revision, pass)): Path<Key>,
) -> Reply<Json<DetectionStatus>> {
    let job = lookup(&jobs, &id).map_err(|_| STALE)?;
    let mut crop = job.crop.lock().unwrap();
    Ok(Json(crop.pass(revision, pass)?.status.clone()))
}

// the browser accepts a proposal before committing it as a new selection revision
async fn result(State(jobs): State<Jobs>, Path((id, revision, pass)): Path<Key>) -> Reply<Vec<u8>> {
    let job = lookup(&jobs, &id).map_err(|_| STALE)?;
    let mut crop = job.crop.lock().unwrap();
    let proposal = crop.pass(revision, pass)?.proposal.take().ok_or(STALE)?;
    Ok(proposal.into_bytes())
}

async fn cancel(
    State(jobs): State<Jobs>,
    Path((id, revision, pass)): Path<Key>,
) -> Reply<StatusCode> {
    let job = lookup(&jobs, &id).map_err(|_| STALE)?;
    let mut crop = job.crop.lock().unwrap();
    if crop.revision == revision && crop.detection.as_ref().is_none_or(|p| p.id <= pass) {
        // remember the id even if the DELETE arrived before the POST
        crop.detection = Some(Pass {
            id: pass,
            status: DetectionStatus::Cancelled,
            proposal: None,
        });
    }
    Ok(StatusCode::NO_CONTENT)
}
