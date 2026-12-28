use blueprint::{Bounds, Position};
use extraction::tools::{Combine, Targets, Wand, Work};
use leptos::prelude::*;
use renderer::{Hit, Lower};

use super::{Scene, stroke::Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Wand,
    Brush,
    Box,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wand => "Wand",
            Self::Brush => "Brush",
            Self::Box => "Box",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Tools {
    pub active: RwSignal<Option<Tool>>,
    pub decision: RwSignal<Option<bool>>,
    pub menu: RwSignal<bool>,
    pub wand: RwSignal<Wand>,
    pub combine: RwSignal<Option<Combine>>,
    pub filter: RwSignal<String>,
    pub corners: [RwSignal<String>; 2],
    pub first: RwSignal<Option<Position>>,
    pub preview: RwSignal<Option<Targets>>,
    pub working: RwSignal<bool>,
    pub drag_corner: StoredValue<Option<u32>>,
    pub stroke: StoredValue<Option<Stroke>>,
    pub error: RwSignal<Option<&'static str>>,
}

pub fn coordinate([x, y, z]: Position) -> String {
    format!("{x}, {y}, {z}")
}

fn xyz(text: &str) -> Option<Position> {
    let parse = |s: &str| s.trim().parse::<i32>().ok();
    let mut fields = text.split(',');
    let p = [
        parse(fields.next()?)?,
        parse(fields.next()?)?,
        parse(fields.next()?)?,
    ];
    fields.next().is_none().then_some(p)
}

impl Tools {
    pub fn new(bounds: Bounds) -> Self {
        Self {
            active: RwSignal::new(None),
            decision: RwSignal::new(Some(false)),
            menu: RwSignal::new(false),
            wand: RwSignal::new(Wand::default()),
            combine: RwSignal::new(None),
            filter: RwSignal::new(String::new()),
            corners: [bounds.min, bounds.max].map(|p| RwSignal::new(coordinate(p))),
            first: RwSignal::new(None),
            preview: RwSignal::new(None),
            working: RwSignal::new(false),
            drag_corner: StoredValue::new(None),
            stroke: StoredValue::new(None),
            error: RwSignal::new(None),
        }
    }

    pub fn pending(self) -> bool {
        self.working.get() || self.first.get().is_some() || self.preview.with(Option::is_some)
    }
}

impl Scene {
    pub(in crate::scene) fn scope(self) -> Bounds {
        let mut b = self.project.with_value(|p| p.volume.bounds);
        if let Some(c) = self.section.get_untracked() {
            b.max[c.axis] = b.min[c.axis] + c.layer as i32;
            if c.lower == Lower::Hidden {
                b.min[c.axis] = b.max[c.axis];
            }
        }
        b
    }

    pub(super) fn work<T>(self, f: impl FnOnce(Work<'_>) -> T) -> T {
        let bounds = self.scope();
        self.grid.with_value(|g| {
            let grid = g.as_ref().unwrap();
            self.project.with_value(|p| {
                self.edits.tools.filter.with_untracked(|filter| {
                    f(Work {
                        volume: &p.volume,
                        cells: &grid.cells,
                        selection: &grid.selection,
                        bounds,
                        revealed: grid.reveal,
                        filter,
                    })
                })
            })
        })
    }

    pub(super) fn mark(self, targets: Option<&Targets>) {
        self.gpu.update_value(|g| {
            if let Some(g) = g {
                g.preview(targets.map(Targets::words));
            }
        });
        self.schedule();
    }

    pub(in crate::scene) fn discard_targets(self) {
        let t = self.edits.tools;
        self.pick_id.update_value(|n| *n += 1);
        t.working.set(false);
        t.stroke.set_value(None);
        t.drag_corner.set_value(None);
        t.preview.set(None);
        t.combine.set(None);
        t.error.set(None);
        if t.first.get_untracked().is_some() {
            t.first.set(None);
            self.select(None);
        }
        self.mark(None);
    }

    pub(in crate::scene) fn close_tool(self) {
        self.discard_targets();
        self.edits.tools.active.set(None);
        self.edits.tools.menu.set(false);
    }

    pub(super) fn choose(self, tool: Tool) {
        let e = self.edits;
        let t = e.tools;
        let previous = t.active.get_untracked();
        self.close_tool();
        self.select(None);
        self.options.set(false);
        e.detection.menu.set(false);
        e.error.set(None);
        if previous != Some(tool) {
            t.active.set(Some(tool));
        }
    }

    pub(super) fn mode(self, decision: Option<bool>) {
        let t = self.edits.tools;
        if t.active.get_untracked().is_none() {
            self.choose(Tool::Brush);
        }
        t.decision.set(decision);
        t.menu.set(false);
        self.edits.detection.menu.set(false);
        if decision != Some(false) && !self.edits.terrain.get_untracked() {
            // retain the exact preview even when Add reveals its surroundings
            let first = self
                .picked
                .get_untracked()
                .filter(|_| t.first.get_untracked().is_some());
            self.edits.terrain.set(true);
            self.change_view(true);
            if first.is_some() {
                self.select(first);
            }
        }
    }

    pub(super) fn stage(self, outcome: Result<Targets, &'static str>) {
        let t = self.edits.tools;
        if t.active.get_untracked() == Some(Tool::Wand) {
            t.menu.set(false);
            t.error.set(None);
        } else {
            self.discard_targets();
        }
        match outcome {
            Ok(targets) => {
                t.menu.set(false);
                self.edits.error.set(None);
                self.mark(Some(&targets));
                t.preview.set(Some(targets));
            }
            Err(error) => t.error.set(Some(error)),
        }
    }

    pub(super) fn resize_preview(self, grow: bool) {
        let t = self.edits.tools;
        let change = t.preview.with_untracked(|current| {
            let targets = current.as_ref()?;
            Some(self.work(|work| {
                if grow {
                    work.grow(targets, t.wand.get_untracked())
                } else {
                    work.shrink(targets)
                }
            }))
        });
        if let Some(result) = change {
            self.stage(result);
        }
    }

    fn pick_part(self, key: u32, normal: Position) {
        let t = self.edits.tools;
        let wand = t.wand.get_untracked();
        let outcome = self
            .work(|w| w.wand_face(key, wand, Some(normal)))
            .and_then(|pick| {
                t.preview
                    .with_untracked(|current| match (current, t.combine.get_untracked()) {
                        (Some(initial), Some(op)) => initial.combine(&pick, op, wand.limit),
                        _ => Ok(pick),
                    })
            });
        self.stage(outcome);
    }

    pub(super) fn accept(self) {
        let t = self.edits.tools;
        if let Some(targets) = t.preview.try_update(Option::take).flatten() {
            self.discard_targets();
            self.commit(&targets, t.decision.get_untracked());
        }
    }

    pub(super) fn coordinates(self) {
        let t = self.edits.tools;
        let [a, b] = t.corners.map(|text| text.with_untracked(|s| xyz(s)));
        if let (Some(a), Some(b)) = (a, b) {
            self.stage(self.work(|w| w.rectangle(a, b)));
        } else {
            t.error.set(Some("Enter each corner as X, Y, Z."));
        }
    }

    pub(in crate::scene) fn reset_corners(self) {
        let b = self.scope();
        let [a, z] = self.edits.tools.corners;
        a.set(coordinate(b.min));
        z.set(coordinate(b.max));
    }

    pub(super) fn select_box(self, a: Position, b: Position) {
        let [from, to] = self.edits.tools.corners;
        from.set(coordinate(a));
        to.set(coordinate(b));
        self.stage(self.work(|w| w.rectangle(a, b)));
    }

    pub(in crate::scene) fn edit_key(self, hit: Option<Hit>) {
        let t = self.edits.tools;
        let Some(tool) = t.active.get_untracked() else {
            return;
        };
        let Some(Hit { key, normal }) = hit else {
            if tool == Tool::Wand && t.preview.with_untracked(Option::is_some) {
                t.error
                    .set(Some("Pick a visible block to adjust the preview."));
            } else {
                self.discard_targets();
            }
            return;
        };
        match tool {
            Tool::Wand => self.pick_part(key, normal),
            Tool::Box => {
                let Some(point) = self.project.with_value(|p| p.volume.anchor(key)) else {
                    return;
                };
                if let Some(first) = t.first.get_untracked() {
                    self.select_box(first, point);
                } else {
                    self.discard_targets();
                    self.select(Some(key));
                    t.first.set(Some(point));
                    t.corners[0].set(coordinate(point));
                }
            }
            Tool::Brush => {
                let targets = self.work(|work| {
                    let mut targets = Targets::new(work.volume);
                    work.paint(&mut targets, key);
                    targets
                });
                self.paint(&targets);
            }
        }
    }

    pub(super) fn paint(self, targets: &Targets) {
        let t = self.edits.tools;
        if targets.count() > 0 {
            self.commit(targets, t.decision.get_untracked());
        } else {
            t.error.set(Some("No visible blocks match the brush."));
        }
    }
}
