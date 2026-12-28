use blueprint::{DetectionStatus, Selection};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};

use super::Scene;
use crate::{Icon, check_response, get, send};

#[derive(Clone, Copy)]
pub struct Detection {
    id: StoredValue<u32>,
    first: RwSignal<bool>,
    pub requested: StoredValue<bool>,
    pub menu: RwSignal<bool>,
    pub progress: RwSignal<Option<u8>>,
    pub assessed: RwSignal<bool>,
}

impl Detection {
    pub fn new() -> Self {
        Self {
            id: StoredValue::new(0),
            first: RwSignal::new(false),
            requested: StoredValue::new(false),
            menu: RwSignal::new(false),
            progress: RwSignal::new(None),
            assessed: RwSignal::new(false),
        }
    }

    fn active(self, id: u32) -> bool {
        self.id.try_get_value() == Some(id) && self.progress.get_untracked().is_some()
    }
}

impl Scene {
    fn detector_url(self, id: u32) -> String {
        self.project
            .with_value(|p| format!("{}/terrain/{id}", p.path))
    }

    pub(in crate::scene) fn interrupt_detection(self) {
        let d = self.edits.detection;
        if d.first.get_untracked() && d.progress.get_untracked().is_some() {
            d.requested.set_value(true);
        }
        self.cancel_detection();
    }

    pub(in crate::scene) fn cancel_detection(self) {
        let d = self.edits.detection;
        let id = d.id.get_value();
        if !d.active(id) {
            return;
        }
        d.progress.set(None);
        self.edits.busy.set(false);
        let path = self.detector_url(id);
        spawn_local(async move {
            let _ = Request::delete(&path).send().await;
        });
    }

    pub(in crate::scene) fn detect(self, first: bool) {
        let e = self.edits;
        if e.busy.get_untracked() || self.failure.with_untracked(Option::is_some) {
            return;
        }
        let d = e.detection;
        let id =
            d.id.try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap();
        d.menu.set(false);
        self.discard_targets();
        e.tools.menu.set(false);
        d.requested.set_value(false);
        d.first.set(first);
        d.progress.set(Some(0));
        self.pick_id.update_value(|n| *n += 1);
        e.busy.set(true);
        e.conflict.set(false);
        e.error.set(None);
        spawn_local(async move {
            let reply = self.run_detector(id).await;
            if !d.active(id) {
                return;
            }
            let applied = reply.and_then(|proposal| self.suggestions(Some(proposal), first));
            if applied.is_err() {
                e.error.set(Some(
                    "Terrain detection failed. Keep editing or try again from Terrain options."
                        .into(),
                ));
                self.cancel_detection();
            } else {
                d.progress.set(None);
                e.busy.set(false);
            }
        });
    }

    async fn run_detector(self, id: u32) -> Result<Selection, String> {
        let e = self.edits;
        let d = e.detection;
        // a rejected upload or a lost confirmation can leave either side one revision ahead
        if e.sequence.get_value() != e.confirmed.get_value() {
            self.upload_selection().await?;
            if !d.active(id) {
                return Err("Detection stopped.".into());
            }
            self.acknowledge_selection();
        }
        let url = self.detector_url(id);
        let request = Request::post(&url)
            .json(&self.edits.sequence.get_value())
            .map_err(|_| "Invalid selection")?;
        check_response(request.send().await).await?;
        while d.active(id) {
            let status = get::<DetectionStatus>(&url).await?;
            if !d.active(id) {
                break;
            }
            match status {
                DetectionStatus::Running(n) => d.progress.set(Some(n)),
                DetectionStatus::Ready => {
                    d.progress.set(Some(100));
                    let data = send(Request::get(&format!("{url}/result")))
                        .await?
                        .binary()
                        .await
                        .map_err(|_| "Unreadable selection")?;
                    if !d.active(id) {
                        break;
                    }
                    return self
                        .project
                        .with_value(|p| Selection::decode(data, &p.volume))
                        .map_err(String::from);
                }
                DetectionStatus::Cancelled | DetectionStatus::Failed => break,
            }
            TimeoutFuture::new(55).await;
        }
        Err("No proposal".into())
    }

    fn suggestions(self, proposal: Option<Selection>, first: bool) -> Result<(), String> {
        let e = self.edits;
        let d = e.detection;
        d.menu.set(false);
        self.discard_targets();
        let update = self
            .grid
            .try_update_value(|slot| {
                let grid = slot.as_mut().unwrap();
                if let Some(proposal) = proposal {
                    if !grid.selection.apply_suggestions(&proposal)? {
                        return Ok(None);
                    }
                } else {
                    grid.selection.clear_suggestions();
                }
                d.assessed.set(grid.selection.assessed());
                let count = self
                    .project
                    .with_value(|p| grid.selection.occupied(&p.volume).map_or(0, |o| o.count));
                if count == 0 {
                    e.terrain.set(true);
                    grid.reveal = true;
                }
                Ok::<_, &str>(Some((count, grid.batches().into_iter().collect())))
            })
            .unwrap()?;
        if let Some((count, dirty)) = update {
            e.count.set(count);
            e.pending.set_value(true);
            if !first {
                e.dirty.set(true);
            }
            e.error.set(None);
            self.refresh(dirty);
        }
        Ok(())
    }
}

#[component]
pub(super) fn Terrain(scene: Scene) -> impl IntoView {
    let e = scene.edits;
    let d = e.detection;
    view! {
        <div class="terrain">
            <button aria-pressed=move||e.terrain.get().to_string() disabled=move||e.busy.get()||e.tools.working.get()
                on:click=move |_|{d.menu.set(false);scene.reveal(!e.terrain.get_untracked())}><Icon name="terrain"/>"Terrain"</button>
            <button class="terrain-more" aria-label="Terrain options" title="Terrain options"
                aria-expanded=move||d.menu.get().to_string() aria-controls="terrain-options"
                disabled=move||e.busy.get()||e.tools.working.get() on:click=move |_|{scene.options.set(false);e.tools.menu.set(false);d.menu.update(|v| *v = !*v)}></button>
            <div class="panel" id="terrain-options" hidden=move||!d.menu.get()>
                <button on:click=move |_|scene.detect(false)>"Detect terrain"</button>
                <button hidden=move||!d.assessed.get() on:click=move |_|{let _=scene.suggestions(None,false);}>"Clear suggestions"</button>
            </div>
        </div>
        <div class="detect-progress row panel" hidden=move||d.progress.get().is_none()>
            <span>"Detecting terrain"</span>
            <progress aria-label="Detecting terrain" max=100 value=move||d.progress.get().unwrap_or_default().max(1)></progress>
            <button on:click=move |_|scene.cancel_detection()>{move||if d.first.get(){"Skip"}else{"Cancel"}}</button>
        </div>
    }
}
