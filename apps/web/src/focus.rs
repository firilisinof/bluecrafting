use leptos::{ev, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

pub fn initial_button() -> NodeRef<leptos::html::Button> {
    let node = NodeRef::<leptos::html::Button>::new();
    node.on_load(|el| {
        let _ = el.focus();
    });
    node
}

pub fn button(event: &ev::MouseEvent) -> Option<HtmlElement> {
    event_target::<Element>(event)
        .closest("button")
        .ok()??
        .dyn_into()
        .ok()
}

// resolve node refs now, before navigation can dispose the component
pub fn after_layout(target: Option<impl Into<HtmlElement>>) {
    let Some(el) = target.map(Into::into) else {
        return;
    };
    let before = document().active_element();
    request_animation_frame(move || {
        let current = document().active_element();
        if el.is_connected()
            && (current == before || current.is_none_or(|active| active.tag_name() == "BODY"))
        {
            let _ = el.focus();
        }
    });
}

pub fn launcher(panel: &str) {
    if let Ok(Some(button)) = document().query_selector(&format!("button[aria-controls='{panel}']"))
        && let Some(el) = button.dyn_ref::<HtmlElement>()
    {
        let _ = el.focus();
    }
}

pub fn trap_tab(event: ev::KeyboardEvent) {
    if event.key() != "Tab" || event.default_prevented() {
        return;
    }
    let active = event_target::<Element>(&event);
    let Ok(Some(dialog)) = active.closest("[aria-modal=true]") else {
        return;
    };
    let children = dialog.get_elements_by_tag_name("*");
    let mut controls = (0..children.length()).filter_map(|i| {
        let el = children.item(i)?.dyn_into::<HtmlElement>().ok()?;
        (el.tab_index() >= 0 && el.offset_width() > 0 && !el.matches(":disabled").ok()?)
            .then_some(el)
    });
    let Some(first) = controls.next() else { return };
    let last = controls.next_back().unwrap_or_else(|| first.clone());
    let (from, to) = if event.shift_key() {
        (first, last)
    } else {
        (last, first)
    };
    if from.is_same_node(Some(&active)) {
        event.prevent_default();
        let _ = to.focus();
    }
}
