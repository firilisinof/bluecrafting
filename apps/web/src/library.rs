use std::sync::Arc;

use blueprint::{Card, OpenBuild, Volume};
use gloo_net::http::Request;
use leptos::{prelude::*, task::spawn_local};

use crate::{Import, OpenWorld, Page, Project, Source, Ui, get, release, send};

impl Ui {
    fn resume(self, id: String, viewer: bool) {
        self.discard_pending();
        let epoch = self.epoch.get_untracked();
        self.dialog.set(Some(Import::Restoring));
        spawn_local(async move {
            if let Err(why) = self.restore(epoch, &id, viewer).await
                && self.epoch.get_untracked() == epoch
            {
                self.discard_pending();
                self.dialog.set(Some(Import::Unavailable(why)))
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
        self.pending.set(Some(opened.job));
        let data = send(Request::get(&format!("{path}/data")))
            .await?
            .binary()
            .await
            .map_err(|_| "Cannot read the saved crop. Try again.")?;
        if self.epoch.get_untracked() == epoch {
            let volume = Arc::new(Volume::decode(&data)?);
            let project = Project {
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

#[component]
pub fn Library(ui: Ui) -> impl IntoView {
    let cards = RwSignal::new(None::<Result<Vec<Card>, String>>);
    let load = move || {
        cards.set(None);
        spawn_local(async move {
            cards.try_set(Some(get("/api/builds").await));
        });
    };
    load();
    view! {
        {move||match cards.get(){
            None=>view!{<section class="center" role="status">"Opening library…"</section>}.into_any(),
            Some(Err(message))=>view!{
                <section class="center" role="alert">
                    <h1>"Cannot load the library"</h1>
                    <p>{message}</p>
                    <div class="row"><button on:click=move |_|load()>"Retry"</button><OpenWorld ui/></div>
                </section>
            }.into_any(),
            Some(Ok(list)) if list.is_empty()=>view!{<section class="center"><OpenWorld ui/></section>}.into_any(),
            Some(Ok(list))=>view!{<Shelves ui list/>}.into_any()
        }}
    }
}

#[component]
fn Shelves(ui: Ui, list: Vec<Card>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let filter = Memo::new(move |_| query.with(|text| text.trim().to_lowercase()));
    let names = list
        .iter()
        .map(|card| card.saved.name.to_lowercase())
        .collect::<Vec<_>>();
    let empty = move || filter.with(|q| !names.iter().any(|name| name.contains(q)));
    view! {
        <header class="topbar">
            <OpenWorld ui/>
            <input type="search" aria-label="Search builds" placeholder="Search builds" autocomplete="off"
                prop:value=move ||query.get()
                on:input=move |e|query.set(event_target_value(&e))/>
        </header>
        <section class="library" aria-label="Saved builds">
            <ul hidden=empty.clone()>
                {list.into_iter().map(|card|view!{<Entry ui card filter/>}).collect_view()}
            </ul>
            <div class="center" hidden=move ||!empty()>
                <p role="status">"No matching builds"</p>
                <button on:click=move |_|query.set(String::new())>"Clear search"</button>
            </div>
        </section>
    }
}

#[component]
fn Entry(ui: Ui, card: Card, filter: Memo<String>) -> impl IntoView {
    let saved = card.saved;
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
    let open = move |_| ui.resume(id.clone(), true);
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
            </div>
        </li>
    }
}
