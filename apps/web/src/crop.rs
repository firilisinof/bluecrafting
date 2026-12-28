use std::sync::Arc;

use blueprint::{CropStatus, Volume};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};

use crate::footprint::Outline;

use crate::{Ui, check_response, get, send};

#[derive(Clone, Copy)]
pub struct Crop {
    pub requested: StoredValue<Option<Outline>>,
    pub progress: RwSignal<Option<u8>>,
    pub error: RwSignal<Option<String>>,
    pub ready: RwSignal<Option<Arc<Volume>>>,
    pub revision: RwSignal<u32>,
    path: StoredValue<String>,
    world: usize,
    ui: Ui,
}

impl Crop {
    pub fn new(ui: Ui, world: usize) -> Self {
        Self {
            requested: StoredValue::new(None),
            progress: RwSignal::new(None),
            error: RwSignal::new(None),
            ready: RwSignal::new(None),
            revision: RwSignal::new(0),
            path: StoredValue::new(format!(
                "/api/worlds/{}/crops",
                ui.job.get_untracked().unwrap()
            )),
            world,
            ui,
        }
    }

    pub fn path(self, id: u32) -> String {
        self.path.with_value(|path| format!("{path}/{id}"))
    }

    pub fn retry(self) {
        if let Some(bounds) = self.requested.get_value() {
            self.issue(bounds, true);
        }
    }

    pub fn start(self, bounds: Outline) {
        self.issue(bounds, false)
    }

    fn issue(self, bounds: Outline, refresh: bool) {
        self.cancel();
        let id = self
            .ui
            .crop_id
            .try_update(|id| {
                *id += 1;
                *id
            })
            .unwrap();
        self.requested.set_value(Some(bounds.clone()));
        self.revision.set(id);
        self.error.set(None);
        self.progress.set(Some(0));
        spawn_local(async move {
            let result = self.load(id, bounds, refresh).await;
            if self.revision.try_get_untracked() != Some(id) {
                return;
            }
            self.progress.set(None);
            match result {
                Ok(volume) => self.ready.set(Some(Arc::new(volume))),
                Err(message) => self.error.set(Some(message)),
            }
        });
    }

    pub fn cancel(self) {
        self.requested.set_value(None);
        let id = self.revision.get_untracked();
        if id != 0 {
            self.revision.set(0);
            let path = self.path(id);
            spawn_local(async move {
                let _ = Request::delete(&path).send().await;
            });
        }
        self.progress.set(None);
        self.error.set(None);
        self.ready.set(None);
    }

    async fn load(
        self,
        id: u32,
        (bounds, polygon): Outline,
        refresh: bool,
    ) -> Result<Volume, String> {
        if refresh {
            let path = format!(
                "/api/worlds/{}/{}/refresh",
                self.ui.job.get_untracked().ok_or("Open the world again.")?,
                self.world
            );
            send(Request::post(&path)).await?;
            if self.revision.try_get_untracked() != Some(id) {
                return Err("Cancelled".into());
            }
        }
        let path = self.path(id);
        let request = Request::post(&path)
            .json(&(self.world, bounds, polygon))
            .map_err(|_| "Invalid bounds.")?;
        check_response(request.send().await).await?;
        while self.revision.try_get_untracked() == Some(id) {
            let status = get::<CropStatus>(&path).await?;
            if self.revision.try_get_untracked() != Some(id) {
                break;
            }
            match status {
                CropStatus::Reading(n) => self.progress.set(Some(n)),
                CropStatus::Ready => {
                    self.progress.set(Some(100));
                    let bytes = send(Request::get(&format!("{path}/data")))
                        .await?
                        .binary()
                        .await
                        .map_err(|_| "Could not read the crop. Try again.")?;
                    if self.revision.try_get_untracked() != Some(id) {
                        break;
                    }
                    let volume = Volume::decode(&bytes)?;
                    if volume.bounds != bounds {
                        return Err("The selection changed. Try again.".into());
                    }
                    return Ok(volume);
                }
                CropStatus::Failed(reason) => return Err(reason),
                CropStatus::Cancelled => break,
            }
            TimeoutFuture::new(60).await;
        }
        Err("Cancelled".into())
    }
}
