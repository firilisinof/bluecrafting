use super::{Scene, tools::Tool};
use extraction::tools::Targets;
use leptos::{prelude::*, task::spawn_local};
use renderer::PickMap;

pub struct Stroke {
    path: Vec<[f32; 2]>,
    map: Option<PickMap>,
    targets: Targets,
    released: bool,
}

impl Scene {
    pub(in crate::scene) fn drag_tool(self, start: [f32; 2], p: [f32; 2], released: bool) {
        let t = self.edits.tools;
        let [w, h] = self.camera.get_untracked().viewport;
        let relative = |[x, y]: [f32; 2]| [x / w, y / h];
        if !t.working.get_untracked() {
            if t.active.get_untracked() != Some(Tool::Wand) {
                self.discard_targets();
            }
            if self.scheduled.get_value() {
                self.draw();
            }
            let Some(copy) = self.gpu.with_value(|gpu| gpu.as_ref().map(|g| g.picks())) else {
                return;
            };
            let id = self.pick_id.get_value();
            t.working.set(true);
            t.stroke.set_value(Some(Stroke {
                path: vec![relative(start)],
                map: None,
                targets: self.project.with_value(|p| Targets::new(&p.volume)),
                released: false,
            }));
            spawn_local(async move {
                let read = copy.await;
                if self.pick_id.try_get_value() != Some(id) {
                    return;
                }
                match read {
                    Ok(map) => {
                        t.stroke.update_value(|s| {
                            if let Some(s) = s {
                                s.map = Some(map)
                            }
                        });
                        self.drain_stroke();
                    }
                    Err(error) => {
                        self.discard_targets();
                        self.failure.set(Some(error));
                    }
                }
            });
        }
        t.stroke.update_value(|s| {
            if let Some(s) = s {
                s.path.push(relative(p));
                s.released = released;
            }
        });
        self.drain_stroke();
    }

    fn drain_stroke(self) {
        let t = self.edits.tools;
        let Some(tool) = t.active.get_untracked() else {
            return;
        };
        let brush = tool == Tool::Brush;
        let waiting = t
            .stroke
            .try_update_value(|slot| {
                let s = slot.as_mut()?;
                let map = s.map.as_ref()?;
                if brush {
                    let before = s.targets.count();
                    self.work(|w| {
                        for pair in s.path.windows(2) {
                            map.trace(pair[0], pair[1], |k| {
                                w.paint(&mut s.targets, k);
                            });
                        }
                    });
                    let end = *s.path.last().unwrap();
                    s.path.clear();
                    s.path.push(end);
                    if !s.released && s.targets.count() != before {
                        self.mark(Some(&s.targets));
                    }
                } else if !s.released {
                    // show both corners without filling the whole volume on each pointer event
                    if tool == Tool::Box {
                        t.drag_corner.set_value(map.at(s.path[0]));
                    }
                    self.select(map.at(*s.path.last().unwrap()));
                }
                Some(!s.released)
            })
            .flatten();
        if waiting != Some(false) {
            return;
        }
        let Some(s) = t.stroke.try_update_value(Option::take).flatten() else {
            return;
        };
        if tool == Tool::Wand {
            t.working.set(false);
        } else {
            self.discard_targets();
        }
        self.select(None);
        let map = s.map.unwrap();
        match tool {
            Tool::Brush => self.paint(&s.targets),
            Tool::Wand => self.edit_key(map.hit(*s.path.last().unwrap())),
            Tool::Box => {
                let corner = |pos| self.project.with_value(|p| p.volume.anchor(map.at(pos)?));
                if let (Some(a), Some(b)) = (corner(s.path[0]), corner(*s.path.last().unwrap())) {
                    self.select_box(a, b);
                } else {
                    t.error
                        .set(Some("Start and end the box on visible blocks."));
                }
            }
        }
    }
}
