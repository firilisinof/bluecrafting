use blueprint::{MaterialRequest, Notice, NoticeKind};
use leptos::{prelude::*, task::spawn_local};

use super::List;
use crate::scene::Scene;

fn reason(kind: NoticeKind) -> &'static str {
    match kind {
        NoticeKind::Unknown => "Unknown item mapping",
        NoticeKind::Survival => "No direct survival item",
        NoticeKind::Split => "Only part of this object is included",
        NoticeKind::InPlace => "Shape dirt in place",
        NoticeKind::FromBelow => "Place on the layer below",
        NoticeKind::Flowing => "Flowing, no source here",
        NoticeKind::Waterlogged => "Includes a water source",
    }
}

impl Scene {
    fn locate(self, key: u32) {
        let Some((cell, layer)) = self.project.with_value(|p| {
            let pos = p.volume.anchor(key)?;
            Some((
                p.volume.bounds.offset(pos),
                pos[1].abs_diff(p.volume.bounds.min[1]),
            ))
        }) else {
            return;
        };
        self.pick_id.update_value(|n| *n += 1);
        self.options.set(false);
        self.measure.set(false);
        self.layers.set(true);
        if layer != self.layer.get_untracked() {
            self.layer.set(layer)
        }
        self.camera.update(|c| {
            // expose the target plane and center the cell in the space beside the list
            c.pitch = c.pitch.clamp(0.94, 1.35);
            c.zoom = (c.zoom * 56. / c.scale()).clamp(0.06, 4096.);
            let [x, y] = c.center_of(cell);
            c.pan([c.viewport[0] * 0.5 + 150. - x, c.viewport[1] * 0.5 - y]);
        });
        self.select(Some(key));
    }
}

impl List {
    fn locate(self, notice: &Notice) {
        self.location_error.set(None);
        let cursor = self
            .cursor
            .get_untracked()
            .filter(|n| n.id == notice.id && n.kind == notice.kind && n.multiple);
        let Some(last) = cursor else {
            self.scene.locate(notice.key);
            self.cursor.set(Some(notice.clone()));
            return;
        };
        let request = MaterialRequest {
            layer: self
                .layer_only
                .get_untracked()
                .unwrap_or(false)
                .then(|| self.scene.layer.get_untracked()),
            after: Some(last.key),
        };
        let id = self.epoch.get_value();
        self.locating.set(true);
        spawn_local(async move {
            if !self.active(id) {
                return;
            }
            let next = self.request(request).await;
            if !self.active(id) {
                return;
            }
            self.locating.set(false);
            match next.and_then(|report| {
                report
                    .notices
                    .iter()
                    .find(|n| n.id == last.id && n.kind == last.kind)
                    .cloned()
                    .ok_or_else(|| "This selection changed. Reopen Materials.".to_owned())
            }) {
                Ok(n) => {
                    self.scene.locate(n.key);
                    self.cursor.set(Some(n));
                }
                Err(why) => self.location_error.set(Some((last.kind.incomplete(), why))),
            }
        });
    }
}

#[component]
pub(super) fn Notices(list: List, notices: Vec<Notice>) -> impl IntoView {
    let incomplete = notices.iter().any(|n| n.kind.incomplete());
    let index = usize::from(incomplete);
    let open = list.expanded.get_value()[index];
    let toggle = move |e: web_sys::Event| {
        let expanded = event_target::<web_sys::Element>(&e).has_attribute("open");
        list.expanded
            .try_update_value(|items| items[index] = expanded);
    };
    let rows=notices.into_iter().map(|n|{
        let name=n.name.clone();
        let kind=n.kind;
        let search=n.clone();
        let next=move ||list.cursor.with(|cursor|cursor.as_ref().is_some_and(|c|c.multiple&&c.kind==kind&&c.id==search.id));
        let more=next.clone();
        let label=name.clone();
        view!{
            <li>
                <span>{name}<small>{reason(kind)}</small></span>
                <button aria-label=move ||format!("{} {}",if more(){"Find next"}else{"Find"},label)
                    disabled=move ||list.busy.get()||list.locating.get() on:click=move |_|list.locate(&n)>
                    {move ||if next(){"Next"}else{"Find"}}
                </button>
            </li>
        }
    }).collect_view();
    view! {
        <details class="placement-notes" class:incomplete=incomplete open=open on:toggle=toggle>
            <summary>{if incomplete {"Incomplete totals"}else{"Placement notes"}}</summary>
            {move ||list.location_error.get().filter(|(group,_)|*group==incomplete).map(|(_,why)|view!{<p role="alert">{why}</p>})}
            <ul>{rows}</ul>
        </details>
    }
}
