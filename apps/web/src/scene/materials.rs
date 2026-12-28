mod notices;
use notices::Notices;

use std::{collections::BTreeMap, sync::Arc};

use blueprint::{MaterialRequest, Materials, Models};
use gloo_net::http::Request;
use leptos::{html, prelude::*, task::spawn_local};

use super::Scene;
use crate::{check_response, images};

struct Picture {
    url: String,
    dark: bool,
}

// item pictures are independent of the chosen volume and camera
#[derive(Clone, Copy)]
pub(crate) struct ItemPictures {
    session: StoredValue<Option<String>>,
    images: RwSignal<BTreeMap<String, Picture>>,
}

impl ItemPictures {
    pub(crate) fn new() -> Self {
        Self {
            session: StoredValue::new(None),
            images: RwSignal::new(BTreeMap::new()),
        }
    }

    pub(super) fn select(self, session: Option<String>) {
        // keep a large collection available for its active guide only
        let oversized = self
            .images
            .with_untracked(|icons| icons.values().map(|p| p.url.len()).sum::<usize>() > 8 << 20);
        if oversized || session.is_none() || session != self.session.get_value() {
            self.images.set(BTreeMap::new());
            self.session.set_value(session);
        }
    }
}

impl Picture {
    fn new(rgba: &[u8]) -> Result<Self, String> {
        // keep near-black items legible on the dark panel without recoloring their textures
        let mut visible = 0;
        let mut dim = 0;
        let mut peak = 0;
        for &[r, g, b, a] in rgba.as_chunks::<4>().0 {
            if a > 28 {
                visible += 1;
                peak = peak.max(r.max(g).max(b));
                if r.max(g).max(b) < 58 {
                    dim += 1;
                }
            }
        }
        Ok(Self {
            url: images::data_url(&images::png(64, 64, rgba)?),
            dark: dim * 10 > visible * 9 || (visible < 700 && peak < 100),
        })
    }
}

#[derive(Clone, Copy)]
struct List {
    scene: Scene,
    layer_only: RwSignal<Option<bool>>,
    raw: RwSignal<bool>,
    epoch: StoredValue<u32>,
    picture_epoch: StoredValue<u32>,
    result: RwSignal<Option<Result<Arc<Materials>, String>>>,
    icons: RwSignal<BTreeMap<String, Picture>>,
    picture_error: RwSignal<Option<String>>,
    retry: RwSignal<u32>,
    busy: RwSignal<bool>,
    slow: RwSignal<bool>,
    expanded: StoredValue<[bool; 2]>,
    cursor: RwSignal<Option<blueprint::Notice>>,
    locating: RwSignal<bool>,
    location_error: RwSignal<Option<(bool, String)>>,
}

impl List {
    fn picture<T>(self, id: &str, read: impl FnOnce(&Picture) -> T) -> Option<T> {
        // subscribe only while waiting for the first image, which is immutable for this guide
        let value = self.icons.with_untracked(|icons| icons.get(id).map(read));
        if value.is_none() {
            self.icons.track();
        }
        value
    }

    fn visible(self) -> bool {
        self.scene.viewer.get()
            && self.scene.ready.get()
            && self.scene.failure.with(Option::is_none)
    }

    fn toggle(self) {
        if self.layer_only.get_untracked().is_none() {
            self.layer_only.set(Some(self.scene.layers.get_untracked()));
        }
        self.scene.materials.update(|open| *open = !*open);
    }

    fn active(self, id: u32) -> bool {
        self.epoch.try_get_value() == Some(id)
    }

    async fn request(self, request: MaterialRequest) -> Result<Arc<Materials>, String> {
        let url = self
            .scene
            .project
            .with_value(|p| format!("{}/materials", p.path));
        let query = Request::post(&url)
            .json(&request)
            .map_err(|_| "Cannot request this list.")?;
        check_response(query.send().await)
            .await?
            .json()
            .await
            .map(Arc::new)
            .map_err(|_| "The materials list is unreadable. Try again.".into())
    }

    fn load_pictures(self) {
        let Some(id) = self.picture_epoch.try_update_value(|n| {
            *n += 1;
            *n
        }) else {
            return;
        };
        self.picture_error.set(None);
        let Some(Ok(report)) = self.result.get() else {
            return;
        };
        if self.busy.get() {
            return;
        }
        let raw = self.raw.get();
        spawn_local(async move {
            if let Err(why) = self.pictures(id, &report, raw).await
                && self.picture_epoch.try_get_value() == Some(id)
            {
                self.picture_error.set(Some(why));
            }
        });
    }

    async fn pictures(self, id: u32, report: &Materials, raw: bool) -> Result<(), String> {
        let active = || self.picture_epoch.try_get_value() == Some(id);
        if !active() {
            return Ok(());
        }
        let missing: Vec<_> = self.icons.with_untracked(|icons| {
            let ids: Vec<_> = if raw {
                report.resources.iter().map(|r| r.id.as_str()).collect()
            } else {
                report.items.iter().map(|r| r.id.as_str()).collect()
            };
            ids.into_iter()
                .filter(|&key| !icons.contains_key(key))
                .collect()
        });
        let url = self
            .scene
            .project
            .with_value(|p| format!("{}/icons", crate::game::path(p.version)));
        for group in missing.chunks(32) {
            if !active() {
                return Ok(());
            }
            let query = Request::post(&url)
                .json(group)
                .map_err(|_| "Cannot request these pictures.")?;
            let bytes = check_response(query.send().await)
                .await?
                .binary()
                .await
                .map_err(|_| "Cannot read the item pictures.")?;
            if !active() {
                return Ok(());
            }
            let models = Models::icons(&bytes, group.len())?;
            let draw = self
                .scene
                .gpu
                .with_value(|gpu| gpu.as_ref().map(|g| g.icons(&models)))
                .ok_or("The preview has closed.")?;
            let pixels = draw.await?;
            if !active() {
                return Ok(());
            }
            let mut images = Vec::new();
            for (name, rgba) in group.iter().zip(pixels.as_chunks::<{ 64 * 64 * 4 }>().0) {
                images.push((name.to_string(), Picture::new(rgba)?));
            }
            self.icons.update(|icons| icons.extend(images));
        }
        Ok(())
    }

    fn refresh(self) {
        let Some(id) = self.epoch.try_update_value(|n| {
            *n += 1;
            *n
        }) else {
            return;
        };
        if !self.visible() || !self.scene.materials.get() {
            self.result.set(None);
            self.expanded.set_value([false; 2]);
            self.busy.set(false);
            return;
        }
        self.retry.track();
        let layer = self
            .layer_only
            .get()
            .unwrap_or(false)
            .then(|| self.scene.layer.get());
        self.busy.set(true);
        self.slow.set(false);
        if self.result.with_untracked(|r| matches!(r, Some(Ok(_)))) {
            // keep short requests from replacing the rows for one frame
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(150).await;
                if self.active(id) && self.busy.get_untracked() {
                    self.slow.set(true);
                }
            });
        } else {
            self.result.set(None);
        }
        self.cursor.set(None);
        self.locating.set(false);
        self.location_error.set(None);
        self.picture_error.set(None);
        spawn_local(async move {
            if !self.active(id) {
                return;
            }
            let result = self.request(MaterialRequest { layer, after: None }).await;
            if !self.active(id) {
                return;
            }
            self.busy.set(false);
            self.slow.set(false);
            self.result.set(Some(result));
        });
    }

    fn retry(self) {
        self.retry.update(|n| *n += 1);
    }
}

#[component]
pub(super) fn Panel(scene: Scene) -> impl IntoView {
    let list = List {
        scene,
        layer_only: RwSignal::new(None),
        raw: RwSignal::new(false),
        epoch: StoredValue::new(0),
        picture_epoch: StoredValue::new(0),
        result: RwSignal::new(None),
        icons: scene.pictures.images,
        picture_error: RwSignal::new(None),
        retry: RwSignal::new(0),
        busy: RwSignal::new(false),
        slow: RwSignal::new(false),
        expanded: StoredValue::new([false; 2]),
        cursor: RwSignal::new(None),
        locating: RwSignal::new(false),
        location_error: RwSignal::new(None),
    };
    Effect::new(move |_| list.refresh());
    Effect::new(move |_| list.load_pictures());
    let layer = move || list.layer_only.get().unwrap_or(false);
    let launcher = NodeRef::<html::Button>::new();
    let blocks = NodeRef::<html::Button>::new();
    let resources = NodeRef::<html::Button>::new();
    let panel = NodeRef::<html::Div>::new();
    let start = move || {
        if let Some(el) = panel.get_untracked() {
            el.set_scroll_top(0);
        }
    };
    let scope = move |current: bool| {
        if list.layer_only.get_untracked() != Some(current) {
            start();
            list.layer_only.set(Some(current));
        }
    };
    let select = move |raw: bool| {
        if raw != list.raw.get_untracked() {
            if list.busy.get_untracked() {
                list.result.set(None);
            }
            list.raw.set(raw);
            start();
        }
    };
    let keys = move |e: web_sys::KeyboardEvent| {
        let raw = match e.key().as_str() {
            "ArrowLeft" | "ArrowRight" => !list.raw.get_untracked(),
            "Home" => false,
            "End" => true,
            _ => return,
        };
        e.prevent_default();
        select(raw);
        if let Some(el) = (if raw { resources } else { blocks }).get_untracked() {
            let _ = el.focus();
        }
    };
    let error = move |message: String| {
        view! {
            <div role="alert" class="materials-error">
                <p>{message}</p>
                <button on:click=move |_|list.retry()>"Retry"</button>
            </div>
        }
    };
    view! {
        <button node_ref=launcher class="materials-launch" hidden=move ||!list.visible()
            aria-expanded=move ||scene.materials.get().to_string() aria-controls="materials"
            on:click=move |_|list.toggle()>"Materials"</button>
        <aside id="materials" aria-label="Materials" class="materials panel" hidden=move ||!list.visible()||!scene.materials.get()
                on:keydown=move |e|if e.key()=="Escape" && let Some(el)=launcher.get_untracked(){let _=el.focus();}>
            <div class="row">
                <button aria-pressed=move ||layer().to_string() on:click=move |_|scope(true)>"This layer"</button>
                <button aria-pressed=move ||(!layer()).to_string() on:click=move |_|scope(false)>"Whole build"</button>
            </div>
            <div role="tablist" aria-label="Material lists" class="row" on:keydown=keys>
                <button node_ref=blocks id="blocks-tab" role="tab" aria-controls="material-items"
                    aria-selected=move ||(!list.raw.get()).to_string() tabindex=move ||if list.raw.get(){-1}else{0}
                    on:click=move |_|select(false)>"Blocks"</button>
                <button node_ref=resources id="raw-tab" role="tab" aria-controls="material-items"
                    aria-selected=move ||list.raw.get().to_string() tabindex=move ||if list.raw.get(){0}else{-1}
                    on:click=move |_|select(true)>"Raw resources"</button>
            </div>
            <small role="status" hidden=move ||!list.slow.get()||list.result.with(Option::is_none)>"Updating…"</small>
            <div node_ref=panel id="material-items" role="tabpanel" class="materials-list" tabindex="0"
                aria-labelledby=move ||if list.raw.get(){"raw-tab"}else{"blocks-tab"} aria-busy=move ||list.busy.get().to_string()>
                {move ||list.picture_error.get().map(error)}
                {move || match list.result.get() {
                    None=>view!{<span role="status">"Counting…"</span>}.into_any(),
                    Some(Err(message))=>error(message).into_any(),
                    Some(Ok(report))=>view!{<Rows list report raw=list.raw.get()/>}.into_any()
                }}
            </div>
        </aside>
    }
}

fn row(list: List, id: &str, name: &str, total: Option<u64>) -> impl IntoView + use<> {
    let id = id.to_string();
    let key = id.clone();
    let dark = move || list.picture(&key, |p| p.dark).unwrap_or_default();
    let src = move || list.picture(&id, |p| p.url.clone());
    view! {
        <li>
            <img alt="" width="30" height="30" src=src class:dark=dark/>
            <span>{name.to_string()}</span>
            {match total{
                Some(n)=>view!{<span>{super::quantity(n)}</span>}.into_any(),
                None=>view!{<span role="img" aria-label="No known recipe" title="No known recipe">"?"</span>}.into_any(),
            }}
        </li>
    }
}

#[component]
fn Rows(list: List, report: Arc<Materials>, raw: bool) -> impl IntoView {
    let (warnings, tips): (Vec<_>, Vec<_>) = report
        .notices
        .iter()
        .cloned()
        .partition(|n| n.kind.incomplete());
    let empty = if raw {
        report.resources.is_empty() && warnings.is_empty()
    } else {
        report.items.is_empty() && report.notices.is_empty()
    };
    let rows = if raw {
        report
            .resources
            .iter()
            .map(|r| row(list, &r.id, &r.name, r.total))
            .collect_view()
    } else {
        report
            .items
            .iter()
            .map(|r| row(list, &r.id, &r.name, Some(r.total)))
            .collect_view()
    };
    view! {
        {(!warnings.is_empty()).then(||view!{<Notices list notices=warnings/>})}
        {empty.then(||view!{<p>"No items in this scope."</p>})}
        <ul class="item-rows" aria-label=if raw {"Raw resources"} else {"Blocks"}>{rows}</ul>
        {(!raw && !tips.is_empty()).then(||view!{<Notices list notices=tips/>})}
    }
}
