#![cfg(target_arch = "wasm32")]

mod canvas;
mod crop;
mod focus;
mod footprint;
mod game;
mod images;
mod library;
mod map;
mod name;
mod scene;

use blueprint::{Opening, Volume, WorldInfo};
use gloo_net::http::{Request, RequestBuilder, Response};
use gloo_timers::future::TimeoutFuture;
use leptos::{html, prelude::*, task::spawn_local};
use std::sync::Arc;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(start)]
pub fn start() {
    leptos::mount::mount_to_body(App);
}

async fn send(request: RequestBuilder) -> Result<Response, String> {
    check_response(request.send().await).await
}

async fn check_response(response: Result<Response, gloo_net::Error>) -> Result<Response, String> {
    let response =
        response.map_err(|_| "Local server unreachable. Check the connection and try again.")?;
    if response.ok() {
        Ok(response)
    } else {
        let message = response.text().await.unwrap_or_default();
        Err(if message.is_empty() {
            format!(
                "Local request failed (HTTP {}). Try again.",
                response.status()
            )
        } else {
            message
        })
    }
}

async fn get<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    read_json(Request::get(url)).await
}

async fn read_json<T: serde::de::DeserializeOwned>(request: RequestBuilder) -> Result<T, String> {
    decode_json(send(request).await?).await
}

async fn decode_json<T: serde::de::DeserializeOwned>(response: Response) -> Result<T, String> {
    response
        .json()
        .await
        .map_err(|_| "The local server returned an unreadable response. Try again.".into())
}

#[derive(Clone)]
struct World {
    index: usize,
    info: WorldInfo,
    draft: Option<map::Draft>,
}

#[derive(Clone)]
enum Source {
    Map(World),
    Library(blueprint::Saved),
}

struct Project {
    version: blueprint::JavaVersion,
    volume: Arc<Volume>,
    source: Source,
    viewer: bool,
    path: String,
}

impl Project {
    fn saved(&self) -> Option<&blueprint::Saved> {
        match &self.source {
            Source::Library(saved) => Some(saved),
            Source::Map(_) => None,
        }
    }

    fn back(&self, ui: Ui) {
        let Source::Map(world) = &self.source else {
            ui.home();
            return;
        };
        let path = self.path.clone();
        spawn_local(async move {
            let _ = Request::delete(&path).send().await;
        });
        ui.page.set(Page::Map(world.clone()));
    }
}

#[derive(Clone)]
enum Page {
    Library,
    Map(World),
    Editor(Arc<Project>),
    NoGpu(String),
}

#[derive(Clone)]
enum Import {
    Copying(u32),
    Copied(Result<String, String>, Callback<()>),
    Opening,
    Restoring,
    Unavailable(String, Callback<()>),
    Choose(Vec<WorldInfo>, Vec<String>),
    Error(String),
}

#[derive(Clone, Copy)]
struct Ui {
    pictures: scene::ItemPictures,
    page: RwSignal<Page>,
    job: RwSignal<Option<String>>,
    pending: RwSignal<Option<String>>,
    reader: StoredValue<Option<web_sys::AbortController>, LocalStorage>,
    opener: StoredValue<Option<web_sys::HtmlElement>, LocalStorage>,
    dialog: RwSignal<Option<Import>>,
    prior_error: RwSignal<Option<String>>,
    epoch: RwSignal<u32>,
    crop_id: RwSignal<u32>,
    progress: RwSignal<u8>,
}

fn desktop() -> bool {
    document()
        .document_element()
        .is_some_and(|el| el.has_attribute("data-desktop"))
}

fn release(id: String) {
    spawn_local(async move {
        let _ = Request::delete(&format!("/api/worlds/{id}")).send().await;
    });
}

impl Ui {
    // let the opening POST finish so a late handle can still be released
    fn pending_reads(self, id: String) -> Result<web_sys::AbortSignal, String> {
        self.pending.set(Some(id));
        let controller = web_sys::AbortController::new()
            .map_err(|_| "Cannot start reading the world. Try again.")?;
        let signal = controller.signal();
        self.reader.set_value(Some(controller));
        Ok(signal)
    }

    fn discard_pending(self) {
        self.epoch.update(|n| *n += 1);
        if let Some(reader) = self.reader.try_update_value(Option::take).flatten() {
            reader.abort();
        }
        self.pending.update(|slot| {
            if let Some(id) = slot.take() {
                release(id);
            }
        });
    }

    fn cancel_import(self) {
        self.discard_pending();
        let previous = self.prior_error.get_untracked();
        if previous.is_none() {
            focus::after_layout(self.opener.try_update_value(Option::take).flatten());
        }
        self.dialog.set(previous.map(Import::Error));
        self.prior_error.set(None);
    }

    fn close(self) {
        self.discard_pending();
        self.opener.set_value(None);
        self.prior_error.set(None);
        self.dialog.set(None);
        self.job.update(|slot| {
            if let Some(id) = slot.take() {
                release(id);
            }
        });
    }

    fn home(self) {
        self.close();
        self.page.set(Page::Library);
    }

    fn open(self, event: leptos::ev::MouseEvent) {
        self.discard_pending();
        if let Some(Import::Error(reason)) = self.dialog.get_untracked() {
            self.prior_error.set(Some(reason));
        } else {
            self.opener.set_value(focus::button(&event));
        }
        let epoch = self.epoch.get_untracked();
        self.progress.set(0);
        self.dialog.set(Some(Import::Opening));
        spawn_local(async move {
            if let Err(message) = self.poll(epoch).await
                && self.epoch.get_untracked() == epoch
            {
                self.discard_pending();
                self.prior_error.set(None);
                self.dialog.set(Some(Import::Error(message)));
            }
        });
    }

    fn activate(self, world: World) {
        self.adopt(Page::Map(world))
    }

    fn adopt(self, page: Page) {
        let Some(id) = self.pending.try_update(Option::take).flatten() else {
            return;
        };
        self.close();
        self.job.set(Some(id));
        self.page.set(page);
    }

    async fn keep_alive(self) {
        while !self.job.is_disposed() {
            TimeoutFuture::new(300_000).await;
            if let Some(id) = self.job.try_get_untracked().flatten() {
                let _ = Request::get(&format!("/api/worlds/{id}")).send().await;
            }
        }
    }

    async fn poll(self, epoch: u32) -> Result<(), String> {
        let id = send(Request::post("/api/worlds"))
            .await?
            .text()
            .await
            .map_err(|_| "Missing import handle")?;
        if self.epoch.get_untracked() != epoch {
            release(id);
            return Ok(());
        }
        let signal = self.pending_reads(id.clone())?;
        loop {
            let request = Request::get(&format!("/api/worlds/{id}")).abort_signal(Some(&signal));
            let status = read_json::<Opening>(request).await?;
            if self.epoch.get_untracked() != epoch {
                return Ok(());
            }
            match status {
                Opening::Picking => {}
                Opening::Indexing(n) => self.progress.set(n),
                Opening::Cancelled => {
                    self.cancel_import();
                    return Ok(());
                }
                Opening::Failed(reason) => return Err(reason),
                Opening::Worlds(mut worlds, warnings) => {
                    self.progress.set(100);
                    if worlds.len() == 1 && warnings.is_empty() {
                        self.activate(World {
                            info: worlds.remove(0),
                            index: 0,
                            draft: None,
                        });
                    } else {
                        self.dialog.set(Some(Import::Choose(worlds, warnings)));
                    }
                    return Ok(());
                }
            }
            TimeoutFuture::new(80).await;
            if self.epoch.get_untracked() != epoch {
                return Ok(());
            }
        }
    }
}

// keep the words separated in copied text and accessible names as well as on screen
fn details(parts: impl IntoIterator<Item = impl Into<String>>) -> impl IntoView {
    parts
        .into_iter()
        .map(Into::into)
        .filter(|text: &String| !text.is_empty())
        .enumerate()
        .map(|(i, text)| view! { {if i == 0 {""} else {" "}}<span class="detail">{text}</span> })
        .collect_view()
}

#[component]
fn Icon(name: &'static str) -> impl IntoView {
    view! {<span class="icon" aria-hidden="true" style:mask-image=format!("url(/icons/{name}.svg)")/>}
}

#[component]
fn OpenWorld(ui: Ui, #[prop(optional)] focus: bool) -> impl IntoView {
    let open = NodeRef::<html::Button>::new();
    if focus {
        open.on_load(|el| {
            let _ = el.focus();
        });
    }
    view! {<button node_ref=open class="primary" on:click=move |e|ui.open(e)>
        <Icon name="folder"/>"Open a world"
    </button>}
}

#[component]
fn App() -> impl IntoView {
    let ui = Ui {
        pictures: scene::ItemPictures::new(),
        page: RwSignal::new(Page::Library),
        job: RwSignal::new(None),
        pending: RwSignal::new(None),
        reader: StoredValue::new_local(None),
        opener: StoredValue::new_local(None),
        dialog: RwSignal::new(None),
        prior_error: RwSignal::new(None),
        epoch: RwSignal::new(0),
        crop_id: RwSignal::new(0),
        progress: RwSignal::new(0),
    };
    spawn_local(ui.keep_alive());
    view! {
        <style>{include_str!("app.css")}</style>
        <main data-world=move ||ui.job.get() data-pending=move ||ui.pending.get() on:keydown=focus::trap_tab>
        <div class="workspace" inert=move ||ui.dialog.with(Option::is_some)>{move ||match ui.page.get() {
            Page::Library => view!{<library::Library ui/>}.into_any(),
            Page::Map(world) => view!{<map::MapScreen ui world/>}.into_any(),
            Page::Editor(project) => view!{<game::GameGate ui project/>}.into_any(),
            Page::NoGpu(reason) => view!{
                <section class="center" role="alert">
                    <h1>{if desktop() {"Bluecrafting cannot show 3D"} else {"This browser cannot show 3D"}}</h1>
                    <p>{if desktop() {
                        "WebGPU is unavailable. Close other apps that use the GPU and reopen Bluecrafting. You can still manage saved builds.".into()
                    } else {reason}}</p>
                    <button node_ref=focus::initial_button() class="primary" on:click=move |_|ui.home()>"Back to library"</button>
                </section>
            }.into_any(),
        }}</div>
        {move ||ui.dialog.get().map(|dialog| {
            let overlay = NodeRef::<html::Div>::new();
            overlay.on_load(|el| {
                use wasm_bindgen::JsCast;
                if let Ok(Some(button)) = el.query_selector("button")
                    && let Some(control) = button.dyn_ref::<web_sys::HtmlElement>()
                {
                    let _ = control.focus();
                }
            });
            let reload = match &dialog {
                Import::Unavailable(_, reload) | Import::Copied(Ok(_),reload) => Some(*reload),
                _ => None,
            };
            let copying=if let Import::Copying(id)=&dialog {Some(*id)} else {None};
            let cancelling=RwSignal::new(false);
            let failure=RwSignal::new(None::<String>);
            let dismiss = move || {
                if let Some(id)=copying {
                    if cancelling.get_untracked(){return;}
                    cancelling.set(true);
                    spawn_local(async move{
                        if let Err(message)=send(Request::delete(&format!("/api/library/import/{id}"))).await{
                            failure.try_set(Some(message));
                            cancelling.try_set(false);
                        }
                    });
                } else if let Some(reload) = reload {
                    ui.close();
                    reload.run(());
                } else {
                    ui.cancel_import();
                }
            };
            view! {
            <div node_ref=overlay class="overlay" role="dialog" aria-modal="true" aria-labelledby="import-title"
                on:keydown=move |e|if e.key()=="Escape" && !e.is_composing(){
                    dismiss()
                }>{match dialog {
            Import::Copying(_) => view!{
                <section class="center">
                    <h1 id="import-title">"Importing library"</h1>
                    <p role="status">"Copying only new builds and game files."</p>
                    {move||failure.get().map(|message|view!{<p role="alert">{message}</p>})}
                    <button disabled=move||cancelling.get() on:click=move |_|dismiss()>
                        {move||if cancelling.get(){"Cancelling…"}else{"Cancel"}}
                    </button>
                </section>
            }.into_any(),
            Import::Copied(report,_) => {
                let (role,title,message)=match report{
                    Ok(report)=>("status","Library imported",report),
                    Err(message)=>("alert","Cannot import this library",message),
                };
                view!{
                    <section class="center" role=role>
                        <h1 id="import-title">{title}</h1>
                        <p>{message}</p>
                        <button class="primary" on:click=move |_|dismiss()>"Back to library"</button>
                    </section>
                }.into_any()
            },
            Import::Opening => view!{
                <section class="center">
                    <h1 id="import-title">"Opening world"</h1>
                    <progress max="100" value=move ||ui.progress.get().max(2) aria-label="Opening world"></progress>
                    <button on:click=move |_|ui.cancel_import()>"Cancel"</button>
                </section>
            }.into_any(),
            Import::Restoring => view!{
                <section class="center">
                    <h1 id="import-title">"Opening build"</h1>
                    <button on:click=move |_|ui.cancel_import()>"Cancel"</button>
                </section>
            }.into_any(),
            Import::Unavailable(reason, _) => view!{
                <section class="center" role="alert">
                    <h1 id="import-title">"Cannot open this build"</h1>
                    <p>{reason}</p>
                    <button on:click=move |_|dismiss()>"Back to library"</button>
                </section>
            }.into_any(),
            Import::Choose(worlds,warnings) => view!{
                <section class="center">
                    <h1 id="import-title">"Choose a world"</h1>
                    <div class="choices">{worlds.into_iter().enumerate().map(|(index,info)|{
                        let version = info.version;
                        let source = details([format!("Java {version}"), info.root.clone()]);
                        let name=info.name.clone();
                        view!{<button on:click=move |_| ui.activate(World{index,info:info.clone(),draft:None})>{name}<small>{source}</small></button>}
                    }).collect_view()}</div>
                    {warnings.into_iter().map(|w|view!{<p role="alert">{w}</p>}).collect_view()}
                    <button on:click=move |_|ui.cancel_import()>"Cancel"</button>
                </section>
            }.into_any(),
            Import::Error(reason) => view!{
                <section class="center" role="alert">
                    <h1 id="import-title">"Cannot open this world"</h1>
                    <p>{reason}</p>
                    <div class="row">
                        <button on:click=move |_|ui.cancel_import()>{move ||if ui.job.get().is_some() {"Back to map"}else{"Back to library"}}</button>
                        <button class="primary" on:click=move |e|ui.open(e)>"Choose another"</button>
                    </div>
                </section>
            }.into_any(),
            }}</div>
        }})}</main>
    }
}
