use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};
use web_sys::AbortController;

use super::{Footprint, Outline};

#[derive(Clone, Copy)]
pub struct Heights {
    pub fields: [RwSignal<String>; 2],
    pub manual: StoredValue<[bool; 2]>,
    pub pending: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    request: StoredValue<Option<AbortController>, LocalStorage>,
    focused: StoredValue<Option<usize>>,
    suggested: RwSignal<Option<[i32; 2]>>,
    rescan: RwSignal<()>,
}

impl Heights {
    pub fn new() -> Self {
        Self {
            fields: std::array::from_fn(|_| RwSignal::new(String::new())),
            manual: StoredValue::new([false; 2]),
            pending: RwSignal::new(false),
            error: RwSignal::new(None),
            request: StoredValue::new_local(None),
            focused: StoredValue::new(None),
            suggested: RwSignal::new(None),
            rescan: RwSignal::new(()),
        }
    }

    fn abort(self) {
        self.request.try_update_value(|current| {
            if let Some(request) = current.take() {
                request.abort()
            }
        });
    }

    pub fn focus(self, i: usize) {
        self.focused.set_value(Some(i));
    }

    pub fn blur(self, i: usize) {
        // submitting with Enter can remove the map before the browser dispatches blur
        if self.fields[i].is_disposed() {
            return;
        }
        self.focused.set_value(None);
        if self.fields[i].with_untracked(String::is_empty)
            && let Some(pair) = self.suggested.get_untracked()
        {
            self.fields[i].set(pair[i].to_string());
        }
    }

    pub fn placeholder(self, i: usize) -> String {
        self.suggested
            .get()
            .map_or_else(|| "Auto".to_owned(), |pair| pair[i].to_string())
    }

    pub fn value(self, i: usize) -> String {
        let text = self.fields[i].get();
        if text.is_empty()
            && let Some(pair) = self.suggested.get()
        {
            pair[i].to_string()
        } else {
            text
        }
    }

    pub fn edit(self, i: usize, value: String) {
        let empty = value.trim().is_empty();
        self.manual.update_value(|flags| flags[i] = !empty);
        self.fields[i].set(if empty { String::new() } else { value });
        if empty && self.suggested.get_untracked().is_none() && !self.pending.get_untracked() {
            // a restored draft or a canceled scan can have two typed heights and no suggestion
            self.rescan.set(());
        } else if self.manual.get_value() == [true; 2] {
            self.abort();
            self.pending.set(false);
            self.error.set(None);
        }
    }

    pub fn watch(
        self,
        footprint: Footprint,
        selecting: RwSignal<bool>,
        restored: bool,
        path: String,
    ) {
        on_cleanup(move || self.abort());
        Effect::new(move |last: Option<()>| {
            self.rescan.get();
            let drawing = selecting.get();
            let shape = footprint.shape();
            if restored && last.is_none() {
                return;
            }
            self.abort();
            self.suggested.set(None);
            self.error.set(None);
            let manual = self.manual.get_value();
            for (field, fixed) in self.fields.into_iter().zip(manual) {
                if !fixed {
                    field.set(String::new());
                }
            }
            let need = shape.is_ok() && manual != [true; 2];
            self.pending.set(need);
            if !drawing && need {
                self.suggest(&path, shape.unwrap());
            }
        });
    }

    fn suggest(self, path: &str, outline: Outline) {
        let Ok(controller) = AbortController::new() else {
            self.pending.set(false);
            self.error
                .set(Some("Enter Bottom and Top to continue.".into()));
            return;
        };
        let signal = controller.signal();
        self.request.set_value(Some(controller));
        let request = Request::post(path)
            .abort_signal(Some(&signal))
            .json(&outline);
        spawn_local(async move {
            if !outline.1.is_empty() {
                // wait for a pause between polygon clicks
                TimeoutFuture::new(120).await;
            }
            if signal.aborted() {
                return;
            }
            let result = async {
                let request = request.map_err(|_| "Check the outline and try again.")?;
                crate::check_response(request.send().await)
                    .await?
                    .json::<[i32; 2]>()
                    .await
                    .map_err(|_| {
                        "Could not read the suggested heights. Enter Bottom and Top.".to_owned()
                    })
            }
            .await;
            if signal.aborted() || self.pending.is_disposed() {
                return;
            }
            self.request.set_value(None);
            match result {
                Ok(pair) => {
                    self.suggested.set(Some(pair));
                    let fixed = self.manual.get_value();
                    for (i, y) in pair.into_iter().enumerate() {
                        // a focused field shows its suggestion as a placeholder until blur
                        if !fixed[i] && self.focused.get_value() != Some(i) {
                            self.fields[i].set(y.to_string());
                        }
                    }
                }
                Err(message) => self.error.set(Some(message)),
            }
            self.pending.set(false);
        });
    }
}
