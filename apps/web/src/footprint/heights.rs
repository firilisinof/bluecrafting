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
    deferred: StoredValue<Option<i32>>,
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
            deferred: StoredValue::new(None),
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
        self.focused.set_value(None);
        if let Some(y) = self.deferred.get_value() {
            self.fields[i].set(y.to_string());
            self.deferred.set_value(None);
            self.pending.set(false);
        }
    }

    pub fn edit(self, i: usize, value: String) {
        self.manual.update_value(|flags| flags[i] = true);
        self.fields[i].set(value);
        if self.deferred.get_value().is_some() {
            self.deferred.set_value(None);
            self.pending.set(false);
        }
        if self.manual.get_value() == [true; 2] {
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
            let drawing = selecting.get();
            let shape = footprint.shape();
            if restored && last.is_none() {
                return;
            }
            self.abort();
            self.deferred.set_value(None);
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
                    let fixed = self.manual.get_value();
                    for (i, y) in pair.into_iter().enumerate() {
                        if fixed[i] {
                            continue;
                        }
                        // do not insert text between focus and the player's first keystroke
                        if self.focused.get_value() == Some(i) {
                            self.deferred.set_value(Some(y));
                        } else {
                            self.fields[i].set(y.to_string());
                        }
                    }
                }
                Err(message) => self.error.set(Some(message)),
            }
            self.pending.set(self.deferred.get_value().is_some());
        });
    }
}
