use std::sync::Arc;

use anyhow::ensure;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use blueprint::Bounds;
use extraction::{polygon, suggest_heights};
use tokio::task::spawn_blocking;

use super::{Jobs, WORKERS, lookup};

type Error = (StatusCode, String);

pub(super) async fn suggest(
    State(jobs): State<Jobs>,
    Path((id, index)): Path<(String, usize)>,
    Json((bounds, points)): Json<(Bounds, Vec<polygon::Point>)>,
) -> Result<Json<[i32; 2]>, Error> {
    let job = lookup(&jobs, &id).map_err(|status| (status, "Open the world again.".into()))?;
    let source = job
        .source
        .lock()
        .unwrap()
        .clone()
        .filter(|s| index < s.worlds().len())
        .ok_or((StatusCode::CONFLICT, "Choose a world again.".into()))?;
    let retry = || {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "Could not suggest heights. Redraw the outline or enter heights.".into(),
        )
    };
    let permit = WORKERS.acquire().await.map_err(|_| retry())?;
    // when the browser cancels, release the worker at the next chunk boundary
    let request = Arc::new(());
    let active = Arc::downgrade(&request);
    let result = spawn_blocking(move || {
        let _permit = permit;
        suggest_heights(bounds, &points, |area| {
            source.crop(index, area, |_| {
                ensure!(active.strong_count() > 0, "Cancelled");
                job.check()
            }).map_err(|why| {
                if active.strong_count() != 0 {
                    eprintln!("{}", serde_json::json!({"event":"height_scan_failed","error":format!("{why:#}")}));
                }
                "Could not read the ground here. Adjust the outline or enter heights.".to_owned()
            })
        })
    })
    .await
    .map_err(|_| retry())?;
    result
        .map(Json)
        .map_err(|message| (StatusCode::UNPROCESSABLE_ENTITY, message))
}
