use blueprint::{BOTTOM, Bounds, TOP, WORLD_LIMIT};
use leptos::{ev, prelude::*};
use renderer::{MapView, Tile};

#[derive(Clone, Copy)]
pub struct Footprint {
    pub corners: RwSignal<Option<[Tile; 2]>>,
    pub bottom: RwSignal<String>,
    pub top: RwSignal<String>,
    pub detect: RwSignal<bool>,
}

impl Footprint {
    pub fn new() -> Self {
        Self {
            corners: RwSignal::new(None),
            bottom: RwSignal::new(BOTTOM.to_string()),
            top: RwSignal::new(TOP.to_string()),
            detect: RwSignal::new(true),
        }
    }

    pub fn point(view: MapView, pixel: [f64; 2]) -> Tile {
        view.world(pixel)
            .map(|p| (p.floor() as i32).clamp(-WORLD_LIMIT, WORLD_LIMIT))
    }

    fn bounds(self) -> Result<Bounds, &'static str> {
        let [a, b] = self.corners.get().ok_or("Drag to select a footprint.")?;
        let parse = |s: String| {
            s.trim()
                .replace('−', "-")
                .parse::<i32>()
                .map_err(|_| "Enter whole numbers for Bottom and Top.")
        };
        Ok(Bounds::from_corners(
            a,
            b,
            parse(self.bottom.get())?,
            parse(self.top.get())?,
        ))
    }

    pub fn valid(self) -> Result<Bounds, &'static str> {
        self.bounds()?.validate()
    }

    fn style(self, view: MapView) -> String {
        let Some([a, b]) = self.corners.get() else {
            return "display:none".into();
        };
        let bounds = Bounds::from_corners(a, b, 0, 0);
        let edge = |p: [i32; 3], delta: f64| {
            let pixel = view.pixel([f64::from(p[0]) + delta, f64::from(p[2]) + delta]);
            std::array::from_fn::<_, 2, _>(|i| pixel[i].clamp(-8., view.size[i] + 8.))
        };
        let [x, y] = edge(bounds.min, 0.);
        let [right, bottom] = edge(bounds.max, 1.);
        format!(
            "left:{x}px;top:{y}px;width:{}px;height:{}px",
            right - x,
            bottom - y
        )
    }

    fn summary(self) -> String {
        let Some([a, b]) = self.corners.get() else {
            return String::new();
        };
        let Bounds {
            min: [x, _, z],
            max: [u, _, v],
        } = Bounds::from_corners(a, b, 0, 0);
        let mut label = format!("X {x} to {u} · Z {z} to {v}");
        if let Ok(bounds) = self.bounds()
            && bounds.max[1] >= bounds.min[1]
        {
            let [w, h, d] = bounds.size();
            label.push_str(&format!(" · {w} × {d} × {h}"));
        }
        label
    }
}

#[component]
pub fn CropTools(
    footprint: Footprint,
    view: RwSignal<MapView>,
    proceed: Callback<Bounds>,
) -> impl IntoView {
    let Footprint {
        corners,
        bottom,
        top,
        detect,
    } = footprint;
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if let Ok(bounds) = footprint.valid() {
            proceed.run(bounds);
        }
    };
    view! {
        <div class="footprint" aria-hidden="true" style=move ||footprint.style(view.get())>
            <i/><i/><i/><i/>
        </div>
        <small class="map-hint" hidden=move ||corners.get().is_some()>
            "Drag to select · Shift-drag to pan · Scroll to zoom"
        </small>
        <form class="crop-tools" hidden=move ||corners.get().is_none() on:submit=submit>
            <output class="crop-summary" title="Width × depth × height in blocks">{move ||footprint.summary()}</output>
            <div class="row">
                <label>"Bottom"<input aria-label="Bottom" autocomplete="off" inputmode="numeric" prop:value=move ||bottom.get()
                    on:input=move |e|bottom.set(event_target_value(&e))/></label>
                <label>"Top"<input aria-label="Top" autocomplete="off" inputmode="numeric" prop:value=move ||top.get()
                    on:input=move |e|top.set(event_target_value(&e))/></label>
                <label><input type="checkbox" prop:checked=move ||detect.get()
                    on:change=move |e|detect.set(event_target_checked(&e))/>"Detect terrain"</label>
                <button class="primary" type="submit" disabled=move ||footprint.valid().is_err()>"Continue"</button>
                <button type="button" class="dismiss" aria-label="Clear footprint" title="Clear footprint" on:click=move |_|corners.set(None)>"×"</button>
            </div>
            <p class="crop-error" role="alert" hidden=move ||footprint.valid().is_ok()>{move ||footprint.valid().err()}</p>
        </form>
    }
}
