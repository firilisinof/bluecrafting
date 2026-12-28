use leptos::{ev, prelude::*};
use renderer::{Cut, Lower};

use super::Scene;

impl Scene {
    pub(super) fn set_section(self, cut: Option<Cut>) {
        self.discard_targets();
        self.section.set(cut);
        self.reset_corners();
        self.schedule();
    }

    fn orient(self, name: &str) {
        let axis = match name {
            "X" => 0,
            "Y" => 1,
            "Z" => 2,
            _ => return self.set_section(None),
        };
        // inspect the picked position first, otherwise start halfway through the crop
        let key = untrack(|| self.visible());
        let layer = self.project.with_value(|p| {
            let b = p.volume.bounds;
            key.and_then(|k| p.volume.anchor(k)).map_or_else(
                || b.size()[axis] / 2,
                |cell| cell[axis].abs_diff(b.min[axis]),
            )
        });
        self.set_section(Some(Cut {
            axis,
            layer,
            lower: Lower::Hidden,
        }));
    }
}

fn name(cut: Cut) -> &'static str {
    ["X", "Y", "Z"][cut.axis]
}

#[component]
pub(super) fn Options(scene: Scene) -> impl IntoView {
    view! {
        <label hidden=move||scene.viewer.get()>"Cross section"
            <select aria-label="Cross section" prop:value=move||scene.section.get().map_or("",name)
                on:change=move|e|scene.orient(&event_target_value(&e))>
                <option value="">"Off"</option>
                <option value="Y">"Horizontal at Y"</option>
                <option value="X">"Vertical at X"</option>
                <option value="Z">"Vertical at Z"</option>
            </select>
        </label>
        <button hidden=move||scene.viewer.get()||scene.section.get().is_none_or(|c|c.axis!=1)
            aria-pressed=move||scene.section.get().is_some_and(|c|c.lower==Lower::Visible).to_string()
            on:click=move|_|if let Some(mut cut)=scene.section.get_untracked(){
                cut.lower=if cut.lower==Lower::Hidden {Lower::Visible} else {Lower::Hidden};
                scene.set_section(Some(cut));
            }>"Show below"</button>
    }
}

#[component]
pub(super) fn Scrub(scene: Scene) -> impl IntoView {
    let bounds = scene.project.with_value(|p| p.volume.bounds);
    let cut = move || {
        scene.section.get().unwrap_or(Cut {
            axis: 1,
            layer: 0,
            lower: Lower::Hidden,
        })
    };
    let min = move || bounds.min[cut().axis];
    let max = move || bounds.max[cut().axis];
    let value = move || min() + cut().layer as i32;
    let change = move |e: ev::Event| {
        let Some(mut c) = scene.section.get_untracked() else {
            return;
        };
        let v = event_target_value(&e)
            .parse::<i32>()
            .unwrap_or_else(|_| untrack(value));
        let next = v.clamp(bounds.min[c.axis], bounds.max[c.axis]);
        event_target::<web_sys::HtmlInputElement>(&e).set_value(&next.to_string());
        c.layer = next.abs_diff(bounds.min[c.axis]);
        scene.set_section(Some(c));
    };
    view! {
        <div class="section-track row" hidden=move||scene.viewer.get()||scene.section.get().is_none()>
            <label class="row">{move||name(cut())}
                <input type="number" aria-label="Section coordinate" min=min max=max step=1 prop:value=value
                    on:change=change on:keydown=move |e|if e.key()=="Enter" {
                        let _ = event_target::<web_sys::HtmlInputElement>(&e).blur();
                    }/>
            </label>
            <div class="layer-track">
                <input type="range" min=min max=max step=1 aria-label="Section position"
                    disabled=move||min()==max() prop:value=value on:input=change/>
            </div>
            <button aria-label="Close section" title="Close section" on:click=move|_|scene.set_section(None)>"×"</button>
        </div>
    }
}
