use std::sync::Arc;

use blueprint::{Card, OpenBuild, Saved, Volume};
use gloo_net::http::Request;
use leptos::{html, prelude::*, task::spawn_local};

use crate::{Import, OpenWorld, Page, Project, Source, Ui, decode_json, focus, release, send};

impl Ui {
    fn resume(
        self,
        id: String,
        viewer: bool,
        opener: Option<web_sys::HtmlElement>,
        reload: Callback<()>,
    ) {
        self.discard_pending();
        self.opener.set_value(opener);
        let epoch = self.epoch.get_untracked();
        self.dialog.set(Some(Import::Restoring));
        spawn_local(async move {
            if let Err(why) = self.restore(epoch, &id, viewer).await
                && self.epoch.get_untracked() == epoch
            {
                self.discard_pending();
                self.dialog.set(Some(Import::Unavailable(why, reload)))
            }
        });
    }

    async fn restore(self, epoch: u32, id: &str, viewer: bool) -> Result<(), String> {
        let supported = renderer::is_browser_webgpu_supported().await;
        if self.epoch.get_untracked() != epoch {
            return Ok(());
        }
        if !supported {
            self.close();
            self.page.set(Page::NoGpu(
                "WebGPU unavailable. Use a browser with WebGPU and enable hardware acceleration."
                    .into(),
            ));
            return Ok(());
        }
        let opened = send(Request::post(&format!("/api/builds/{id}/open")))
            .await?
            .json::<OpenBuild>()
            .await
            .map_err(|_| "Cannot read the saved build. Try again.")?;
        if self.epoch.get_untracked() != epoch {
            release(opened.job);
            return Ok(());
        }
        let path = format!("/api/worlds/{}/crops/1", opened.job);
        let signal = self.pending_reads(opened.job)?;
        let data = send(Request::get(&format!("{path}/data")).abort_signal(Some(&signal)))
            .await?
            .binary()
            .await
            .map_err(|_| "Cannot read the saved crop. Try again.")?;
        if self.epoch.get_untracked() == epoch {
            let volume = Arc::new(Volume::decode(&data)?);
            let project = Project {
                version: opened.version,
                volume,
                source: Source::Library(opened.saved),
                viewer,
                path,
            };
            self.adopt(Page::Editor(Arc::new(project)));
        }
        Ok(())
    }
}

#[derive(Clone)]
enum Focus {
    Search,
    Card(String),
}

#[component]
fn ImportLibrary(
    ui: Ui,
    query: RwSignal<String>,
    refresh: Callback<Focus>,
    #[prop(optional)] menu_only: bool,
) -> impl IntoView {
    let desktop = crate::desktop();
    let open = move |opener| {
        ui.discard_pending();
        ui.opener.set_value(opener);
        let id = ui.epoch.get_untracked();
        ui.dialog.set(Some(Import::Copying(id)));
        let reload = Callback::new(move |()| {
            query.set(String::new());
            refresh.run(Focus::Search);
        });
        spawn_local(async move {
            let result = match send(Request::post(&format!("/api/library/import/{id}"))).await {
                Ok(response) if response.status() == 204 => {
                    ui.cancel_import();
                    return;
                }
                Ok(response) => response.text().await.map_err(|_| {
                    "Could not read the import summary. Check your library.".to_owned()
                }),
                Err(error) => Err(error),
            };
            ui.dialog.set(Some(Import::Copied(result, reload)));
        });
    };
    if desktop {
        let listener = leptos::leptos_dom::helpers::window_event_listener_untyped(
            "bluecrafting-import",
            move |event| {
                use wasm_bindgen::JsCast;
                if ui.dialog.get_untracked().is_none()
                    && matches!(document().query_selector("[aria-modal=true]"), Ok(None))
                {
                    event.prevent_default();
                    open(
                        document()
                            .active_element()
                            .and_then(|el| el.dyn_into().ok()),
                    );
                }
            },
        );
        on_cleanup(move || listener.remove());
    }
    (desktop&&!menu_only).then(||view!{<button on:click=move |e|open(focus::button(&e)) title="Copy builds from an existing data folder">"Import library…"</button>})
}

async fn list_cards(copying: RwSignal<bool>) -> Result<Vec<Card>, String> {
    loop {
        let response = send(Request::get("/api/builds")).await?;
        if response.status() != 202 {
            return decode_json(response).await;
        }
        if copying.try_set(true).is_some() {
            return Err("Library closed.".into());
        }
        gloo_timers::future::TimeoutFuture::new(300).await;
    }
}

#[component]
pub fn Library(ui: Ui) -> impl IntoView {
    let cards = RwSignal::new(None::<Result<Vec<Card>, String>>);
    let copying = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let focus = StoredValue::new(None::<Focus>);
    let load = move || {
        copying.set(false);
        cards.set(None);
        spawn_local(async move {
            cards.try_set(Some(list_cards(copying).await));
        });
    };
    let refresh = Callback::new(move |target: Focus| {
        focus.set_value(Some(target));
        load();
    });
    let retry = move |_| refresh.run(focus.get_value().unwrap_or(Focus::Search));
    load();
    view! {
        {move||match cards.get(){
            None=>view!{<section class="center" role="status">{move||if copying.get(){
                "Still copying builds and game files…"
            }else{
                "Opening library…"
            }}</section>}.into_any(),
            Some(Err(message))=>view!{
                <section class="center" role="alert">
                    <h1>"Cannot load the library"</h1>
                    <p>{message}</p>
                    <div class="row"><button node_ref=focus::initial_button() on:click=retry>"Retry"</button><OpenWorld ui/></div>
                </section>
            }.into_any(),
            Some(Ok(list)) if list.is_empty()=>view!{
                <section class="center">
                    <OpenWorld ui focus=focus.get_value().is_some()/>
                    <ImportLibrary ui query refresh/>
                </section>
            }.into_any(),
            Some(Ok(list))=>view!{<Shelves ui list query refresh focus=focus.get_value()/>}.into_any()
        }}
    }
}

#[derive(Clone)]
enum Action {
    Rename(Saved),
    Delete(Saved),
}

#[derive(Clone, Copy)]
struct Actions {
    menu: RwSignal<Option<String>>,
    dialog: RwSignal<Option<Action>>,
    trigger: StoredValue<Option<NodeRef<html::Button>>>,
    refresh: Callback<Focus>,
}

impl Actions {
    fn close(self) {
        self.menu.set(None);
        self.dialog.set(None);
        focus::after_layout(
            self.trigger
                .get_value()
                .and_then(|b| b.try_get_untracked().flatten()),
        );
    }
}

#[component]
fn Shelves(
    ui: Ui,
    list: Vec<Card>,
    query: RwSignal<String>,
    refresh: Callback<Focus>,
    focus: Option<Focus>,
) -> impl IntoView {
    let actions = Actions {
        menu: RwSignal::new(None),
        dialog: RwSignal::new(None),
        trigger: StoredValue::new(None),
        refresh,
    };
    let filter = Memo::new(move |_| query.with(|text| text.trim().to_lowercase()));
    let names = list
        .iter()
        .map(|card| card.saved.name.to_lowercase())
        .collect::<Vec<_>>();
    let search = NodeRef::<html::Input>::new();
    let target = match focus {
        Some(Focus::Card(id))
            if list.iter().zip(&names).any(|(card, name)| {
                card.saved.id == id && name.contains(&filter.get_untracked())
            }) =>
        {
            Some(id)
        }
        Some(_) => {
            search.on_load(|el| {
                let _ = el.focus();
            });
            None
        }
        None => None,
    };
    let empty = move || filter.with(|q| !names.iter().any(|name| name.contains(q)));
    let modal = move || actions.dialog.with(Option::is_some);
    let cancel = Callback::new(move |()| actions.close());
    let reload = Callback::new(move |()| refresh.run(Focus::Search));
    let done = Callback::new(move |(_, saved): (String, Option<Saved>)| {
        refresh.run(saved.map_or(Focus::Search, |s| Focus::Card(s.id)));
    });
    view! {
        <header class="topbar" inert=modal on:click=move |_|actions.menu.set(None)>
            <OpenWorld ui/><ImportLibrary ui query refresh menu_only=true/>
            <input node_ref=search type="search" aria-label="Search builds" placeholder="Search builds" autocomplete="off"
                prop:value=move ||query.get()
                on:input=move |e|{actions.menu.set(None);query.set(event_target_value(&e))}/>
        </header>
        <section class="library" aria-label="Saved builds" inert=modal on:click=move |_|actions.menu.set(None)>
            <ul hidden=empty.clone()>
                {list.into_iter().map(|card|{
                    let focus = target.as_ref() == Some(&card.saved.id);
                    view!{<Entry ui card filter actions focus/>}
                }).collect_view()}
            </ul>
            <div class="center" hidden=move ||!empty()>
                <p role="status">"No matching builds"</p>
                <button on:click=move |_|query.set(String::new())>"Clear search"</button>
            </div>
        </section>
        {move||actions.dialog.get().map(|action|match action{
            Action::Rename(saved)=>view!{
                <div class="confirm-overlay" role="dialog" aria-modal="true" aria-labelledby="rename-title">
                    <section class="confirm rename">
                        <h1 id="rename-title">"Rename build"</h1>
                        <crate::name::NameField initial=saved.name.clone() saved=Some(saved) job=None done cancel refresh=reload/>
                    </section>
                </div>
            }.into_any(),
            Action::Delete(saved)=>view!{<DeleteBuild saved cancel refresh/>}.into_any(),
        })}
    }
}

#[component]
fn Entry(ui: Ui, card: Card, filter: Memo<String>, actions: Actions, focus: bool) -> impl IntoView {
    let saved = card.saved;
    let build = StoredValue::new(saved.clone());
    let trigger = NodeRef::<html::Button>::new();
    if focus {
        trigger.on_load(|el| {
            let _ = el.focus();
        });
    }
    let expanded = move || {
        actions
            .menu
            .with(|active| build.with_value(|s| active.as_ref() == Some(&s.id)))
    };
    let [x, y, z] = saved.size;
    let size = format!("{x} × {z} × {y}");
    let name = saved.name;
    let lower = name.to_lowercase();
    let damaged = card.warning.is_some();
    let label = card
        .warning
        .as_ref()
        .map_or_else(|| format!("Open {name}"), |why| format!("{name}. {why}"));
    let id = saved.id;
    let url = format!("/api/builds/{id}/{}/thumbnail", saved.token);
    let missing = RwSignal::new(!card.thumbnail);
    // a failed read can disable the thumbnail and name, but the menu stays available
    let reload = Callback::new(move |()| actions.refresh.run(Focus::Card(build.get_value().id)));
    let open = move |e| ui.resume(id.clone(), true, focus::button(&e), reload);
    view! {
        <li hidden=move||filter.with(|q|!lower.contains(q))>
            <button class="thumbnail" aria-label=label disabled=damaged on:click=open.clone()>
                {if let Some(warning)=card.warning {
                    view!{<span class="damaged">{warning}</span>}.into_any()
                }else{
                    view!{
                        <img alt=format!("Preview of {name}") loading="lazy"
                            hidden=move||missing.get() src=card.thumbnail.then_some(url)
                            on:error=move |_|missing.set(true)/>
                        <span hidden=move||!missing.get()>"Preview unavailable"</span>
                    }.into_any()
                }}
            </button>
            <div class="card-info">
                <div>
                    <button class="card-name" title=name.clone() disabled=damaged on:click=open>{name.clone()}</button>
                    <small hidden=damaged>{size}</small>
                </div>
                <div class="card-actions"
                    on:keydown=move |e|if e.key()=="Escape"&&expanded(){actions.close()}>
                    <button class="more" node_ref=trigger aria-label=format!("{name} options")
                        aria-expanded=move||expanded().to_string()
                        on:click=move |e|{
                            e.stop_propagation();
                            if expanded(){actions.close()}else{
                                actions.trigger.set_value(Some(trigger));
                                actions.menu.set(Some(build.get_value().id));
                            }
                        }>"•••"</button>
                    <div class="options" role="group" aria-label="Build options" hidden=move ||!expanded()>
                        <button hidden=damaged on:click=move |_|ui.resume(build.get_value().id,false,trigger.get_untracked().map(Into::into),reload)>"Edit"</button>
                        <button hidden=damaged on:click=move |_|actions.dialog.set(Some(Action::Rename(build.get_value())))>"Rename"</button>
                        <button class="destructive" on:click=move |_|actions.dialog.set(Some(Action::Delete(build.get_value())))>"Delete"</button>
                    </div>
                </div>
            </div>
        </li>
    }
}

#[component]
fn DeleteBuild(saved: Saved, cancel: Callback<()>, refresh: Callback<Focus>) -> impl IntoView {
    let path = format!("/api/builds/{}/{}", saved.id, saved.token);
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let stale = move || error.with(|text| text.as_deref() == Some(blueprint::STALE_BUILD));
    let focus = NodeRef::<html::Button>::new();
    focus.on_load(move |el| {
        let _ = el.focus();
    });
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let req = Request::delete(&path);
        spawn_local(async move {
            let result = send(req).await;
            if busy.is_disposed() {
                return;
            }
            match result {
                Ok(_) => refresh.run(Focus::Search),
                Err(why) => {
                    busy.set(false);
                    error.set(Some(why));
                    focus::after_layout(focus.get_untracked());
                }
            }
        });
    };
    view! {
        <div class="confirm-overlay" role="dialog" aria-modal="true" aria-labelledby="delete-title"
            on:keydown=move |e|if e.key()=="Escape"&&!busy.get_untracked(){cancel.run(())}>
            <section class="confirm">
                <h1 id="delete-title">{format!("Delete “{}”?",saved.name)}</h1>
                <p>"This removes the saved build and its excluded blocks. Your world stays unchanged."</p>
                <p role="alert" hidden=move||error.with(Option::is_none)>{move||error.get()}</p>
                <div class="row">
                    <button node_ref=focus disabled=move||busy.get() on:click=move |_|cancel.run(())>"Cancel"</button>
                    <button class="destructive" hidden=stale disabled=move||busy.get() on:click=remove>"Delete"</button>
                    <button class="primary" hidden=move||!stale() on:click=move |_|refresh.run(Focus::Search)>"Refresh library"</button>
                </div>
            </section>
        </div>
    }
}
