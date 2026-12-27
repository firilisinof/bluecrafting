#![cfg(target_arch = "wasm32")]

mod map;

use blueprint::{Opening, WorldInfo};
use gloo_net::http::{Request, RequestBuilder, Response};
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(start)]
pub fn start() {
    leptos::mount::mount_to_body(App);
}

async fn send(request: RequestBuilder) -> Result<Response, String> {
    let response = request
        .send()
        .await
        .map_err(|_| "Local server unreachable. Restart the app and try again.")?;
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
    send(Request::get(url))
        .await?
        .json()
        .await
        .map_err(|_| "The local server returned an unreadable response. Reload the page.".into())
}

#[derive(Clone)]
struct World {
    index: usize,
    info: WorldInfo,
}

#[derive(Clone)]
enum Page {
    Library,
    Opening,
    Choose(Vec<WorldInfo>, Vec<String>),
    Map(World),
    Error(String),
    NoGpu(String),
}

#[derive(Clone, Copy)]
struct Ui {
    page: RwSignal<Page>,
    job: RwSignal<Option<String>>,
    epoch: RwSignal<u32>,
    progress: RwSignal<u8>,
}

fn release(id: String) {
    spawn_local(async move {
        let _ = Request::delete(&format!("/api/worlds/{id}")).send().await;
    });
}

impl Ui {
    fn close(self) {
        self.epoch.update(|n| *n += 1);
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

    fn fail(self, reason: String) {
        self.close();
        self.page.set(Page::Error(reason));
    }

    fn open(self) {
        self.close();
        let epoch = self.epoch.get_untracked();
        self.progress.set(0);
        self.page.set(Page::Opening);
        spawn_local(async move {
            if let Err(message) = self.poll(epoch).await
                && self.epoch.get_untracked() == epoch
            {
                self.fail(message);
            }
        });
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
        self.job.set(Some(id.clone()));
        loop {
            let status = get::<Opening>(&format!("/api/worlds/{id}")).await?;
            if self.epoch.get_untracked() != epoch {
                return Ok(());
            }
            match status {
                Opening::Picking => {}
                Opening::Indexing(n) => self.progress.set(n),
                Opening::Cancelled => {
                    self.home();
                    return Ok(());
                }
                Opening::Failed(reason) => return Err(reason),
                Opening::Worlds(mut worlds, warnings) => {
                    self.progress.set(100);
                    let url = format!("/api/worlds/{id}");
                    spawn_local(async move {
                        loop {
                            TimeoutFuture::new(300_000).await;
                            if self.epoch.try_get_untracked() != Some(epoch) {
                                break;
                            }
                            let _ = Request::get(&url).send().await;
                        }
                    });
                    if worlds.len() == 1 && warnings.is_empty() {
                        self.page.set(Page::Map(World {
                            info: worlds.remove(0),
                            index: 0,
                        }));
                    } else {
                        self.page.set(Page::Choose(worlds, warnings));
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

#[component]
fn OpenWorld(ui: Ui) -> impl IntoView {
    view! {<button class="primary" on:click=move |_|ui.open()>
        <span class="icon"><img src="/icons/folder.svg" alt=""/></span>"Open a world"
    </button>}
}

#[component]
fn App() -> impl IntoView {
    let ui = Ui {
        page: RwSignal::new(Page::Library),
        job: RwSignal::new(None),
        epoch: RwSignal::new(0),
        progress: RwSignal::new(0),
    };
    view! {
        <style>{include_str!("app.css")}</style>
        <main data-world=move ||ui.job.get()>{move ||match ui.page.get() {
            Page::Library => view!{<section class="center"><OpenWorld ui/></section>}.into_any(),
            Page::Opening => view!{
                <section class="center">
                    <h1>"Opening world"</h1>
                    <progress max="100" value=move ||ui.progress.get().max(2) aria-label="Opening world"></progress>
                    <button on:click=move |_|ui.home()>"Cancel"</button>
                </section>
            }.into_any(),
            Page::Choose(worlds,warnings) => view!{
                <section class="center">
                    <h1>"Choose a world"</h1>
                    <div class="choices">{worlds.into_iter().enumerate().map(|(index,info)|{
                        let detail=format!("{} · Java 1.21 · Spawn {}, {}",info.root,info.spawn[0],info.spawn[2]);
                        let name=info.name.clone();
                        view!{<button on:click=move |_| ui.page.set(Page::Map(World{index,info:info.clone()}))>{name}<small>{detail}</small></button>}
                    }).collect_view()}</div>
                    {warnings.into_iter().map(|w|view!{<p>{w}</p>}).collect_view()}
                    <button on:click=move |_|ui.home()>"Cancel"</button>
                </section>
            }.into_any(),
            Page::Map(world) => view!{<map::MapScreen ui world/>}.into_any(),
            Page::NoGpu(reason) => view!{
                <section class="center" role="alert">
                    <h1>"This browser cannot show 3D"</h1><p>{reason}</p>
                    <button class="primary" on:click=move |_|ui.home()>"Back to library"</button>
                </section>
            }.into_any(),
            Page::Error(reason) => view!{
                <section class="center" role="alert">
                    <h1>"Cannot open this world"</h1>
                    <p>{reason}</p>
                    <div class="row">
                        <button on:click=move |_|ui.home()>"Back to library"</button>
                        <button class="primary" on:click=move |_|ui.open()>"Choose another"</button>
                    </div>
                </section>
            }.into_any(),
        }}</main>
    }
}
