mod notices;
use notices::Notices;

use std::{collections::BTreeMap, sync::Arc};

use blueprint::{MaterialRequest, Materials, Models};
use gloo_net::http::Request;
use leptos::{prelude::*, task::spawn_local};

use super::Scene;
use crate::{check_response, images};

struct Picture {
    url: String,
    dark: bool,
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
    epoch: StoredValue<u32>,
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

    async fn pictures(self, id: u32, report: &Materials) -> Result<(), String> {
        let missing: Vec<_> = self.icons.with_untracked(|icons| {
            report
                .items
                .iter()
                .filter(|item| !icons.contains_key(&item.id))
                .map(|item| item.id.as_str())
                .collect()
        });
        for group in missing.chunks(32) {
            if !self.active(id) {
                return Ok(());
            }
            let query = Request::post("/api/game/icons")
                .json(group)
                .map_err(|_| "Cannot request these pictures.")?;
            let bytes = check_response(query.send().await)
                .await?
                .binary()
                .await
                .map_err(|_| "Cannot read the item pictures.")?;
            if !self.active(id) {
                return Ok(());
            }
            let models = Models::icons(&bytes, group.len())?;
            let draw = self
                .scene
                .gpu
                .with_value(|gpu| gpu.as_ref().map(|g| g.icons(&models)))
                .ok_or("The preview has closed.")?;
            let pixels = draw.await?;
            if !self.active(id) {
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
            self.result.set(Some(result.clone()));
            if let Ok(report) = result
                && let Err(why) = self.pictures(id, &report).await
                && self.active(id)
            {
                self.picture_error.set(Some(why));
            }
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
        epoch: StoredValue::new(0),
        result: RwSignal::new(None),
        icons: RwSignal::new(BTreeMap::new()),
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
    let layer = move || list.layer_only.get().unwrap_or(false);
    let error = move |message: String| {
        view! {
            <div role="alert" class="materials-error">
                <p>{message}</p>
                <button on:click=move |_|list.retry()>"Retry"</button>
            </div>
        }
    };
    view! {
        <button class="materials-launch" hidden=move ||!list.visible()
            aria-expanded=move ||scene.materials.get().to_string() aria-controls="materials"
            on:click=move |_|list.toggle()>"Materials"</button>
        <aside id="materials" aria-label="Materials" class="materials panel" hidden=move ||!list.visible()||!scene.materials.get()>
            <div class="row">
                <button aria-pressed=move ||layer().to_string() on:click=move |_|list.layer_only.set(Some(true))>"This layer"</button>
                <button aria-pressed=move ||(!layer()).to_string() on:click=move |_|list.layer_only.set(Some(false))>"Whole build"</button>
            </div>
            <div class="row"><h3>"Blocks"</h3>
                <small role="status" hidden=move ||!list.slow.get()>"Updating…"</small>
            </div>
            <div class="materials-list" aria-busy=move ||list.busy.get().to_string()>
                {move ||list.picture_error.get().map(error)}
                {move || match list.result.get() {
                    None=>view!{<span role="status">"Counting…"</span>}.into_any(),
                    Some(Err(message))=>error(message).into_any(),
                    Some(Ok(report))=>view!{<Rows list report/>}.into_any()
                }}
            </div>
        </aside>
    }
}

fn quantity(total: u64) -> String {
    let mut digits = total.to_string();
    let mut i = digits.len();
    while i > 3 {
        i -= 3;
        digits.insert(i, ',');
    }
    digits
}

#[component]
fn Rows(list: List, report: Arc<Materials>) -> impl IntoView {
    let empty = report.items.is_empty() && report.notices.is_empty();
    let (warnings, tips): (Vec<_>, Vec<_>) = report
        .notices
        .iter()
        .cloned()
        .partition(|n| n.kind.incomplete());
    let rows = report
        .items
        .iter()
        .map(|item| {
            let id = item.id.clone();
            let key = id.clone();
            let dark = move || {
                list.icons
                    .with(|icons| icons.get(&key).is_some_and(|p| p.dark))
            };
            let src = move || {
                list.icons
                    .with(|icons| icons.get(&id).map(|p| p.url.clone()))
            };
            view! {
                <li>
                    <img alt="" width="30" height="30" src=src class:dark=dark/>
                    <span>{item.name.clone()}</span>
                    <span>{quantity(item.total)}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        {(!warnings.is_empty()).then(||view!{<Notices list notices=warnings/>})}
        {empty.then(||view!{<p>"No items in this scope."</p>})}
        <ul class="item-rows" aria-label="Blocks">{rows}</ul>
        {(!tips.is_empty()).then(||view!{<Notices list notices=tips/>})}
    }
}
