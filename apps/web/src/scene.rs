use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::{ev, html, prelude::*, task::spawn_local};
use renderer::{Camera, Grid, Models, SceneGpu, Theme};
use web_sys::{PointerEvent, WheelEvent};

use crate::{Page, Project, Ui};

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
    simplified: RwSignal<bool>,
    grid: StoredValue<Option<Grid>>,
    project: StoredValue<Arc<Project>>,
    gpu: StoredValue<Option<SceneGpu>, LocalStorage>,
    camera: RwSignal<Camera>,
    scheduled: StoredValue<bool>,
    picked: RwSignal<Option<u32>>,
    pick_id: StoredValue<u32>,
    failure: RwSignal<Option<String>>,
    progress: RwSignal<u8>,
    faces: RwSignal<usize>,
    ready: RwSignal<bool>,
}

impl Scene {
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
        let picked = self.picked.get_untracked().and_then(|key| {
            self.project
                .with_value(|p| p.volume.anchor(key).map(|pos| p.volume.bounds.offset(pos)))
        });
        let ratio = window().device_pixel_ratio().min(2.) as f32;
        self.gpu.update_value(|gpu| {
            if let Some(gpu) = gpu {
                gpu.simplified = self.simplified.get_untracked();
                if let Err(why) = gpu.draw(camera, ratio, true, picked) {
                    self.failure.set(Some(why));
                } else if self.progress.get_untracked() == 100 && !self.ready.get_untracked() {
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
        let colors = theme(&canvas);
        let path = format!("{}/models", project.path);
        let bytes = crate::send(gloo_net::http::Request::get(&path))
            .await?
            .binary()
            .await
            .map_err(|_| "Could not read the block models.")?;
        if self.camera.is_disposed() {
            return Ok(());
        }
        let models = Models::decode(&bytes, &project.volume)?;
        drop(bytes);
        let failure = self.failure;
        let mut gpu = SceneGpu::open(canvas, &models, colors, move |msg| {
            failure.try_set(Some(msg));
        })
        .await?;
        if self.camera.is_disposed() {
            return Ok(());
        }
        let grid = Grid::new(&project.volume, models);
        let batches = grid.batches();
        let total = batches.len();
        for (i, pos) in batches.into_iter().enumerate() {
            gpu.upload(grid.build(pos)?)?;
            if i % 6 == 5 {
                self.progress.set(((i + 1) * 99 / total) as u8);
                TimeoutFuture::new(0).await;
                if self.camera.is_disposed() {
                    return Ok(());
                }
            }
        }
        self.grid.set_value(Some(grid));
        self.gpu.set_value(Some(gpu));
        self.progress.set(100);
        self.schedule();
        Ok(())
    }

    fn pick(self, point: [f32; 2]) {
        let [w, h] = self.camera.get_untracked().viewport;
        let Some(request) = self
            .gpu
            .with_value(|gpu| gpu.as_ref().map(|g| g.pick([point[0] / w, point[1] / h])))
        else {
            return;
        };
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
            match result {
                Ok(key) => {
                    self.picked.set(key);
                    self.schedule();
                }
                Err(reason) => self.failure.set(Some(reason)),
            }
        });
    }

    fn label(self) -> String {
        let Some(key) = self.picked.get() else {
            return String::new();
        };
        self.project.with_value(|p| {
            let Some(pos) = p.volume.anchor(key) else {
                return String::new();
            };
            let name = p
                .volume
                .identifier(key)
                .unwrap_or_default()
                .trim_start_matches("minecraft:")
                .replace('_', " ");
            let [x, y, z] = pos;
            format!("{name} · X {x} · Y {y} · Z {z}")
        })
    }
}

#[derive(Clone, Copy)]
struct Drag {
    start: [f32; 2],
    last: [f32; 2],
    pan: bool,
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
        grid: StoredValue::new(None),
        simplified: RwSignal::new(false),
        camera: RwSignal::new(Camera::new(bounds.size(), [1.; 2])),
        project: StoredValue::new(project.clone()),
        gpu: StoredValue::new_local(None),
        scheduled: StoredValue::new(false),
        picked: RwSignal::new(None),
        pick_id: StoredValue::new(0),
        failure: RwSignal::new(None),
        progress: RwSignal::new(0),
        faces: RwSignal::new(0),
        ready: RwSignal::new(false),
    };
    let back = move |_| {
        let p = scene.project.get_value();
        let path = p.path.clone();
        spawn_local(async move {
            let _ = gloo_net::http::Request::delete(&path).send().await;
        });
        ui.page.set(Page::Map(p.world.clone()));
    };
    canvas.on_load(move |el| {
        scene.resize(canvas);
        spawn_local(async move {
            if let Err(why) = scene.prepare(el).await {
                scene.failure.try_set(Some(why));
            }
        });
    });
    let resize = window_event_listener(ev::resize, move |_| scene.resize(canvas));
    on_cleanup(move || resize.remove());
    let drag = RwSignal::new(None::<Drag>);
    let point = |e: &PointerEvent| [e.offset_x() as f32, e.offset_y() as f32];
    let down = move |e: PointerEvent| {
        if let Some(el) = canvas.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        let p = point(&e);
        drag.set(Some(Drag {
            start: p,
            last: p,
            pan: e.button() != 0 || e.shift_key(),
            moved: false,
        }));
    };
    let motion = move |e: PointerEvent| {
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
        scene.camera.update(|c| {
            if action.pan {
                c.pan(delta)
            } else {
                c.orbit(delta)
            }
        });
        scene.schedule();
    };
    let up = move |e: PointerEvent| {
        if let Some(Drag {
            pan: false,
            moved: false,
            ..
        }) = drag.get_untracked()
        {
            scene.pick(point(&e))
        }
        drag.set(None);
    };
    let wheel = move |e: WheelEvent| {
        e.prevent_default();
        let p = [e.offset_x() as f32, e.offset_y() as f32];
        scene
            .camera
            .update(|c| c.zoom_at(p, (-e.delta_y() as f32 * 0.0025).clamp(-1., 1.).exp()));
        scene.schedule();
    };
    view! {
        <header class="topbar">
            <div class="row"><button on:click=back>"← Back"</button><strong>{project.world.info.name.clone()}</strong></div>
            <span class="crop-size" title=info>{size}</span>
        </header>
        <section class="stage scene">
            <canvas node_ref=canvas aria-label="3D preview" data-ready=move ||scene.ready.get().to_string()
                data-faces=move ||scene.faces.get() class:dragging=move ||drag.get().is_some()
                on:pointerdown=down on:pointermove=motion on:pointerup=up on:pointercancel=move |_|drag.set(None)
                on:contextmenu=move |e|e.prevent_default() on:wheel=wheel/>
            <div class="building center" hidden=move ||scene.ready.get()||scene.failure.get().is_some()>
                <span>"Preparing 3D preview"</span>
                <progress aria-label="Preparing 3D preview" max="100" value=move ||scene.progress.get().max(2)></progress>
                <button on:click=back>"Cancel"</button>
            </div>
            <div class="building center" role="alert" hidden=move ||scene.failure.get().is_none()>
                <h1>"Cannot draw this preview"</h1>
                <p>{move ||scene.failure.get()}</p>
                <button on:click=back>"Adjust selection"</button>
                <button on:click=move |_|ui.home()>"Back to library"</button>
            </div>
            <output class="pick-label" hidden=move ||scene.picked.get().is_none()>{move ||scene.label()}</output>
            <small class="empty-scene" hidden=move ||!scene.ready.get()||scene.faces.get()!=0>"No blocks in this range. Go back to adjust the bounds."</small>
            <div class="scene-nav row" hidden=move ||!scene.ready.get()>
                <small>"Drag to orbit · Shift-drag to pan · Scroll to zoom"</small>
                <button aria-pressed=move ||scene.simplified.get().to_string() title="Toggle simplified block colors"
                    on:click=move |_|{scene.simplified.update(|v| *v = !*v);scene.schedule()}>"Simple colors"</button>
                <button title="Reset camera" on:click=move |_|scene.reset()>"Fit"</button>
            </div>
        </section>
    }
}
