use leptos::{ev, prelude::*};

pub fn arrows(key: &str) -> Option<[i32; 2]> {
    match key {
        "ArrowLeft" => Some([-1, 0]),
        "ArrowRight" => Some([1, 0]),
        "ArrowUp" => Some([0, -1]),
        "ArrowDown" => Some([0, 1]),
        _ => None,
    }
}

pub fn shortcuts(event: &ev::KeyboardEvent) -> bool {
    !event.is_composing() && !event.meta_key() && !event.ctrl_key() && !event.alt_key()
}

#[component]
pub fn Crosshair() -> impl IntoView {
    let arms = "M1 12H8M16 12H23M12 1V8M12 16V23";
    view! {
        <svg aria-hidden="true" width="24" height="24" viewBox="0 0 24 24">
            <path d=arms stroke="var(--paper-deep)" stroke-width="4" stroke-linecap="square"/>
            <path d=arms stroke="var(--focus)" stroke-width="2"/>
        </svg>
    }
}
