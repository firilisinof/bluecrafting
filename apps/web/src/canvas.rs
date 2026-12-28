use leptos::{ev, html, prelude::*};

// browsers also match :focus-visible after Shift to pan or Escape to dismiss
// use it on focus entry only, then follow the controls the player actually uses
#[derive(Clone, Copy)]
pub struct Aim {
    pub keyboard: RwSignal<bool>,
}

impl Aim {
    pub fn new() -> Self {
        Self {
            keyboard: RwSignal::new(false),
        }
    }

    pub fn focus(self, canvas: NodeRef<html::Canvas>) -> bool {
        let keys = canvas
            .get_untracked()
            .is_some_and(|c| c.matches(":focus-visible") == Ok(true));
        self.keyboard.set(keys);
        keys
    }

    pub fn pointer(self) {
        if self.keyboard.get_untracked() {
            self.keyboard.set(false);
        }
    }
}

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
