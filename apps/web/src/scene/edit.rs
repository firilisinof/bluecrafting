mod detect;
use std::collections::BTreeSet;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use blueprint::{SaveRequest, Saved};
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

#[derive(Clone, Copy)]
struct Change {
    key: u32,
    before: Option<bool>,
    after: Option<bool>,
}
type Operation = Vec<Change>;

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
    pub brush: RwSignal<bool>,
    pub terrain: RwSignal<bool>,
    pub detection: detect::Detection,
    pub dirty: RwSignal<bool>,
    pub confirm: RwSignal<bool>,
    add: RwSignal<bool>,
    sequence: StoredValue<u32>,
    pending: StoredValue<bool>,
    history: RwSignal<(Vec<Operation>, Vec<Operation>)>,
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
            brush: RwSignal::new(false),
            terrain: RwSignal::new(false),
            detection: detect::Detection::new(),
            dirty: RwSignal::new(false),
            confirm: RwSignal::new(false),
            add: RwSignal::new(false),
            sequence: StoredValue::new(0),
            pending: StoredValue::new(false),
            history: RwSignal::new((vec![], vec![])),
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

    pub fn edit_key(self, key: u32) {
        let after = Some(self.edits.add.get_untracked());
        let before = self
            .grid
            .with_value(|g| g.as_ref().unwrap().selection.decision(key));
        if before == after {
            return;
        }
        let op = vec![Change { key, before, after }];
        self.apply(&op, true);
        self.edits.history.update(|(undo, redo)| {
            undo.push(op);
            redo.clear();
        });
    }

    fn apply(self, op: &Operation, forward: bool) {
        let e = self.edits;
        let mut count = e.count.get_untracked();
        let dirty = self
            .grid
            .try_update_value(|slot| {
                let grid = slot.as_mut().unwrap();
                for c in op {
                    let was = grid.selection.included(c.key);
                    grid.selection
                        .set_override(c.key, if forward { c.after } else { c.before });
                    let now = grid.selection.included(c.key);
                    count = count - u32::from(was) + u32::from(now);
                }
                self.project
                    .with_value(|p| grid.touched(&p.volume, op.iter().map(|c| c.key)))
            })
            .unwrap();
        e.count.set(count);
        e.dirty.set(true);
        e.pending.set_value(true);
        e.error.set(None);
        self.refresh(dirty);
        if count == 0 && !e.terrain.get_untracked() {
            self.reveal(true)
        }
    }

    fn history(self, forward: bool) {
        if self.edits.busy.get_untracked() {
            return;
        }
        self.edits.history.update(|(undo, redo)| {
            let (source, dest) = if forward { (redo, undo) } else { (undo, redo) };
            if let Some(op) = source.pop() {
                self.apply(&op, forward);
                dest.push(op);
            }
        });
    }

    fn reveal(self, value: bool) {
        self.edits.terrain.set(value);
        self.change_view(value);
    }

    fn mode(self, add: bool) {
        self.pick_id.update_value(|n| *n += 1);
        self.edits.brush.set(true);
        self.edits.add.set(add);
        if add {
            self.reveal(true)
        }
        self.select(None);
    }

    pub(super) fn finish(self, action: Finish) {
        let e = self.edits;
        if e.busy.get_untracked() || e.count.get_untracked() == 0 {
            return;
        }
        self.pick_id.update_value(|n| *n += 1);
        e.error.set(None);
        e.conflict.set(false);
        e.busy.set(true);
        e.detection.menu.set(false);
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

    async fn submit(self, action: Finish) -> Result<(), String> {
        let path = self.project.with_value(|p| p.path.clone());
        let e = self.edits;
        if e.pending.get_value() {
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
            if self.viewer.is_disposed() {
                return Ok(());
            }
            e.pending.set_value(false);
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
    let busy = move || e.busy.get();
    view! {
        <div hidden=move||!active()>
            <detect::Terrain scene/>
            <div class="view-tools edit-tools panel row" role="toolbar" aria-label="Edit selection">
                <button aria-pressed=move||e.brush.get().to_string() disabled=busy title="Click a block to change the selection"
                    on:click=move |_|if e.brush.get_untracked(){e.brush.set(false)}else{scene.mode(e.add.get_untracked())}><Icon name="brush"/>"Brush"</button>
                <button class="group" aria-pressed=move||(e.brush.get()&&e.add.get()).to_string() disabled=busy on:click=move |_|scene.mode(true)><Icon name="add"/>"Add"</button>
                <button aria-pressed=move||(e.brush.get()&&!e.add.get()).to_string() disabled=busy on:click=move |_|scene.mode(false)><Icon name="remove"/>"Remove"</button>
                <button class="group" disabled=move||busy()||e.history.with(|h|h.0.is_empty()) on:click=move |_|scene.history(false)><Icon name="undo"/>"Undo"</button>
                <button disabled=move||busy()||e.history.with(|h|h.1.is_empty()) on:click=move |_|scene.history(true)><Icon name="redo"/>"Redo"</button>
            </div>
            <small class="nothing" hidden=move||e.count.get()!=0||e.total.get()==0||e.detection.progress.get().is_some()||e.error.with(Option::is_some)>"Nothing selected. Use Add or Undo to restore blocks."</small>
            <div role="alert" class="edit-error row" hidden=move||e.error.with(Option::is_none)>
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
            disabled=move||e.busy.get()||!scene.ready.get()||scene.failure.with(Option::is_some)
            on:click=move |_|{scene.options.set(false);e.renaming.set(true)}>
            <strong>{move||e.name.get()}</strong><Icon name="edit"/>
        </button>
        {move||e.renaming.get().then(||view!{
            <NameField initial=e.name.get_untracked() saved=e.saved.get_untracked() job=ui.job.get_untracked() done cancel/>
        })}
    }
}
