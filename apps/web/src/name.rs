use blueprint::{Rename, Saved, title};
use gloo_net::http::Request;
use leptos::{ev, html, prelude::*, task::spawn_local};

use crate::check_response;

async fn rename(saved: &Saved, name: &str, job: Option<String>) -> Result<Saved, String> {
    let req = Rename {
        name: name.to_string(),
        token: saved.token.clone(),
        job,
    };
    let request = Request::post(&format!("/api/builds/{}/rename", saved.id))
        .json(&req)
        .map_err(|_| "Check the name and try again.")?;
    check_response(request.send().await)
        .await?
        .json()
        .await
        .map_err(|_| "Cannot confirm the change. Check the library.".into())
}

#[component]
pub fn NameField(
    initial: String,
    saved: Option<Saved>,
    job: Option<String>,
    done: Callback<(String, Option<Saved>)>,
    cancel: Callback<()>,
    #[prop(optional)] refresh: Option<Callback<()>>,
) -> impl IntoView {
    let field = NodeRef::<html::Input>::new();
    let value = RwSignal::new(initial.clone());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let stale =
        move || refresh.is_some() && error.with(|e| e.as_deref() == Some(blueprint::STALE_BUILD));
    let warning = move || {
        value
            .with(|s| title(s).err().map(String::from))
            .or_else(|| error.get())
    };
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() || untrack(stale) {
            return;
        }
        let input = value.get_untracked();
        let Ok(next) = title(&input) else { return };
        if next == initial {
            cancel.run(());
            return;
        }
        let name = next.to_string();
        let Some(old) = saved.clone() else {
            done.run((name, None));
            return;
        };
        let job = job.clone();
        error.set(None);
        busy.set(true);
        spawn_local(async move {
            let result = rename(&old, &name, job).await;
            if busy.is_disposed() {
                return;
            }
            busy.set(false);
            match result {
                Ok(updated) => done.run((updated.name.clone(), Some(updated))),
                Err(why) => {
                    error.set(Some(why));
                    request_animation_frame(move || {
                        if let Some(el) = field.get_untracked() {
                            let _ = el.focus();
                        }
                    });
                }
            }
        });
    };
    field.on_load(move |el| {
        let _ = el.focus();
        el.select();
    });
    view! {
        <form class="name-field" aria-label="Rename build" on:submit=submit
            on:keydown=move |e|if e.key()=="Escape" && !e.is_composing(){
                e.stop_propagation();
                if !busy.get_untracked(){cancel.run(())}
            }>
            <input node_ref=field type="text" aria-label="Build name" aria-describedby="name-warning" autocomplete="off" disabled=move||busy.get()
                prop:value=move ||value.get() aria-invalid=move||warning().is_some().to_string()
                on:input=move |e|{value.set(event_target_value(&e));error.set(None)}/>
            <button type="submit" class="primary" hidden=stale disabled=move||busy.get()||value.with(|s|title(s).is_err())>"Save"</button>
            {refresh.map(|reload|view!{<button type="button" class="primary" hidden=move||!stale()
                on:click=move |_|reload.run(())>"Refresh library"</button>})}
            <button type="button" disabled=move||busy.get() on:click=move |_|cancel.run(())>"Cancel"</button>
            <p id="name-warning" role="alert" hidden=move||warning().is_none()>{warning}</p>
        </form>
    }
}
