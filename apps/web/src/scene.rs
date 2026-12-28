mod edit;
mod inspection;
mod materials;
mod section;
use inspection::{InspectTools, Readout};
pub(crate) use materials::ItemPictures;

use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::{ev, html, prelude::*, task::spawn_local};
use renderer::{Camera, Cut, Grid, Lower, Models, SceneGpu, Theme};
use web_sys::{PointerEvent, WheelEvent};

use crate::{Icon, Project, Ui};

fn quantity(total: u64) -> String {
    let mut digits = total.to_string();
    let mut i = digits.len();
    while i > 3 {
        i -= 3;
        digits.insert(i, ',');
    }
    digits
}

fn theme(canvas: &web_sys::HtmlCanvasElement) -> Theme {
    let styles = window().get_computed_style(canvas).ok().flatten();
    let read = |name: &str| {
        let value = styles
            .as_ref()
            .and_then(|s| s.get_property_value(name).ok())
            .unwrap_or_default();
        let hex = value.trim().trim_start_matches('#');
        let mut bytes = u32::from_str_radix(hex, 16)
            .unwrap_or_default()
            .to_be_bytes();
        if hex.len() == 6 {
            bytes = [bytes[1], bytes[2], bytes[3], 255]
        }
        bytes.map(|b| f32::from(b) / 255.)
    };
    Theme {
        clear: read("--drawing-clear"),
        ink: read("--drawing-ink"),
        accent: read("--drawing-highlight"),
        contrast: read("--drawing-contrast"),
    }
}

#[derive(Clone, Copy)]
struct Scene {
    edits: edit::Edits,
    viewer: RwSignal<bool>,
    layers: RwSignal<bool>,
    section: RwSignal<Option<Cut>>,
    layer: RwSignal<u32>,
    lower: RwSignal<Lower>,
    options: RwSignal<bool>,
    materials: RwSignal<bool>,
    pictures: ItemPictures,
    presented: RwSignal<Option<u32>>,
    simplified: RwSignal<bool>,
    grid: StoredValue<Option<Grid>>,
    project: StoredValue<Arc<Project>>,
    gpu: StoredValue<Option<SceneGpu>, LocalStorage>,
    camera: RwSignal<Camera>,
    scheduled: StoredValue<bool>,
    picked: RwSignal<Option<u32>>,
    measure: RwSignal<bool>,
    ends: RwSignal<[Option<u32>; 2]>,
    pick_id: StoredValue<u32>,
    failure: RwSignal<Option<String>>,
    device_id: StoredValue<u32>,
    can_retry: RwSignal<bool>,
    progress: RwSignal<u8>,
    faces: RwSignal<usize>,
    ready: RwSignal<bool>,
}

impl Scene {
    fn cut(self) -> Option<Cut> {
        if !self.viewer.get() {
            return self.section.get();
        }
        self.layers.get().then(|| Cut {
            axis: 1,
            layer: self.layer.get(),
            lower: self.lower.get(),
        })
    }

    fn show(self, viewer: bool) {
        self.pick_id.update_value(|n| *n += 1);
        self.change_view(!viewer && self.edits.terrain.get_untracked());
        self.viewer.set(viewer);
        self.materials.set(false);
        self.options.set(false);
        self.schedule();
    }

    fn move_to(self, layer: u32) {
        self.layer
            .set(layer.min(self.camera.get_untracked().extent[1] - 1));
        self.schedule();
    }

    fn schedule(self) {
        if self
            .scheduled
            .try_update_value(|s| std::mem::replace(s, true))
            != Some(false)
        {
            return;
        }
        request_animation_frame(move || {
            if self.scheduled.try_update_value(|s| *s = false).is_none() {
                return;
            }
            self.draw();
        });
    }

    fn draw(self) {
        let Some(camera) = self.camera.try_get_untracked() else {
            return;
        };
        if self.failure.with_untracked(Option::is_some) {
            return;
        }
        let cut = untrack(|| self.cut());
        let picked = untrack(|| self.highlights());
        let ratio = window().device_pixel_ratio().min(2.) as f32;
        self.gpu.update_value(|gpu| {
            if let Some(gpu) = gpu {
                gpu.simplified = self.simplified.get_untracked();
                let result = self
                    .grid
                    .with_value(|grid| gpu.set_cut(grid.as_ref().unwrap(), cut))
                    .and_then(|_| gpu.draw(camera, ratio, !self.viewer.get_untracked(), picked));
                if let Err(why) = result {
                    self.failure.set(Some(why));
                    return;
                }
                let layer = cut.map(|c| c.layer + 1);
                if self.presented.get_untracked() != layer {
                    self.presented.set(layer)
                }
                if self.progress.get_untracked() == 100 && !self.ready.get_untracked() {
                    self.faces.set(gpu.faces);
                    self.ready.set(true);
                }
            }
        });
    }

    fn resize(self, canvas: NodeRef<html::Canvas>) {
        if let Some(el) = canvas.get_untracked() {
            let rect = el.get_bounding_client_rect();
            self.camera.update(|c| {
                c.viewport = [rect.width().max(1.) as f32, rect.height().max(1.) as f32]
            });
            self.schedule();
        }
    }

    fn reset(self) {
        self.camera
            .update(|c| *c = Camera::new(c.extent, c.viewport));
        self.schedule();
    }

    async fn prepare(self, canvas: web_sys::HtmlCanvasElement) -> Result<(), String> {
        let project = self.project.get_value();
        let path = format!("{}/models", project.path);
        let response = crate::send(gloo_net::http::Request::get(&path)).await?;
        let session = response.headers().get("x-blueprints-assets");
        let bytes = response
            .binary()
            .await
            .map_err(|_| "Could not read the block models.")?;
        if self.camera.is_disposed() {
            return Ok(());
        }
        let models = Models::decode(&bytes, &project.volume)?;
        self.pictures.select(session);
        drop(bytes);
        let total = project.volume.nonempty_count();
        self.edits.total.set(total);
        let selection = if project.saved().is_some()
            || matches!(&project.source, crate::Source::Map(w) if w.draft.as_ref().is_some_and(|d| !d.polygon.is_empty()))
        {
            let bytes = crate::send(gloo_net::http::Request::get(&format!(
                "{}/selection",
                project.path
            )))
            .await?
            .binary()
            .await
            .map_err(|_| "Could not read the saved selection.")?;
            if self.viewer.is_disposed() {
                return Ok(());
            }
            let selection = blueprint::Selection::decode(bytes, &project.volume)?;
            self.edits
                .count
                .set(selection.occupied(&project.volume).map_or(0, |o| o.count));
            self.edits.detection.assessed.set(selection.assessed());
            selection
        } else {
            self.edits.count.set(total);
            blueprint::Selection::new(&project.volume)
        };
        let mut grid = Grid::new(&project.volume, models, selection);
        if total > 0 && self.edits.count.get_untracked() == 0 {
            self.edits.terrain.set(true);
            grid.reveal = true;
        }
        self.edits.detection.requested.set_value(total>0 && matches!(
            &project.source, crate::Source::Map(w) if w.draft.as_ref().is_some_and(|d| d.detect)
        ));
        self.present(canvas, grid).await
    }

    async fn present(self, canvas: web_sys::HtmlCanvasElement, grid: Grid) -> Result<(), String> {
        let result = self.upload(canvas, &grid).await;
        if self.camera.is_disposed() {
            return Ok(());
        }
        // preserve the full selection through a second failed device request
        self.grid.set_value(Some(grid));
        self.can_retry.set(true);
        self.gpu.set_value(Some(result?));
        self.edits.saved_after_loss.set(false);
        self.progress.set(100);
        self.schedule();
        if self.edits.detection.requested.get_value() {
            self.detect(true);
        }
        Ok(())
    }

    async fn upload(
        self,
        canvas: web_sys::HtmlCanvasElement,
        grid: &Grid,
    ) -> Result<SceneGpu, String> {
        let generation = self.device_id;
        let id = generation
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap();
        self.gpu.set_value(None);
        let failure = self.failure;
        let colors = theme(&canvas);
        let mut gpu = SceneGpu::open(
            canvas,
            &grid.models,
            grid.selection.bytes().len(),
            colors,
            move |msg| {
                if generation.try_get_value() == Some(id) {
                    failure.try_set(Some(msg));
                }
            },
        )
        .await?;
        if self.camera.is_disposed() {
            return Err("Preview closed.".into());
        }
        let batches = grid.batches();
        let total = batches.len();
        // empty chunks are cheap. yield by elapsed time to leave room for input and painting
        let clock = window().performance();
        let now = || {
            clock
                .as_ref()
                .map_or_else(web_sys::js_sys::Date::now, web_sys::Performance::now)
        };
        let mut start = now();
        for (i, pos) in batches.into_iter().enumerate() {
            gpu.upload(grid.build(pos)?)?;
            if i + 1 < total && now() - start >= 8. {
                self.progress.set(((i + 1) * 99 / total) as u8);
                TimeoutFuture::new(0).await;
                start = now();
                if self.camera.is_disposed() {
                    return Err("Preview closed.".into());
                }
            }
        }
        Ok(gpu)
    }

    fn retry(self, canvas: NodeRef<html::Canvas>) {
        let Some(el) = canvas.get_untracked() else {
            return;
        };
        let Some(grid) = self.grid.try_update_value(Option::take).flatten() else {
            return;
        };
        self.pick_id.update_value(|n| *n += 1);
        self.ready.set(false);
        self.progress.set(0);
        self.can_retry.set(false);
        self.failure.set(None);
        spawn_local(async move {
            if let Err(why) = self.present(el, grid).await {
                self.failure.try_set(Some(why));
            } else if !self.camera.is_disposed() {
                self.resize(canvas);
            }
        });
    }

    fn pick(self, point: [f32; 2]) {
        if self.scheduled.get_value() {
            self.draw()
        }
        let [w, h] = self.camera.get_untracked().viewport;
        let Some(request) = self
            .gpu
            .with_value(|gpu| gpu.as_ref().map(|g| g.pick([point[0] / w, point[1] / h])))
        else {
            return;
        };
        let t = self.edits.tools;
        let editing = !self.viewer.get_untracked()
            && t.active.get_untracked().is_some()
            && !self.edits.busy.get_untracked();
        if editing {
            t.working.set(true);
            t.error.set(None);
            self.edits.error.set(None);
        }
        let id = self
            .pick_id
            .try_update_value(|id| {
                *id += 1;
                *id
            })
            .unwrap();
        spawn_local(async move {
            let result = request.await;
            if self.pick_id.try_get_value() != Some(id) {
                return;
            }
            t.working.set(false);
            match result {
                Ok(key) if editing => self.edit_key(key),
                Ok(key) => self.select(key),
                Err(reason) => self.failure.set(Some(reason)),
            }
        });
    }
}

#[derive(Clone, Copy)]
struct Drag {
    start: [f32; 2],
    last: [f32; 2],
    pivot: Option<u32>,
    pan: bool,
    edit: bool,
    click: bool,
    moved: bool,
}

#[component]
pub fn Editor(ui: Ui, project: Arc<Project>) -> impl IntoView {
    let volume = &project.volume;
    let [w, h, d] = volume.bounds.size();
    let bounds = volume.bounds;
    let [x, y, z] = bounds.min;
    let [a, b, c] = bounds.max;
    let info = format!("X {x} to {a} · Z {z} to {c} · Y {y} to {b}");
    let size = format!("{w} × {d} × {h}");
    let canvas = NodeRef::<html::Canvas>::new();
    let scene = Scene {
        edits: edit::Edits::new(&project),
        viewer: RwSignal::new(project.viewer),
        layers: RwSignal::new(false),
        section: RwSignal::new(None),
        layer: RwSignal::new(0),
        lower: RwSignal::new(Lower::Dimmed),
        options: RwSignal::new(false),
        materials: RwSignal::new(false),
        pictures: ui.pictures,
        presented: RwSignal::new(None),
        grid: StoredValue::new(None),
        simplified: RwSignal::new(false),
        camera: RwSignal::new(Camera::new(bounds.size(), [1.; 2])),
        project: StoredValue::new(project.clone()),
        gpu: StoredValue::new_local(None),
        scheduled: StoredValue::new(false),
        picked: RwSignal::new(None),
        measure: RwSignal::new(false),
        ends: RwSignal::new([None; 2]),
        pick_id: StoredValue::new(0),
        failure: RwSignal::new(None),
        device_id: StoredValue::new(0),
        can_retry: RwSignal::new(false),
        progress: RwSignal::new(0),
        faces: RwSignal::new(0),
        ready: RwSignal::new(false),
    };
    let edits = scene.edits;
    let tools = edits.tools;
    let drag = RwSignal::new(None::<Drag>);
    let editing = move || !scene.viewer.get() && tools.active.get().is_some();
    Effect::new(move |_| {
        if scene.failure.with(Option::is_some) {
            drag.set(None);
            scene.discard_targets();
            tools.menu.set(false);
            scene.interrupt_detection();
        }
    });
    Effect::new(move |_| {
        if edits.dirty.get() || edits.renaming.get() {
            let unload = leptos::leptos_dom::helpers::window_event_listener_untyped(
                "beforeunload",
                |event| event.prevent_default(),
            );
            on_cleanup(move || unload.remove());
        }
    });
    let exit_to_library = StoredValue::new(false);
    let cancel_discard = NodeRef::<html::Button>::new();
    let leave = move || {
        let p = scene.project.get_value();
        if exit_to_library.get_value() || edits.saved.with_untracked(Option::is_some) {
            ui.home();
        } else {
            p.back(ui)
        }
    };
    let request_exit = move |library: bool| {
        exit_to_library.set_value(library);
        if edits.dirty.get_untracked() {
            edits.confirm.set(true);
            request_animation_frame(move || {
                if let Some(el) = cancel_discard.get_untracked() {
                    let _ = el.focus();
                }
            });
        } else {
            leave()
        }
    };
    let back = move |_| {
        if scene.viewer.get_untracked()
            && edits.preview.get_untracked()
            && scene.failure.with_untracked(Option::is_none)
        {
            scene.show(false);
        } else {
            request_exit(false)
        }
    };
    canvas.on_load(move |el| {
        scene.resize(canvas);
        spawn_local(async move {
            if let Err(why) = scene.prepare(el).await {
                scene.failure.try_set(Some(why));
            }
        });
    });
    let resize = window_event_listener(ev::resize, move |_| {
        if drag.get_untracked().is_some() && tools.working.get_untracked() {
            drag.set(None);
            scene.discard_targets();
        }
        scene.resize(canvas)
    });
    let escape = window_event_listener(ev::keydown, move |e| {
        if (e.meta_key() || e.ctrl_key())
            && e.key().eq_ignore_ascii_case("z")
            && !edits.renaming.get_untracked()
            && !edits.confirm.get_untracked()
            && !scene.viewer.get_untracked()
            && scene.ready.get_untracked()
            && scene.failure.with_untracked(Option::is_none)
            && document()
                .active_element()
                .is_none_or(|el| !matches!(el.tag_name().as_str(), "INPUT" | "SELECT"))
        {
            e.prevent_default();
            scene.history(e.shift_key());
        }
        if e.key() == "Escape" && !edits.renaming.get_untracked() {
            if edits.detection.progress.get_untracked().is_some() {
                scene.cancel_detection();
            } else if edits.detection.menu.get_untracked() {
                edits.detection.menu.set(false);
            } else if edits.confirm.get_untracked() {
                edits.confirm.set(false);
            } else if tools.menu.get_untracked() {
                tools.menu.set(false);
            } else if scene.options.get_untracked() {
                scene.options.set(false)
            } else if scene.viewer.get_untracked() && scene.materials.get_untracked() {
                scene.materials.set(false)
            } else {
                drag.set(None);
                scene.select(None);
                if untrack(|| tools.pending()) {
                    scene.discard_targets();
                } else {
                    scene.close_tool();
                }
            }
        }
    });
    on_cleanup(move || {
        resize.remove();
        escape.remove()
    });
    let point = |e: &PointerEvent| [e.offset_x() as f32, e.offset_y() as f32];
    let down = move |e: PointerEvent| {
        let detecting = edits.detection.progress.get_untracked().is_some();
        if !e.is_primary()
            || !scene.ready.get_untracked()
            || (edits.busy.get_untracked() && !detecting)
            || tools.working.get_untracked()
        {
            return;
        }
        scene.options.set(false);
        edits.detection.menu.set(false);
        tools.menu.set(false);
        if let Some(el) = canvas.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        let p = point(&e);
        let tool = untrack(editing);
        // a drag started during detection stays camera-only even if the result arrives
        let click = !detecting && e.button() == 0 && !e.shift_key();
        let pivot = untrack(|| {
            if tool || scene.measuring() {
                return None;
            }
            scene.camera.get().inspection_pivot(scene.highlights()[0]?)
        });
        drag.set(Some(Drag {
            start: p,
            last: p,
            pivot,
            click,
            edit: click && tool,
            pan: e.shift_key() || e.button() != 0 && !(tool && e.button() == 2),
            moved: false,
        }));
    };
    let motion = move |e: PointerEvent| {
        if !e.is_primary() {
            return;
        }
        let Some(mut action) = drag.get_untracked() else {
            return;
        };
        let p = point(&e);
        if !action.moved && (p[0] - action.start[0]).hypot(p[1] - action.start[1]) < 3. {
            return;
        }
        let delta = [p[0] - action.last[0], p[1] - action.last[1]];
        action.moved = true;
        action.last = p;
        drag.set(Some(action));
        if action.edit {
            scene.drag_tool(action.start, p, false);
            return;
        }
        scene.camera.update(|c| {
            if action.pan {
                c.pan(delta)
            } else {
                c.orbit(delta, action.pivot)
            }
        });
        scene.schedule();
    };
    let up = move |e: PointerEvent| {
        if !e.is_primary() {
            return;
        }
        if let Some(action) = drag.get_untracked() {
            if action.edit && action.moved {
                scene.drag_tool(action.start, point(&e), true);
            } else if action.click && !action.moved {
                scene.pick(point(&e));
            }
        }
        drag.set(None);
    };
    let cancel = move |_: PointerEvent| {
        if drag.get_untracked().is_some_and(|d| d.edit) {
            scene.discard_targets();
            scene.select(None);
        }
        drag.set(None);
    };
    let wheel = move |e: WheelEvent| {
        e.prevent_default();
        if tools.working.get_untracked() {
            return;
        }
        let p = [e.offset_x() as f32, e.offset_y() as f32];
        scene
            .camera
            .update(|c| c.zoom_at(p, (-e.delta_y() as f32 * 0.0025).clamp(-1., 1.).exp()));
        scene.schedule();
    };
    let usable = move || scene.ready.get() && scene.failure.with(Option::is_none);
    let active = move || usable() && scene.viewer.get();
    let recoverable = move || scene.can_retry.get() && edits.dirty.get() && edits.count.get() > 0;
    let copy = move || edits.conflict.get() && edits.error.with(Option::is_some);
    let unable = move || !usable() || edits.count.get() == 0 || edits.busy.get() || tools.pending();
    let library = move || scene.viewer.get() && !edits.preview.get();
    view! {
        <header class="topbar" inert=move||edits.confirm.get()>
            <div class="row">
                <button on:click=back disabled=move||edits.busy.get()||edits.renaming.get()||tools.working.get()>{move||if library(){"Library"}else{"← Back"}}</button>
                <edit::BuildName scene ui/>
            </div>
            <div class="row" hidden=move ||scene.viewer.get()||edits.renaming.get()||scene.failure.with(Option::is_some)>
                <span class="crop-size" title=info>{size}</span>
                <button disabled=unable on:click=move |_|scene.finish(edit::Finish::Preview)>"Preview"</button>
                <button class="primary" aria-label="Save" disabled=unable on:click=move |_|scene.finish(edit::Finish::Save)>
                    {move||if edits.busy.get(){"Working…"}else{"Save"}}
                </button>
            </div>
        </header>
        <section class="stage scene" inert=move||edits.confirm.get()||edits.renaming.get()>
            <canvas node_ref=canvas hidden=move ||scene.failure.with(Option::is_some) aria-label="3D preview" data-ready=move ||(scene.ready.get() && edits.detection.progress.get().is_none()).to_string()
                data-layer=move ||scene.presented.get().map(|n|n.to_string())
                data-faces=move ||scene.faces.get() data-working=move||tools.working.get().to_string() class:editing=editing class:dragging=move ||drag.get().is_some()
                on:pointerdown=down on:pointermove=motion on:pointerup=up on:pointercancel=cancel on:lostpointercapture=cancel
                on:contextmenu=move |e|e.prevent_default() on:wheel=wheel/>
            <div class="building center" hidden=move ||scene.ready.get()||scene.failure.get().is_some()>
                <span>"Preparing 3D preview"</span>
                <progress aria-label="Preparing 3D preview" max="100" value=move ||scene.progress.get().max(2)></progress>
                <button on:click=back>"Cancel"</button>
            </div>
            <div class="building center" role="alert" hidden=move ||scene.failure.get().is_none()>
                <h1>{move||if edits.saved_after_loss.get(){"Build saved. Preview unavailable"}else{"Cannot draw this preview"}}</h1>
                <p>{move ||scene.failure.get()}</p>
                {move||edits.error.get().map(|message|view!{<p>{message}</p>})}
                <div class="row">
                    <button hidden=move||!recoverable() disabled=move||edits.busy.get()
                        on:click=move |_|scene.finish(if copy(){edit::Finish::Copy}else{edit::Finish::Save})>
                        {move||if edits.busy.get(){"Saving…"}else if copy(){"Save a copy"}else{"Save without thumbnail"}}
                    </button>
                    <button class="primary" hidden=move||!scene.can_retry.get() disabled=move||edits.busy.get()
                        on:click=move |_|scene.retry(canvas)>"Retry preview"</button>
                    <button hidden=move||edits.saved.with(Option::is_some) disabled=move||edits.busy.get() on:click=back>"Adjust selection"</button>
                    <button hidden=library disabled=move||edits.busy.get() on:click=move |_|request_exit(true)>"Back to library"</button>
                </div>
            </div>
            <edit::Controls scene/>
            <Readout scene/>
            <small class="empty-scene" hidden=move ||!usable()||edits.total.get()!=0>"No blocks in this range. Go back to adjust the bounds."</small>
            <div class="view-tools panel row" hidden=move ||!active()>
                <button aria-pressed=move ||(!scene.layers.get()).to_string()
                    on:click=move |_|{scene.layers.set(false);scene.schedule()}><Icon name="model"/>"Complete model"</button>
                <button aria-pressed=move ||scene.layers.get().to_string()
                    on:click=move |_|{scene.layers.set(true);scene.schedule()}><Icon name="layers"/>"Layers"</button>
                <InspectTools scene/>
            </div>
            <LayerTools scene height=h/>
            <materials::Panel scene/>
            <div class="scene-nav row" class:viewer=move ||scene.viewer.get() hidden=move ||!usable()>
                <section::Scrub scene/>
                <small hidden=move ||scene.viewer.get()||scene.section.get().is_some()>{move||if editing(){"Right-drag to orbit · Shift-drag to pan · Scroll to zoom"}else{"Drag to orbit · Shift-drag to pan · Scroll to zoom"}}</small>
                <button hidden=move ||scene.viewer.get() title="Reset camera" on:click=move |_|scene.reset()>"Fit"</button>
                <button aria-expanded=move ||scene.options.get().to_string() aria-controls="view-options"
                    on:click=move |_|{edits.detection.menu.set(false);tools.menu.set(false);scene.options.update(|v| *v = !*v)}>"View options"</button>
                <div id="view-options" class="view-options panel" hidden=move ||!scene.options.get()>
                    <section::Options scene/>
                    <label hidden=move ||!scene.viewer.get()||scene.cut().is_none()>"Lower layers"
                        <select aria-label="Lower layers" on:change=move |e|{
                            scene.lower.set(match event_target_value(&e).as_str(){
                                "visible"=>Lower::Visible,"hidden"=>Lower::Hidden,_=>Lower::Dimmed
                            });
                            scene.schedule();
                        }>
                            <option value="dimmed">"Dimmed"</option>
                            <option value="visible">"Visible"</option>
                            <option value="hidden">"Hidden"</option>
                        </select>
                    </label>
                    <button aria-pressed=move ||scene.simplified.get().to_string()
                        on:click=move |_|{scene.simplified.update(|v| *v = !*v);scene.schedule()}>"Simple colors"</button>
                    <button hidden=move ||!scene.viewer.get() title="Reset camera" on:click=move |_|scene.reset()>"Fit"</button>
                </div>
            </div>
        </section>
        <div class="confirm-overlay" hidden=move||!edits.confirm.get() role="dialog" aria-modal="true" aria-labelledby="discard-title">
            <section class="confirm">
                <h1 id="discard-title">"Discard unsaved changes?"</h1>
                <div class="row"><button node_ref=cancel_discard on:click=move |_|edits.confirm.set(false)>"Cancel"</button>
                <button class="primary" on:click=move |_|leave()>"Discard"</button></div>
            </section>
        </div>
    }
}

#[component]
fn LayerTools(scene: Scene, height: u32) -> impl IntoView {
    let hidden =
        move || !scene.viewer.get() || scene.cut().is_none() || scene.failure.with(Option::is_some);
    let text = move || format!("Layer {} of {height}", scene.layer.get() + 1);
    let scrub = move |e: ev::Event| {
        if let Ok(n) = event_target_value(&e).parse::<u32>() {
            scene.move_to(n.saturating_sub(1))
        }
    };
    view! {
        <div class="scrub panel row" hidden=hidden>
            <button disabled=move ||scene.layer.get()==0 on:click=move |_|scene.move_to(scene.layer.get_untracked().saturating_sub(1))>"← Previous"</button>
            <div class="layer-track">
                <div class="ticks" aria-hidden="true">
                    {(0..height).filter(|_|(2..=40).contains(&height)).map(|_|view!{<i/>}).collect_view()}
                </div>
                <input type="range" min="1" max=height step="1" aria-label="Layer" disabled={height<2}
                    prop:value=move ||scene.layer.get()+1 aria-valuetext=text
                    on:input=scrub/>
            </div>
            <button disabled=move ||{scene.layer.get()+1>=height} on:click=move |_|scene.move_to(scene.layer.get_untracked()+1)>"Next →"</button>
        </div>
        <output class="layer-count" hidden=hidden>{text}</output>
    }
}
