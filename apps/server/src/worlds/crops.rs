use std::sync::Arc;

use anyhow::ensure;
use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use blueprint::{Bounds, CropStatus, MaterialRequest, Selection, Volume};
use extraction::polygon;
use tokio::task::spawn_blocking;

use super::{Jobs, WORKERS, lookup};
mod saves;
mod terrain;

#[derive(Default)]
pub(super) struct Workspace {
    version: Option<blueprint::JavaVersion>,
    revision: u32,
    status: Option<CropStatus>,
    volume: Option<Arc<Volume>>,
    selection: Arc<Selection>,
    source: String,
    saved: Option<blueprint::Saved>,
    sequence: u32,
    detection: Option<terrain::Pass>,
}

impl Workspace {
    fn reading(&self, revision: u32) -> bool {
        self.revision == revision && matches!(self.status, Some(CropStatus::Reading(_)))
    }

    fn cancel(&mut self, revision: u32) {
        if self.revision <= revision {
            self.revision = revision;
            self.status = Some(CropStatus::Cancelled);
            self.volume = None;
            self.selection = Arc::default();
            self.detection = None;
        }
    }
}

pub(super) fn routes() -> Router<Jobs> {
    Router::new()
        .merge(saves::routes())
        .merge(terrain::routes())
        .route("/api/worlds/{id}/crops/{revision}/models", get(models))
        .route(
            "/api/worlds/{id}/crops/{revision}/materials",
            post(materials),
        )
        .route(
            "/api/worlds/{id}/crops/{revision}",
            post(start).get(status).delete(cancel),
        )
        .route("/api/worlds/{id}/crops/{revision}/data", get(data))
}

#[derive(serde::Deserialize)]
struct Request(usize, Bounds, #[serde(default)] Vec<polygon::Point>);

async fn start(
    State(jobs): State<Jobs>,
    Path((id, revision)): Path<(String, u32)>,
    Json(Request(index, bounds, points)): Json<Request>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    bounds
        .validate()
        .map_err(|why| (StatusCode::UNPROCESSABLE_ENTITY, why))?;
    if !points.is_empty() {
        polygon::validate(bounds, &points)
            .map_err(|why| (StatusCode::UNPROCESSABLE_ENTITY, why))?;
    }
    let job = lookup(&jobs, &id).map_err(|s| (s, "This world has closed. Open it again."))?;
    let source = job
        .source
        .lock()
        .unwrap()
        .clone()
        .filter(|s| index < s.worlds().len())
        .ok_or((
            StatusCode::CONFLICT,
            "Choose a world before selecting a build.",
        ))?;
    {
        let mut current = job.crop.lock().unwrap();
        if revision <= current.revision {
            return Err((StatusCode::CONFLICT, "This selection has changed."));
        }
        *current = Workspace {
            version: Some(source.worlds()[index].version),
            revision,
            status: Some(CropStatus::Reading(0)),
            volume: None,
            source: source.worlds()[index].name.chars().take(128).collect(),
            ..Default::default()
        };
    }
    tokio::spawn(async move {
        let Ok(permit) = WORKERS.acquire().await else {
            return;
        };
        let worker = job.clone();
        let result = spawn_blocking(move || {
            let _permit = permit;
            let volume = source.crop(index, bounds, |n| {
                worker.check()?;
                let mut current = worker.crop.lock().unwrap();
                ensure!(current.reading(revision), "Cancelled");
                current.status = Some(CropStatus::Reading(n));
                Ok(())
            })?;
            let selection = if points.is_empty() {
                Selection::new(&volume)
            } else {
                polygon::selection(&volume, &points).map_err(anyhow::Error::msg)?
            };
            Ok::<_, anyhow::Error>((volume, selection))
        })
        .await;
        let mut current = job.crop.lock().unwrap();
        if !current.reading(revision) {
            return;
        }
        current.status = Some(match result {
            Ok(Ok((volume, selection))) => {
                current.selection = Arc::new(selection);
                current.volume = Some(Arc::new(volume));
                CropStatus::Ready
            }
            Ok(Err(reason)) => CropStatus::Failed(format!("{reason:#}")),
            Err(_) => {
                CropStatus::Failed("Cannot prepare the selection. Try a smaller area.".into())
            }
        });
    });
    Ok(StatusCode::ACCEPTED)
}

async fn status(
    State(jobs): State<Jobs>,
    Path((id, revision)): Path<(String, u32)>,
) -> Result<Json<CropStatus>, StatusCode> {
    let job = lookup(&jobs, &id)?;
    let current = job.crop.lock().unwrap();
    if current.revision != revision {
        return Err(StatusCode::CONFLICT);
    }
    Ok(Json(current.status.clone().ok_or(StatusCode::NOT_FOUND)?))
}

async fn cancel(
    State(jobs): State<Jobs>,
    Path((id, revision)): Path<(String, u32)>,
) -> Result<StatusCode, StatusCode> {
    lookup(&jobs, &id)?.crop.lock().unwrap().cancel(revision);
    Ok(StatusCode::NO_CONTENT)
}

async fn data(
    State(jobs): State<Jobs>,
    Path((id, revision)): Path<(String, u32)>,
) -> Result<Response, StatusCode> {
    let job = lookup(&jobs, &id)?;
    let volume = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision {
            return Err(StatusCode::CONFLICT);
        }
        current.volume.clone().ok_or(StatusCode::CONFLICT)?
    };
    let permit = WORKERS
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let result = spawn_blocking(move || {
        let _permit = permit;
        volume.encode()
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(match result {
        Ok(data) => data.into_response(),
        Err(reason) => (StatusCode::UNPROCESSABLE_ENTITY, reason).into_response(),
    })
}

async fn models(
    State(jobs): State<Jobs>,
    Extension(game): Extension<crate::game::Game>,
    Path((id, revision)): Path<(String, u32)>,
) -> Result<Response, StatusCode> {
    let job = lookup(&jobs, &id)?;
    let (version, volume) = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision {
            return Err(StatusCode::CONFLICT);
        }
        (
            current.version.ok_or(StatusCode::CONFLICT)?,
            current.volume.clone().ok_or(StatusCode::CONFLICT)?,
        )
    };
    let data = game.data(version).await?;
    let session = data.session.simple().to_string();
    let permit = WORKERS
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let result = spawn_blocking(move || {
        let _permit = permit;
        let models = data.client.bake(&volume, || {
            job.check()?;
            let current = job.crop.lock().unwrap();
            ensure!(
                current.revision == revision && current.volume.is_some(),
                "This crop has closed."
            );
            Ok(())
        })?;
        models.encode().map_err(anyhow::Error::msg)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(match result {
        Ok(data) => ([("x-bluecrafting-assets", session)], data).into_response(),
        Err(reason) => (StatusCode::UNPROCESSABLE_ENTITY, format!("{reason:#}")).into_response(),
    })
}

async fn materials(
    State(jobs): State<Jobs>,
    Extension(game): Extension<crate::game::Game>,
    Path((id, revision)): Path<(String, u32)>,
    Json(request): Json<MaterialRequest>,
) -> Result<Response, StatusCode> {
    let job = lookup(&jobs, &id)?;
    let (version, volume, selection) = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision {
            return Err(StatusCode::CONFLICT);
        }
        (
            current.version.ok_or(StatusCode::CONFLICT)?,
            current.volume.clone().ok_or(StatusCode::CONFLICT)?,
            current.selection.clone(),
        )
    };
    let data = game.data(version).await?;
    let permit = WORKERS
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let result = spawn_blocking(move || {
        let _permit = permit;
        materials::count(
            &volume,
            &selection,
            &data.client,
            data.recipes(),
            request,
            || {
                job.check()?;
                let current = job.crop.lock().unwrap();
                ensure!(
                    current.revision == revision
                        && current.volume.is_some()
                        && Arc::ptr_eq(&selection, &current.selection),
                    "The selection changed. Reopen Materials."
                );
                Ok(())
            },
        )
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(match result {
        Ok(report) => Json(report).into_response(),
        Err(reason) => (StatusCode::UNPROCESSABLE_ENTITY, format!("{reason:#}")).into_response(),
    })
}
