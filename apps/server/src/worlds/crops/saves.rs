use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    routing::{get, post},
};
use blueprint::{OpenBuild, Opening, Rename, SaveRequest, Saved, Selection};
use tokio::task::spawn_blocking;

use super::Workspace;
use crate::{
    library::{Draft, Error, Library, Reply, STALE},
    worlds::{Jobs, WORKERS, lookup, register},
};

const CLOSED: Error = (
    StatusCode::CONFLICT,
    "This crop has closed. Unsaved changes cannot be saved. Reopen the build or world.",
);
const BUSY: Error = (
    StatusCode::SERVICE_UNAVAILABLE,
    "Cannot update this selection. Try again.",
);

pub(super) fn routes() -> Router<Jobs> {
    Router::new()
        .route("/api/builds/{id}/open", post(open))
        .route("/api/builds/{id}/rename", post(rename))
        .route(
            "/api/worlds/{id}/crops/{revision}/selection",
            get(selection),
        )
        .route(
            "/api/worlds/{id}/crops/{revision}/selection/{sequence}",
            post(edit).layer(DefaultBodyLimit::max(
                blueprint::MAX_BLOCKS as usize + blueprint::DECORATION_LIMIT,
            )),
        )
        .route("/api/worlds/{id}/crops/{revision}/save", post(save))
}

async fn open(
    State(jobs): State<Jobs>,
    Extension(library): Extension<Library>,
    Path(id): Path<String>,
) -> Reply<Json<OpenBuild>> {
    let (saved, draft) = library.open(&id).await?;
    let workspace = Workspace {
        version: Some(draft.version),
        revision: 1,
        status: Some(blueprint::CropStatus::Ready),
        source: draft.source.clone(),
        saved: Some(saved.clone()),
        volume: Some(draft.volume),
        selection: draft.selection,
        sequence: 0,
        detection: None,
    };
    let (job, _) = register(&jobs, Opening::Worlds(vec![], vec![]), workspace)?;
    Ok(Json(OpenBuild {
        version: draft.version,
        job,
        saved,
        source: draft.source,
    }))
}

async fn selection(
    State(jobs): State<Jobs>,
    Path((id, revision)): Path<(String, u32)>,
) -> Reply<Vec<u8>> {
    let job = lookup(&jobs, &id).map_err(|_| CLOSED)?;
    let selection = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision || current.volume.is_none() {
            return Err(CLOSED);
        }
        current.selection.clone()
    };
    spawn_blocking(move || selection.bytes().to_vec())
        .await
        .map_err(|_| BUSY)
}

async fn edit(
    State(jobs): State<Jobs>,
    Path((id, revision, sequence)): Path<(String, u32, u32)>,
    bytes: Bytes,
) -> Reply<StatusCode> {
    let job = lookup(&jobs, &id).map_err(|_| CLOSED)?;
    let _guard = job.commit.lock().await;
    let (volume, original) = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision || current.sequence >= sequence {
            return Err(CLOSED);
        }
        (
            current.volume.clone().ok_or(CLOSED)?,
            current.selection.clone(),
        )
    };
    let permit = WORKERS.acquire().await.map_err(|_| BUSY)?;
    let selection = spawn_blocking(move || {
        let _permit = permit;
        let updated = Selection::decode(bytes.into(), &volume)?;
        if !original.same_footprint(&updated) {
            return Err("The original footprint must be preserved.");
        }
        Ok(updated)
    })
    .await
    .map_err(|_| BUSY)?
    .map_err(|err| (StatusCode::UNPROCESSABLE_ENTITY, err))?;
    let mut current = job.crop.lock().unwrap();
    if current.revision != revision || current.volume.is_none() {
        return Err(CLOSED);
    }
    if let Some(pass) = &mut current.detection {
        pass.cancel();
    }
    current.sequence = sequence;
    current.selection = Arc::new(selection);
    Ok(StatusCode::NO_CONTENT)
}

async fn save(
    State(jobs): State<Jobs>,
    Extension(library): Extension<Library>,
    Path((id, revision)): Path<(String, u32)>,
    Json(req): Json<SaveRequest>,
) -> Reply<Json<Saved>> {
    let job = lookup(&jobs, &id).map_err(|_| CLOSED)?;
    let _guard = job.commit.lock().await;
    let (draft, previous) = {
        let current = job.crop.lock().unwrap();
        if current.revision != revision || current.sequence != req.selection {
            return Err(CLOSED);
        }
        if current.saved.as_ref().map(|s| &s.token) != req.token.as_ref() {
            return Err(STALE);
        }
        (
            Draft {
                version: current.version.ok_or(CLOSED)?,
                volume: current.volume.clone().ok_or(CLOSED)?,
                selection: current.selection.clone(),
                source: current.source.clone(),
            },
            current.saved.clone(),
        )
    };
    let target = if req.copy { None } else { previous.as_ref() };
    let saved = library
        .save(draft, &req.name, target, req.thumbnail)
        .await?;
    let mut current = job.crop.lock().unwrap();
    if current.revision == revision && current.volume.is_some() {
        current.saved = Some(saved.clone());
    }
    Ok(Json(saved))
}

async fn rename(
    State(jobs): State<Jobs>,
    Extension(library): Extension<Library>,
    Path(id): Path<String>,
    Json(req): Json<Rename>,
) -> Reply<Json<Saved>> {
    let Some(handle) = req.job else {
        return library.rename(&id, &req.token, &req.name).await.map(Json);
    };
    let job = lookup(&jobs, &handle).map_err(|_| CLOSED)?;
    let _guard = job.commit.lock().await;
    let valid = |state: &Workspace| {
        state
            .saved
            .as_ref()
            .is_some_and(|s| s.id == id && s.token == req.token)
    };
    if !valid(&job.crop.lock().unwrap()) {
        return Err(STALE);
    }
    let saved = library.rename(&id, &req.token, &req.name).await?;
    let mut current = job.crop.lock().unwrap();
    if valid(&current) {
        current.saved = Some(saved.clone());
    }
    Ok(Json(saved))
}
