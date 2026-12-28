use std::collections::{HashMap, HashSet};

use blueprint::{Bounds, ChunkIssue, EMPTY, TILE, TILE_AREA, UNGENERATED, UNREADABLE, WORLD_LIMIT};
use gloo_net::http::Request;
use leptos::{ev, html, prelude::*, task::spawn_local};
use renderer::{MapGpu, MapView, Tile, parse_location};
use std::sync::Arc;
use web_sys::{PointerEvent, WheelEvent};

use crate::{
    Page, Ui, World,
    canvas::{self, Crosshair},
    crop::Crop,
    footprint::{CropTools, Drawing, Footprint, ShapeTools},
    send,
};

#[derive(Clone)]
pub struct Draft {
    view: MapView,
    bounds: Bounds,
    manual: [bool; 2],
    pub detect: bool,
    pub polygon: Vec<Tile>,
    field: String,
}

struct Cached {
    slot: u32,
    heights: Vec<i16>,
    issues: Vec<ChunkIssue>,
}

#[derive(Default)]
struct Tiles {
    gpu: Option<MapGpu>,
    loaded: HashMap<Tile, Cached>,
    wanted: Vec<Tile>,
    inflight: HashSet<Tile>,
    drawing: bool,
    failed: HashMap<Tile, String>,
}

impl Tiles {
    fn insert(&mut self, key: Tile, bytes: &[u8]) -> Result<(), String> {
        let issues = ChunkIssue::from_tile(bytes)?;
        let slot = if self.loaded.len() < 1024 {
            self.loaded.len() as u32
        } else {
            let outside = self
                .loaded
                .keys()
                .find(|k| !self.wanted.contains(k))
                .copied()
                .ok_or("Zoom in to see map details.")?;
            self.loaded.remove(&outside).unwrap().slot
        };
        self.gpu
            .as_ref()
            .unwrap()
            .put(slot, &bytes[..TILE_AREA * 4]);
        let heights = bytes[TILE_AREA * 4..TILE_AREA * 6]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(i16::from_le_bytes)
            .collect();
        self.loaded.insert(
            key,
            Cached {
                slot,
                heights,
                issues,
            },
        );
        Ok(())
    }

    fn height(&self, [x, z]: Tile) -> Option<i16> {
        let tile = self.loaded.get(&[x.div_euclid(TILE), z.div_euclid(TILE)])?;
        Some(tile.heights[(z.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize])
    }

    fn issue(&self, pos: Tile) -> Option<String> {
        let tile = self.loaded.get(&pos.map(|n| n.div_euclid(TILE)))?;
        let chunk = pos.map(|n| n.div_euclid(16));
        tile.issues
            .iter()
            .find(|i| i.chunk == chunk)
            .map(|i| i.reason.clone())
    }

    fn draw(&mut self, camera: MapView) -> Result<usize, String> {
        self.drawing = false;
        let rects: Vec<_> = self
            .wanted
            .iter()
            .filter_map(|&key| {
                if self.failed.contains_key(&key) {
                    let mut rect = camera.rect(key, 0);
                    rect[4] = -1.;
                    Some(rect)
                } else {
                    self.loaded.get(&key).map(|t| camera.rect(key, t.slot))
                }
            })
            .collect();
        let ratio = window().device_pixel_ratio().min(2.);
        let size = camera.size.map(|v| (v * ratio).round() as u32);
        self.gpu.as_mut().unwrap().draw(size, &rects)?;
        Ok(self.wanted.len() - rects.len())
    }
}

#[derive(Clone, Copy)]
struct Map {
    warning: RwSignal<Option<String>>,
    path: StoredValue<String>,
    tiles: StoredValue<Tiles, LocalStorage>,
    view: RwSignal<MapView>,
    remaining: RwSignal<usize>,
    failure: RwSignal<Option<String>>,
}

impl Map {
    fn refresh(self) {
        let view = self.view.get_untracked();
        self.tiles.update_value(|t| {
            t.wanted = view.visible();
            t.failed.retain(|key, _| t.wanted.contains(key));
        });
        self.load();
    }

    fn load(self) {
        let mut requests = vec![];
        let mut draw = false;
        self.tiles.update_value(|t| {
            if t.gpu.is_none() {
                return;
            }
            if !t.drawing {
                t.drawing = true;
                draw = true;
            }
            for &key in &t.wanted {
                if t.inflight.len() >= 5 {
                    break;
                }
                if !t.loaded.contains_key(&key)
                    && !t.failed.contains_key(&key)
                    && t.inflight.insert(key)
                {
                    requests.push(key);
                }
            }
        });
        if draw {
            request_animation_frame(move || {
                let Some(camera) = self.view.try_get_untracked() else {
                    return;
                };
                if let Some(result) = self.tiles.try_update_value(|t| t.draw(camera)) {
                    match result {
                        Ok(n) => {
                            self.remaining.set(n);
                            let warning = self.tiles.with_value(|t| {
                                t.wanted.iter().find_map(|k| {
                                    t.failed.get(k).cloned().or_else(|| {
                                        t.loaded.get(k)?.issues.first().map(|i| i.reason.clone())
                                    })
                                })
                            });
                            if self.warning.get_untracked() != warning {
                                self.warning.set(warning);
                            }
                        }
                        Err(msg) => self.failure.set(Some(msg)),
                    }
                }
            });
        }
        for key in requests {
            let url = self
                .path
                .with_value(|path| format!("{path}/tiles/{}/{}", key[0], key[1]));
            spawn_local(async move {
                let result = fetch_tile(&url).await;
                let Some(inserted) = self.tiles.try_update_value(|tiles| {
                    tiles.inflight.remove(&key);
                    if !tiles.wanted.contains(&key) {
                        return Ok(());
                    }
                    result.and_then(|bytes| tiles.insert(key, &bytes))
                }) else {
                    return;
                };
                if let Err(message) = inserted {
                    self.tiles.update_value(|t| {
                        t.failed.insert(key, message);
                    });
                }
                self.load();
            });
        }
    }

    fn retry(self) {
        let path = self.path.with_value(|path| format!("{path}/refresh"));
        spawn_local(async move {
            match send(Request::post(&path)).await {
                Ok(_) => {
                    if self
                        .tiles
                        .try_update_value(|tiles| {
                            tiles.failed.clear();
                            tiles.loaded.clear();
                        })
                        .is_some()
                    {
                        self.refresh();
                    }
                }
                Err(message) => {
                    self.warning.try_set(Some(message));
                }
            }
        });
    }

    fn zoom(self, point: [f64; 2], factor: f64) {
        self.view.update(|v| v.zoom(point, factor));
        self.refresh();
    }

    fn key(self, footprint: Footprint, e: &ev::KeyboardEvent) -> bool {
        let drawing = footprint.drawing.get_untracked();
        if !canvas::shortcuts(e) || matches!(drawing, Some(Drawing::Drag)) {
            return false;
        }
        let view = self.view.get_untracked();
        let center = Footprint::point(view, view.midpoint());
        let polygon = footprint.polygon.get_untracked();
        match e.key().as_str() {
            "+" | "=" => self.zoom(view.midpoint(), 4. / 3.),
            "-" => self.zoom(view.midpoint(), 0.75),
            "Enter" | " " => {
                if !e.repeat() {
                    if polygon {
                        footprint.place(center);
                    } else if drawing.is_some() {
                        footprint.drawing.set(None);
                    } else {
                        let previous = footprint.corners.get_untracked();
                        footprint.drawing.set(Some(Drawing::Keyboard { previous }));
                        footprint.corners.set(Some([center; 2]));
                    }
                }
            }
            "Backspace" | "Delete" if polygon => footprint.undo_point(),
            "Escape" => {
                let Some(Drawing::Keyboard { previous }) = drawing else {
                    return false;
                };
                footprint.corners.set(previous);
                footprint.drawing.set(None);
            }
            key => {
                let Some(step) = canvas::arrows(key) else {
                    return false;
                };
                let n = if e.shift_key() { 10 } else { 1 };
                let point = std::array::from_fn(|i| {
                    (center[i] + n * step[i]).clamp(-WORLD_LIMIT, WORLD_LIMIT)
                });
                self.view.update(|v| v.jump(point));
                if drawing.is_some() {
                    footprint.extend(point);
                }
                self.refresh();
            }
        }
        e.prevent_default();
        true
    }

    fn resize(self, canvas: NodeRef<html::Canvas>) {
        if let Some(area) = canvas.get_untracked() {
            let rect = area.get_bounding_client_rect();
            self.view.update(|v| v.resize(rect.width(), rect.height()));
            self.refresh();
        }
    }
}

async fn fetch_tile(url: &str) -> Result<Vec<u8>, String> {
    send(Request::get(url))
        .await?
        .binary()
        .await
        .map_err(|_| "Could not load a map tile. Try this world again.".into())
}

#[component]
pub fn MapScreen(ui: Ui, world: World) -> impl IntoView {
    let canvas = NodeRef::<html::Canvas>::new();
    let aim = canvas::Aim::new();
    let [x, y, z] = world.info.spawn;
    let local = matches!(
        world.info.spawn_dimension.as_str(),
        "minecraft:overworld" | "overworld"
    );
    let spawn = if local { [x, z] } else { [0, 0] };
    let view = RwSignal::new(
        world
            .draft
            .as_ref()
            .map_or_else(|| MapView::new(spawn), |d| d.view),
    );
    let failure = RwSignal::new(None::<String>);
    let warning = RwSignal::new(None::<String>);
    let map = Map {
        warning,
        view,
        failure,
        path: StoredValue::new(format!(
            "/api/worlds/{}/{}",
            ui.job.get_untracked().unwrap(),
            world.index
        )),
        tiles: StoredValue::new_local(Tiles::default()),
        remaining: RwSignal::new(1),
    };
    let footprint = Footprint::new();
    let crop = Crop::new(ui, world.index);
    let drawing = footprint.drawing;
    let pan = RwSignal::new(None::<[f64; 2]>);
    let cursor = RwSignal::new(None::<[f64; 2]>);
    let field = RwSignal::new(String::new());
    if let Some(draft) = &world.draft {
        let Bounds {
            min: [x, y, z],
            max: [a, b, c],
        } = draft.bounds;
        if draft.polygon.is_empty() {
            footprint.corners.set(Some([[x, z], [a, c]]));
        } else {
            footprint.polygon.set(true);
            footprint.points.set(draft.polygon.clone());
        }
        footprint.heights.fields[0].set(y.to_string());
        footprint.heights.fields[1].set(b.to_string());
        footprint.heights.manual.set_value(draft.manual);
        field.set(draft.field.clone());
        footprint.detect.set(draft.detect);
    }
    footprint.heights.watch(
        footprint,
        world.draft.is_some(),
        format!(
            "/api/worlds/{}/{}/heights",
            ui.job.get_untracked().unwrap(),
            world.index
        ),
    );
    let previous = world.clone();
    Effect::new(move |_| {
        let current = footprint.valid().ok();
        if crop
            .requested
            .get_value()
            .is_some_and(|b| Some(b) != current)
        {
            crop.cancel();
        }
        if let Some(volume) = crop.ready.get()
            && let Some((bounds, polygon)) = current
            && volume.bounds == bounds
        {
            let mut world = previous.clone();
            world.draft = Some(Draft {
                view: view.get_untracked(),
                bounds,
                manual: footprint.heights.manual.get_value(),
                polygon,
                detect: footprint.detect.get_untracked(),
                field: field.get_untracked(),
            });
            let path = crop.path(crop.revision.get_untracked());
            ui.page.set(Page::Editor(Arc::new(crate::Project {
                version: world.info.version,
                volume,
                source: crate::Source::Map(world),
                viewer: false,
                path,
            })));
        }
    });
    let invalid = RwSignal::new(false);
    let position = move || {
        let camera = view.get();
        let pos = camera
            .world(cursor.get().unwrap_or(camera.midpoint()))
            .map(|n| n.floor() as i32);
        map.remaining.track();
        let suffix = if map
            .tiles
            .with_value(|t| t.failed.contains_key(&pos.map(|n| n.div_euclid(TILE))))
        {
            "Unreadable".to_owned()
        } else {
            match map.tiles.with_value(|t| t.height(pos)) {
                Some(UNGENERATED) => "Ungenerated".into(),
                Some(UNREADABLE) => "Unreadable".into(),
                Some(EMPTY) => "Empty".into(),
                Some(y) => format!("Y {y}"),
                None => String::new(),
            }
        };
        crate::details([format!("X {}", pos[0]), format!("Z {}", pos[1]), suffix])
    };

    canvas.on_load(move |el| {
        map.resize(canvas);
        spawn_local(async move {
            match MapGpu::open(el, move |text| {
                failure.try_set(Some(text));
            })
            .await
            {
                Ok(gpu) => {
                    if map
                        .tiles
                        .try_update_value(|tiles| tiles.gpu = Some(gpu))
                        .is_some()
                    {
                        map.load();
                    }
                }
                Err(text) => {
                    failure.try_set(Some(text));
                }
            }
        });
    });
    let resize = window_event_listener(ev::resize, move |_| map.resize(canvas));
    on_cleanup(move || resize.remove());
    Effect::new(move |_| {
        if let Some(error) = failure.get() {
            ui.close();
            ui.page.set(Page::NoGpu(error));
        }
    });
    let jump = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let Some(point) = parse_location(&field.get_untracked()) else {
            invalid.set(true);
            return;
        };
        invalid.set(false);
        cursor.set(None);
        view.update(|v| v.jump(point));
        map.refresh();
    };
    let finish_keys = move || {
        if matches!(
            drawing.try_get_untracked().flatten(),
            Some(Drawing::Keyboard { .. })
        ) {
            drawing.set(None);
        }
    };
    let point = |e: &PointerEvent| [f64::from(e.offset_x()), f64::from(e.offset_y())];
    let down = move |e: PointerEvent| {
        aim.pointer();
        finish_keys();
        if let Some(el) = canvas.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        let p = point(&e);
        if e.button() == 0 && !e.shift_key() {
            let point = Footprint::point(view.get_untracked(), p);
            if footprint.polygon.get_untracked() {
                footprint.place(point);
            } else {
                drawing.set(Some(Drawing::Drag));
                footprint.corners.set(Some([point; 2]));
            }
        } else {
            pan.set(Some(p));
        }
    };
    let motion = move |e: PointerEvent| {
        aim.pointer();
        let p = point(&e);
        cursor.set(Some(p));
        if matches!(drawing.get_untracked(), Some(Drawing::Drag)) {
            footprint.extend(Footprint::point(view.get_untracked(), p));
        } else if let Some(start) = pan.get_untracked() {
            pan.set(Some(p));
            view.update(|v| v.pan([p[0] - start[0], p[1] - start[1]]));
            map.refresh();
        }
    };
    let end = move |_: PointerEvent| {
        pan.set(None);
        if matches!(drawing.get_untracked(), Some(Drawing::Drag)) {
            drawing.set(None);
        }
    };
    let wheel = move |e: WheelEvent| {
        aim.pointer();
        e.prevent_default();
        finish_keys();
        map.zoom(
            [f64::from(e.offset_x()), f64::from(e.offset_y())],
            (-e.delta_y() * 0.0025).clamp(-1., 1.).exp(),
        );
    };
    let hovered_warning = move || {
        let camera = view.get();
        let pos = camera
            .world(cursor.get().unwrap_or(camera.midpoint()))
            .map(|n| n.floor() as i32);
        let first = warning.get()?;
        Some(map.tiles.with_value(|t| t.issue(pos)).unwrap_or(first))
    };
    let title = format!(
        "{}\nJava {} ({})\nSpawn {x}, {y}, {z} in {}",
        world.info.name,
        world.info.version,
        world.info.version.data(),
        world.info.spawn_dimension.trim_start_matches("minecraft:")
    );
    view! {
        <header class="topbar"><button on:click=move |_|ui.home()>"Library"</button>
            <span class="world-name" title=title>{world.info.name}</span>
        </header>
        <section class="stage map-stage">
            <form class="jump" on:submit=jump>
                <input aria-label="X, Z" placeholder="X, Z" autocomplete="off" prop:value=move ||field.get()
                    aria-invalid=move ||invalid.get().to_string()
                    on:input=move |e|{field.set(event_target_value(&e));invalid.set(false);}/>
                <p hidden=move ||!invalid.get() role="alert">"Enter X, Z between -29999984 and 29999984."</p>
            </form>
            <ShapeTools footprint/>
            <span id="map-keys" hidden>"Arrows move one block. Hold Shift to move ten. Plus and minus zoom. Enter sets a corner. Escape cancels a rectangle. Backspace removes the last polygon point."</span>
            <canvas node_ref=canvas aria-label="World map" tabindex="0" role="application" aria-describedby="map-keys" class:dragging=move ||pan.get().is_some()
                class:aiming=aim.keyboard
                on:keydown=move |e|if pan.get_untracked().is_none() && map.key(footprint,&e){aim.keyboard.set(true);cursor.set(None)}
                on:focus=move |_|if aim.focus(canvas){cursor.set(None)} on:blur=move |_|finish_keys()
                on:pointerdown=down on:pointermove=motion on:pointerup=end
                on:pointercancel=end on:pointerleave=move |_|cursor.set(None)
                on:contextmenu=move |e|e.prevent_default() on:wheel=wheel/>
            <CropTools footprint view proceed=Callback::new(move |bounds|crop.start(bounds))/>
            <div class="crosshair" aria-hidden="true"><Crosshair/></div>
            <div class="crop-result row" hidden=move ||crop.progress.get().is_none()>
                <span>"Reading selection"</span>
                <progress aria-label="Reading selection" max="100" value=move ||crop.progress.get().unwrap_or_default()></progress>
                <button on:click=move |_|crop.cancel()>"Cancel"</button>
            </div>
            <div class="crop-result row" role="alert" hidden=move ||crop.error.get().is_none()>
                <span>{move ||crop.error.get()}</span>
                <button on:click=move |_|crop.retry()>"Retry crop"</button>
                <button on:click=move |_|crop.cancel()>"Adjust"</button>
                <button on:click=move |e|{crop.cancel();ui.open(e)}>"Choose another"</button>
            </div>
            <div class="map-warning row" role="alert" hidden=move ||warning.get().is_none() || crop.progress.get().is_some() || crop.error.get().is_some()>
                <span>{hovered_warning}</span>
                <button on:click=move |_|map.retry()>"Retry"</button>
                <button class="primary" on:click=move |e|{crop.cancel();ui.open(e)}>"Choose another"</button>
            </div>
            <div class="map-nav row">
                <button title=if local {"Return to spawn"} else {"Spawn is in another dimension. Return to the Overworld origin."} on:click=move |_|{
                    view.update(|v|v.jump(spawn));cursor.set(None);field.set(String::new());invalid.set(false);map.refresh();
                }>{if local {"Spawn"}else{"Origin"}}</button>
                <button aria-label="Zoom out" on:click=move |_|map.zoom(view.get_untracked().midpoint(),0.75)>"−"</button>
                <button aria-label="Zoom in" on:click=move |_|map.zoom(view.get_untracked().midpoint(),4./3.)>"+"</button>
            </div>
            <div class="map-status row">
                <output>{position}</output>
                <span class="loading" hidden=move ||map.remaining.get()==0 role="status">"Loading map…"</span>
            </div>
        </section>
    }
}
