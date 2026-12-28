mod controls;
mod detect;
mod stroke;
mod tools;
use std::collections::BTreeSet;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use blueprint::{SaveRequest, Saved};
use extraction::{
    history::{Edit, History},
    tools::Targets,
};
use gloo_net::http::{Request, Response};
use leptos::{prelude::*, task::spawn_local};
use web_sys::js_sys::Uint8Array;

use super::Scene;
use crate::{Icon, Project, check_response};

async fn draft_response(reply: Result<Response, gloo_net::Error>) -> Result<Response, String> {
    let Ok(response) = reply else {
        return Err("Cannot reach the local server. Keep this page open and retry. If the server restarted, this draft can no longer be saved.".into());
    };
    check_response(Ok(response)).await
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Finish {
    Preview,
    Save,
    Copy,
}

#[derive(Clone, Copy)]
pub(super) struct Edits {
    pub name: RwSignal<String>,
    pub renaming: RwSignal<bool>,
    pub saved: RwSignal<Option<Saved>>,
    pub preview: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    pub conflict: RwSignal<bool>,
    pub saved_after_loss: RwSignal<bool>,
    pub count: RwSignal<u32>,
    pub total: RwSignal<u32>,
    pub tools: tools::Tools,
    pub terrain: RwSignal<bool>,
    pub detection: detect::Detection,
    pub dirty: RwSignal<bool>,
    pub confirm: RwSignal<bool>,
    sequence: StoredValue<u32>,
    confirmed: StoredValue<u32>,
    pending: StoredValue<bool>,
    history: RwSignal<History>,
}

impl Edits {
    pub fn new(project: &Project) -> Self {
        let initial = match &project.source {
            crate::Source::Library(saved) => saved.name.clone(),
            crate::Source::Map(world) => {
                let label: String = world
                    .info
                    .name
                    .trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(100)
                    .collect();
                if label.is_empty() {
                    "Build".into()
                } else {
                    label
                }
            }
        };
        Self {
            name: RwSignal::new(initial),
            renaming: RwSignal::new(false),
            saved: RwSignal::new(project.saved().cloned()),
            preview: RwSignal::new(false),
            busy: RwSignal::new(false),
            error: RwSignal::new(None),
            conflict: RwSignal::new(false),
            saved_after_loss: RwSignal::new(false),
            count: RwSignal::new(0),
            total: RwSignal::new(0),
            tools: tools::Tools::new(project.volume.bounds),
            terrain: RwSignal::new(false),
            detection: detect::Detection::new(),
            dirty: RwSignal::new(false),
            confirm: RwSignal::new(false),
            sequence: StoredValue::new(0),
            confirmed: StoredValue::new(0),
            pending: StoredValue::new(false),
            history: RwSignal::new(History::default()),
        }
    }
}

impl Scene {
    pub fn change_view(self, reveal: bool) {
        let Some(dirty) = self
            .grid
            .try_update_value(|slot| {
                let grid = slot.as_mut()?;
                if grid.reveal == reveal {
                    return None;
                }
                grid.reveal = reveal;
                if self.failure.with_untracked(Option::is_some)
                    || self.edits.total.get_untracked() == self.edits.count.get_untracked()
                {
                    return None;
                }
                Some(grid.batches().into_iter().collect())
            })
            .flatten()
        else {
            return;
        };
        self.refresh(dirty);
    }

    fn refresh(self, dirty: BTreeSet<[u32; 3]>) {
        self.pick_id.update_value(|n| *n += 1);
        self.picked.set(None);
        self.ends.set([None; 2]);
        self.gpu.update_value(|slot| {
            if let Some(gpu) = slot {
                let result = self
                    .grid
                    .with_value(|g| gpu.refresh(g.as_ref().unwrap(), &dirty));
                if let Err(message) = result {
                    self.failure.set(Some(message));
                }
                self.faces.set(gpu.faces);
            }
        });
        self.schedule();
    }

    fn commit(self, targets: &Targets, after: Option<bool>) {
        let op = self
            .grid
            .with_value(|g| Edit::new(&g.as_ref().unwrap().selection, targets, after));
        if let Some(op) = op {
            self.apply(&op, true);
            self.edits.history.update(|h| h.record(op));
        }
    }

    fn apply(self, op: &Edit, forward: bool) {
        let e = self.edits;
        let mut count = e.count.get_untracked();
        let dirty = self
            .grid
            .try_update_value(|slot| {
                let grid = slot.as_mut().unwrap();
                count = count
                    .checked_add_signed(op.apply(&mut grid.selection, forward))
                    .unwrap();
                let show_all = count == 0 && !grid.reveal;
                if show_all {
                    grid.reveal = true;
                    e.terrain.set(true);
                }
                if show_all || op.count() > 4096 {
                    grid.batches().into_iter().collect()
                } else {
                    self.project
                        .with_value(|p| grid.touched(&p.volume, op.keys()))
                }
            })
            .unwrap();
        e.count.set(count);
        e.dirty.set(true);
        e.pending.set_value(true);
        e.error.set(None);
        self.refresh(dirty);
    }

    pub(super) fn history(self, forward: bool) {
        if self.edits.busy.get_untracked() || untrack(|| self.edits.tools.pending()) {
            return;
        }
        self.edits.history.update(|h| {
            if let Some(op) = h.step(forward) {
                self.apply(op, forward);
            }
        });
    }

    fn reveal(self, value: bool) {
        self.discard_targets();
        self.edits.tools.menu.set(false);
        self.edits.terrain.set(value);
        self.change_view(value);
    }

    pub(super) fn finish(self, action: Finish) {
        let e = self.edits;
        if e.busy.get_untracked() || e.count.get_untracked() == 0 || untrack(|| e.tools.pending()) {
            return;
        }
        self.pick_id.update_value(|n| *n += 1);
        e.error.set(None);
        e.conflict.set(false);
        e.busy.set(true);
        e.detection.menu.set(false);
        e.tools.menu.set(false);
        spawn_local(async move {
            let result = self.submit(action).await;
            if self.viewer.is_disposed() {
                return;
            }
            e.busy.set(false);
            match result {
                Err(message) => {
                    self.change_view(e.terrain.get_untracked());
                    e.error.set(Some(message))
                }
                Ok(()) => {
                    e.preview.set(action == Finish::Preview);
                    self.show(true);
                }
            }
        });
    }

    async fn thumbnail(self) -> Option<String> {
        if self.failure.with_untracked(Option::is_some) {
            return None;
        }
        let camera = self
            .grid
            .with_value(|g| renderer::Camera::thumbnail(g.as_ref().unwrap()));
        let picture = self
            .gpu
            .try_update_value(|slot| slot.as_mut().map(|gpu| gpu.thumbnail(camera)))??;
        picture
            .await
            .ok()
            .filter(|pixels| pixels.as_chunks::<4>().0.iter().any(|p| p[3] != 0))
            .map(|pixels| STANDARD.encode(pixels))
    }

    async fn upload_selection(self) -> Result<(), String> {
        let path = self.project.with_value(|p| p.path.clone());
        let e = self.edits;
        let seq = e
            .sequence
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap();
        let bytes = self
            .grid
            .with_value(|g| Uint8Array::from(g.as_ref().unwrap().selection.bytes()));
        let request = Request::post(&format!("{path}/selection/{seq}"))
            .header("Content-Type", "application/octet-stream")
            .body(bytes)
            .map_err(|_| "Cannot send the selection.")?;
        draft_response(request.send().await).await?;
        Ok(())
    }

    fn acknowledge_selection(self) {
        let e = self.edits;
        e.confirmed.set_value(e.sequence.get_value());
        e.pending.set_value(false);
    }

    async fn submit(self, action: Finish) -> Result<(), String> {
        let path = self.project.with_value(|p| p.path.clone());
        let e = self.edits;
        if e.pending.get_value() {
            self.upload_selection().await?;
            if self.viewer.is_disposed() {
                return Ok(());
            }
            self.acknowledge_selection();
        }
        if action != Finish::Preview {
            self.change_view(false);
            let thumbnail = self.thumbnail().await;
            if self.viewer.is_disposed() {
                return Ok(());
            }
            let copy = action == Finish::Copy;
            let name = e.name.get_untracked();
            let req = SaveRequest {
                copy,
                thumbnail,
                name: if copy {
                    format!(
                        "{} (copy)",
                        name.chars().take(93).collect::<String>().trim_end()
                    )
                } else {
                    name
                },
                selection: e.sequence.get_value(),
                token: e.saved.get_untracked().map(|s| s.token),
            };
            let request = Request::post(&format!("{path}/save"))
                .json(&req)
                .map_err(|_| "Check the name and try again.")?;
            let response = match draft_response(request.send().await).await {
                Err(why) if !copy && req.token.is_some() && why == blueprint::STALE_BUILD => {
                    e.conflict.try_set(true);
                    return Err(
                        "This build changed or was deleted. Your edits are still here.".into(),
                    );
                }
                result => result?,
            };
            let saved = response
                .json::<Saved>()
                .await
                .map_err(|_| "Cannot confirm the save. Check the library.")?;
            if self.viewer.is_disposed() {
                return Ok(());
            }
            e.name.set(saved.name.clone());
            e.saved.set(Some(saved));
            e.dirty.set(false);
            e.saved_after_loss
                .set(self.failure.with_untracked(Option::is_some));
        }
        Ok(())
    }
}

#[component]
pub(super) fn Controls(scene: Scene) -> impl IntoView {
    let e = scene.edits;
    let active =
        move || scene.ready.get() && !scene.viewer.get() && scene.failure.with(Option::is_none);
    view! {
        <div hidden=move||!active()>
            <detect::Terrain scene/>
            <controls::Toolbar scene/>
            <small class="nothing" hidden=move||e.count.get()!=0||e.tools.pending()||e.tools.error.get().is_some()||e.total.get()==0||e.detection.progress.get().is_some()||e.error.with(Option::is_some)>"Nothing selected. Use Add or Undo to restore blocks."</small>
            <div role="alert" class="edit-error row" hidden=move||e.error.with(Option::is_none)||e.tools.menu.get()||e.detection.menu.get()>
                <span>{move||e.error.get()}</span>
                <button hidden=move||!e.conflict.get() on:click=move |_|scene.finish(Finish::Copy)>"Save a copy"</button>
                <button on:click=move |_|e.error.set(None)>"Dismiss"</button>
            </div>
        </div>
    }
}

#[component]
pub(super) fn BuildName(scene: Scene, ui: crate::Ui) -> impl IntoView {
    use crate::name::NameField;
    let e = scene.edits;
    let pencil = NodeRef::<leptos::html::Button>::new();
    let close = move || {
        e.renaming.set(false);
        request_animation_frame(move || {
            if let Some(el) = pencil.get_untracked() {
                let _ = el.focus();
            }
        });
    };
    let done = Callback::new(move |(name, saved): (String, Option<Saved>)| {
        if saved.is_none() {
            e.dirty.set(true);
        }
        e.name.set(name);
        e.saved.set(saved);
        close();
    });
    let cancel = Callback::new(move |()| close());
    view! {
        <button node_ref=pencil class="build-name" hidden=move ||e.renaming.get()
            title=move ||e.name.get() aria-label=move ||format!("Rename {}",e.name.get())
            disabled=move||e.busy.get()||e.tools.pending()||!scene.ready.get()||scene.failure.with(Option::is_some)
            on:click=move |_|{scene.options.set(false);e.tools.menu.set(false);e.renaming.set(true)}>
            <strong>{move||e.name.get()}</strong><Icon name="edit"/>
        </button>
        {move||e.renaming.get().then(||view!{
            <NameField initial=e.name.get_untracked() saved=e.saved.get_untracked() job=ui.job.get_untracked() done cancel/>
        })}
    }
}
