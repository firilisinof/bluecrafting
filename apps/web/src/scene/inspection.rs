use leptos::prelude::*;

use super::Scene;
use crate::Icon;

impl Scene {
    pub(super) fn measuring(self) -> bool {
        self.viewer.get() && self.measure.get()
    }

    fn included_at_cut(self, key: u32) -> Option<u32> {
        let cut = self.cut();
        self.project.with_value(|p| {
            let pos = p.volume.anchor(key)?;
            let cell = std::array::from_fn(|i| pos[i].abs_diff(p.volume.bounds.min[i]));
            cut.is_none_or(|c| c.includes(cell)).then_some(key)
        })
    }

    pub(super) fn visible(self) -> Option<u32> {
        if self.measuring() {
            return None;
        }
        self.included_at_cut(self.picked.get()?)
    }

    pub(super) fn highlights(self) -> [Option<u32>; 2] {
        let keys = if self.measuring() {
            let points = self
                .ends
                .get()
                .map(|key| key.and_then(|k| self.included_at_cut(k)));
            if points[0].is_none() {
                [None; 2]
            } else {
                points
            }
        } else {
            [self.visible(), self.edits.tools.drag_corner.get_value()]
        };
        keys.map(|key| self.anchor_cell(key?))
    }

    pub(super) fn anchor_cell(self, key: u32) -> Option<u32> {
        self.project
            .with_value(|p| Some(p.volume.bounds.offset(p.volume.anchor(key)?)))
    }

    pub(super) fn select(self, key: Option<u32>) {
        if untrack(|| self.measuring()) {
            self.ends.set(match (key, untrack(|| self.highlights())) {
                (Some(_), [Some(_), None]) => [self.ends.get_untracked()[0], key],
                _ => [key, None],
            });
        } else {
            self.picked.set(key);
        }
        self.schedule();
    }

    fn tool(self, measure: bool) {
        self.pick_id.update_value(|n| *n += 1);
        self.options.set(false);
        self.measure.set(measure);
        self.schedule();
    }

    fn distance(self) -> String {
        let [a, b] = self.highlights();
        let Some(a) = a else {
            return "Pick the first block".into();
        };
        let Some(b) = b else {
            return "Pick the second block".into();
        };
        let bounds = self.project.with_value(|p| p.volume.bounds);
        let (a, b) = (bounds.point(a), bounds.point(b));
        let delta: [u32; 3] = std::array::from_fn(|i| a[i].abs_diff(b[i]));
        match delta.iter().filter(|n| **n != 0).count() {
            0 => "1 block".into(),
            1 => {
                let d = delta.into_iter().sum::<u32>();
                format!("{} blocks with {} between", d + 1, d - 1)
            }
            _ => {
                let d = delta
                    .into_iter()
                    .map(|n| f64::from(n).powi(2))
                    .sum::<f64>()
                    .sqrt();
                format!("{d:.2} blocks between centers")
            }
        }
    }

    fn label(self) -> Vec<String> {
        let Some(key) = self.visible() else {
            return vec![];
        };
        self.project.with_value(|p| {
            let Some([x, y, z]) = p.volume.anchor(key) else {
                return vec![];
            };
            let id = p.volume.identifier(key).unwrap_or_default();
            if self.viewer.get() {
                return vec![self.grid.with_value(|grid| {
                    grid.as_ref()
                        .and_then(|grid| grid.models.names.get(id))
                        .cloned()
                        .unwrap_or_else(|| "Unknown block".into())
                })];
            }
            let name = id.trim_start_matches("minecraft:").replace('_', " ");
            let status = self.grid.with_value(|g| {
                let Some(g) = g else { return "" };
                if !g.selection.included(key) {
                    "Excluded"
                } else if g.selection.decision(key).is_some() {
                    "Added"
                } else if g.selection.class(key) == blueprint::Class::Uncertain {
                    "Uncertain"
                } else {
                    ""
                }
            });
            vec![
                name,
                format!("X {x}"),
                format!("Y {y}"),
                format!("Z {z}"),
                status.into(),
            ]
        })
    }

    // project the same cell as the GPU outline, flipping the leader near the right edge
    fn label_style(self) -> String {
        if !self.viewer.get() {
            return String::new();
        }
        let Some(key) = self.highlights()[0] else {
            return String::new();
        };
        let camera = self.camera.get();
        let [w, h] = camera.viewport;
        let [x, y] = camera.center_of(key);
        let (sin, cos) = camera.yaw.sin_cos();
        let radius = (sin.abs() + cos.abs()) * camera.scale() * 0.5;
        if x < -radius || y < -camera.scale() || x > w + radius || y > h + camera.scale() {
            return "visibility:hidden".into();
        }
        let offset = radius + 42.;
        // reserve the open panel and wrap a long name in the remaining space
        let margin = if self.materials.get() {
            if w <= 980. { 314. } else { 348. }
        } else {
            12.
        };
        let left = x + offset + 220. > w && x > (w + margin - 12.) * 0.5;
        let (edge, transform) = if left {
            (x - offset, "-100%")
        } else {
            (x + offset, "0%")
        };
        let edge = if left {
            edge.max(margin + 88.)
        } else {
            edge.min(w - 100.).max(margin)
        };
        let width_limit = (if left { edge - margin } else { w - 12. - edge }).clamp(88., 208.);
        let top = y
            .max(98.)
            .min(h - if self.cut().is_some() { 105. } else { 30. });
        let leader = if left { "100%" } else { "0%" };
        let dx = x - edge + if left { -radius } else { radius };
        let dy = y - top;
        let width = dx.hypot(dy);
        let angle = dy.atan2(dx);
        format!(
            "left:{edge}px;top:{top}px;max-width:{width_limit}px;transform:translate({transform},-50%);--leader:{leader};--length:{width}px;--angle:{angle}rad"
        )
    }
}

#[component]
pub(super) fn InspectTools(scene: Scene) -> impl IntoView {
    view! {
        <button class="inspect" aria-pressed=move ||(!scene.measure.get()).to_string()
            on:click=move |_|scene.tool(false)><Icon name="inspect"/>"Inspect"</button>
        <button aria-pressed=move ||scene.measure.get().to_string()
            on:click=move |_|scene.tool(true)><Icon name="measure"/>"Measure"</button>
    }
}

#[component]
pub(super) fn Readout(scene: Scene) -> impl IntoView {
    let ready = move || scene.ready.get() && scene.failure.with(Option::is_none);
    view! {
        <output class="pick-label" class:beside=move ||scene.viewer.get()
            style=move ||scene.label_style()
            hidden=move ||!ready()||scene.visible().is_none()>{move ||crate::details(scene.label())}</output>
        <output class="measurement" hidden=move ||!ready()||!scene.measuring()>
            {move ||scene.measuring().then(||scene.distance())}
        </output>
    }
}
