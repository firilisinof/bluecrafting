use leptos::{ev, html, prelude::*, task::spawn_local};
use web_sys::{PointerEvent, WheelEvent};

use super::Scene;
use crate::canvas;

#[derive(Clone, Copy)]
enum Mode {
    Edit,
    Pan,
    Orbit(Option<u32>),
    Waiting(u32),
}

#[derive(Clone, Copy)]
struct Drag {
    start: [f32; 2],
    last: [f32; 2],
    mode: Mode,
    click: bool,
    moved: bool,
    released: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Navigation {
    pub aim: canvas::Aim,
    scene: Scene,
    drag: RwSignal<Option<Drag>>,
    sequence: StoredValue<u32>,
}

fn point(e: &PointerEvent) -> [f32; 2] {
    [e.offset_x() as f32, e.offset_y() as f32]
}

fn delta(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [b[0] - a[0], b[1] - a[1]]
}

impl Navigation {
    pub fn new(scene: Scene) -> Self {
        Self {
            aim: canvas::Aim::new(),
            scene,
            drag: RwSignal::new(None),
            sequence: StoredValue::new(0),
        }
    }

    pub fn dragging(self) -> bool {
        self.drag.get().is_some_and(|d| !d.released)
    }

    pub fn clear(self) {
        self.drag.set(None);
    }

    fn pivot(self) -> Option<u32> {
        let scene = self.scene;
        untrack(|| {
            if !scene.viewer.get() && scene.edits.tools.active.get().is_some() || scene.measuring()
            {
                return None;
            }
            scene.camera.get().inspection_pivot(scene.highlights()[0]?)
        })
    }

    fn close_panels(self) {
        self.scene.options.set(false);
        self.scene.edits.detection.menu.set(false);
        self.scene.edits.tools.menu.set(false);
    }

    pub fn key(self, e: ev::KeyboardEvent) {
        let scene = self.scene;
        let edits = scene.edits;
        let detecting = edits.detection.progress.get_untracked().is_some();
        if !canvas::shortcuts(&e)
            || self.drag.get_untracked().is_some()
            || !scene.ready.get_untracked()
            || (edits.busy.get_untracked() && !detecting)
            || edits.tools.working.get_untracked()
            || scene.failure.with_untracked(Option::is_some)
        {
            return;
        }
        let center = scene.camera.get_untracked().viewport.map(|n| n * 0.5);
        let key = e.key();
        let action = key.as_str();
        if let Some(step) = canvas::arrows(action) {
            let distance = if e.shift_key() { 1. } else { 12. };
            scene
                .camera
                .update(|c| c.pan(step.map(|n| -distance * n as f32)));
        } else {
            match action {
                "Enter" | " " => {
                    if !detecting && !e.repeat() {
                        self.close_panels();
                        scene.pick(center);
                    }
                }
                "+" | "=" => scene.camera.update(|c| c.zoom_at(center, 4. / 3.)),
                "-" => scene.camera.update(|c| c.zoom_at(center, 0.75)),
                "Home" => scene.reset(),
                "a" | "A" => self.turn(center, [1., 0.]),
                "d" | "D" => self.turn(center, [-1., 0.]),
                "w" | "W" => self.turn(center, [0., 1.]),
                "s" | "S" => self.turn(center, [0., -1.]),
                _ => return,
            }
        }
        e.prevent_default();
        self.aim.keyboard.set(true);
        scene.schedule();
    }

    // a key turn is a completed orbit gesture, including the close-up pivot read
    fn turn(self, start: [f32; 2], axis: [f32; 2]) {
        let movement =
            axis.map(|step| step * 15f32.to_radians() / renderer::Camera::RADIANS_PER_PIXEL);
        let pivot = self.pivot();
        if pivot.is_none() {
            let mut action = Drag {
                start,
                last: std::array::from_fn(|i| start[i] + movement[i]),
                mode: Mode::Orbit(None),
                click: false,
                moved: true,
                released: true,
            };
            self.start_turn(&mut action);
            if matches!(action.mode, Mode::Waiting(_)) {
                self.drag.set(Some(action));
                return;
            }
        }
        self.scene.camera.update(|c| c.orbit(movement, pivot));
    }

    pub fn down(self, canvas: NodeRef<html::Canvas>, e: PointerEvent) {
        self.aim.pointer();
        let scene = self.scene;
        let edits = scene.edits;
        let tools = edits.tools;
        let detecting = edits.detection.progress.get_untracked().is_some();
        if !e.is_primary()
            || !scene.ready.get_untracked()
            || (edits.busy.get_untracked() && !detecting)
            || tools.working.get_untracked()
        {
            return;
        }
        self.close_panels();
        if let Some(el) = canvas.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        let p = point(&e);
        let tool = !scene.viewer.get_untracked() && tools.active.get_untracked().is_some();
        // a drag started during detection stays camera-only even if the result arrives
        let click = !detecting && e.button() == 0 && !e.shift_key();
        let mode = if click && tool {
            Mode::Edit
        } else if e.shift_key() || e.button() != 0 && !(tool && e.button() == 2) {
            Mode::Pan
        } else {
            Mode::Orbit(self.pivot())
        };
        self.drag.set(Some(Drag {
            start: p,
            last: p,
            mode,
            click,
            moved: false,
            released: false,
        }));
    }

    // read once on the first real movement, so a click still needs just one pick
    fn start_turn(self, action: &mut Drag) {
        let scene = self.scene;
        let before = scene.camera.get_untracked();
        if before.zoom <= 1. {
            return;
        }
        let Some(read) = scene.pixel(action.start) else {
            return;
        };
        let id = self.sequence.get_value().wrapping_add(1);
        self.sequence.set_value(id);
        action.mode = Mode::Waiting(id);
        let cut = untrack(|| scene.cut());
        let selection = scene.pick_id.get_value();
        spawn_local(async move {
            let hit = read.await;
            let Some(mut action) = self.drag.try_get_untracked().flatten() else {
                return;
            };
            if !matches!(action.mode, Mode::Waiting(n) if n == id) {
                return;
            }
            if scene.camera.get_untracked() != before
                || scene.pick_id.get_value() != selection
                || untrack(|| scene.cut()) != cut
            {
                return self.clear();
            }
            let key = match hit {
                Ok(hit) => hit.and_then(|h| scene.anchor_cell(h.key)),
                Err(error) => {
                    self.clear();
                    scene.failure.set(Some(error));
                    return;
                }
            };
            // apply the motion accumulated during readback, even for a short completed drag
            action.mode = Mode::Orbit(key);
            self.drag.set((!action.released).then_some(action));
            scene
                .camera
                .update(|c| c.orbit(delta(action.start, action.last), key));
            scene.schedule();
        });
    }

    pub fn motion(self, e: PointerEvent) {
        self.aim.pointer();
        let Some(mut action) = self.drag.get_untracked() else {
            return;
        };
        if !e.is_primary() || action.released {
            return;
        }
        let p = point(&e);
        let movement = delta(action.last, p);
        if !action.moved {
            if movement[0].hypot(movement[1]) < 3. {
                return;
            }
            if matches!(action.mode, Mode::Orbit(None)) {
                self.start_turn(&mut action);
            }
            action.moved = true;
        }
        action.last = p;
        self.drag.set(Some(action));
        let scene = self.scene;
        match action.mode {
            Mode::Waiting(_) => return,
            Mode::Edit => return scene.drag_tool(action.start, p, false),
            Mode::Pan => scene.camera.update(|c| c.pan(movement)),
            Mode::Orbit(key) => scene.camera.update(|c| c.orbit(movement, key)),
        }
        scene.schedule();
    }

    pub fn up(self, e: PointerEvent) {
        if !e.is_primary() {
            return;
        }
        if let Some(mut action) = self.drag.get_untracked() {
            if matches!(action.mode, Mode::Waiting(_)) {
                action.released = true;
                self.drag.set(Some(action));
                return;
            }
            if matches!(action.mode, Mode::Edit) && action.moved {
                self.scene.drag_tool(action.start, point(&e), true);
            } else if action.click && !action.moved {
                self.scene.pick(point(&e));
            }
        }
        self.clear();
    }

    pub fn cancel(self) {
        if let Some(drag) = self.drag.get_untracked() {
            // normal pointer release also sends lostpointercapture
            if drag.released {
                return;
            }
            if matches!(drag.mode, Mode::Edit) {
                self.scene.discard_targets();
                self.scene.select(None);
            }
        }
        self.clear();
    }

    pub fn wheel(self, e: WheelEvent) {
        self.aim.pointer();
        e.prevent_default();
        if self.scene.edits.tools.working.get_untracked() {
            return;
        }
        let p = [e.offset_x() as f32, e.offset_y() as f32];
        self.scene
            .camera
            .update(|c| c.zoom_at(p, (-e.delta_y() as f32 * 0.0025).clamp(-1., 1.).exp()));
        self.scene.schedule();
    }
}
