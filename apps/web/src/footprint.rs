mod heights;

use blueprint::{Bounds, WORLD_LIMIT};
use extraction::polygon;
use heights::Heights;
use leptos::{ev, prelude::*};
use renderer::{MapView, Tile};

pub type Outline = (Bounds, Vec<Tile>);

#[derive(Clone, Copy)]
pub enum Drawing {
    Drag,
    Keyboard { previous: Option<[Tile; 2]> },
}

#[derive(Clone, Copy)]
pub struct Footprint {
    pub polygon: RwSignal<bool>,
    pub points: RwSignal<Vec<Tile>>,
    pub corners: RwSignal<Option<[Tile; 2]>>,
    pub drawing: RwSignal<Option<Drawing>>,
    pub heights: Heights,
    pub detect: RwSignal<bool>,
}

impl Footprint {
    pub fn new() -> Self {
        Self {
            polygon: RwSignal::new(false),
            points: RwSignal::new(Vec::new()),
            corners: RwSignal::new(None),
            drawing: RwSignal::new(None),
            heights: Heights::new(),
            detect: RwSignal::new(true),
        }
    }

    pub fn point(view: MapView, pixel: [f64; 2]) -> Tile {
        view.world(pixel)
            .map(|p| (p.floor() as i32).clamp(-WORLD_LIMIT, WORLD_LIMIT))
    }

    pub fn extend(self, point: Tile) {
        self.corners.update(|v| {
            if let Some(corners) = v {
                corners[1] = point;
            }
        });
    }

    pub fn undo_point(self) {
        self.points.update(|p| {
            p.pop();
        });
    }

    pub fn place(self, p: Tile) {
        self.points.update(|points| {
            if points.len() <= polygon::LIMIT
                && points.last() != Some(&p)
                && !(points.len() >= 3 && points.first() == Some(&p))
            {
                points.push(p)
            }
        });
    }

    fn extent(self) -> Option<[Tile; 2]> {
        if self.polygon.get() {
            self.points.with(|p| polygon::corners(p))
        } else {
            self.corners.get()
        }
    }

    fn has_outline(self) -> bool {
        self.corners.get().is_some() || self.points.with(|points| !points.is_empty())
    }

    fn clear(self) {
        self.heights.manual.set_value([false; 2]);
        if self.polygon.get_untracked() {
            self.points.set(vec![])
        } else {
            self.corners.set(None)
        }
    }

    fn bounds(self) -> Result<Bounds, &'static str> {
        let [a, b] = self.extent().ok_or("Drag to select a footprint.")?;
        let parse = |s: String| {
            s.trim()
                .replace('−', "-")
                .parse::<i32>()
                .map_err(|_| "Enter whole numbers for Bottom and Top.")
        };
        Ok(Bounds::from_corners(
            a,
            b,
            parse(self.heights.value(0))?,
            parse(self.heights.value(1))?,
        ))
    }

    fn shape(self) -> Result<Outline, &'static str> {
        let [a, b] = self.extent().ok_or("Drag to select a footprint.")?;
        let bounds = Bounds::from_corners(a, b, 0, 0).validate()?;
        let points = if self.polygon.get() {
            let points = self.points.get();
            polygon::validate(bounds, &points)?;
            points
        } else {
            vec![]
        };
        Ok((bounds, points))
    }

    pub fn valid(self) -> Result<Outline, &'static str> {
        let (_, points) = self.shape()?;
        if matches!(self.drawing.get(), Some(Drawing::Keyboard { .. })) {
            return Err("Enter to finish");
        }
        if self.heights.pending.get() {
            return Err("Finding heights…");
        }
        Ok((self.bounds()?.validate()?, points))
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

    fn summary(self) -> Vec<String> {
        let Some([a, b]) = self.extent() else {
            return vec![];
        };
        let Bounds {
            min: [x, _, z],
            max: [u, _, v],
        } = Bounds::from_corners(a, b, 0, 0);
        let mut parts = Vec::with_capacity(4);
        if self.polygon.get() {
            let n = self.points.with(Vec::len);
            if n < 3 {
                return vec!["Choose at least three corners".into()];
            }
            parts.push(format!("{n} corners"));
        }
        parts.extend([format!("X {x} to {u}"), format!("Z {z} to {v}")]);
        if matches!(self.drawing.get(), Some(Drawing::Keyboard { .. })) {
            parts.push("Enter to finish".into());
        } else if self.heights.pending.get() {
            parts.push("Finding heights…".into());
        } else if let Ok(bounds) = self.bounds()
            && bounds.max[1] >= bounds.min[1]
        {
            let [w, h, d] = bounds.size();
            parts.push(format!("{w} × {d} × {h}"));
        }
        parts
    }
}

#[component]
pub fn ShapeTools(footprint: Footprint) -> impl IntoView {
    let polygon = footprint.polygon;
    view! {
        <div class="row shape-tools">
            <button hidden=move||!polygon.get()||footprint.points.with(Vec::is_empty)
                on:click=move|_|footprint.undo_point()>"Undo point"</button>
            <button aria-pressed=move||polygon.get().to_string() title="Select a polygon with clicks or Enter"
                on:click=move|_|polygon.update(|v| *v = !*v)>"Polygon"</button>
        </div>
    }
}

#[component]
pub fn CropTools(
    footprint: Footprint,
    view: RwSignal<MapView>,
    proceed: Callback<Outline>,
) -> impl IntoView {
    let Footprint {
        polygon,
        points,
        heights,
        detect,
        ..
    } = footprint;
    let [bottom, top] = heights.fields;
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if let Ok(bounds) = footprint.valid() {
            proceed.run(bounds);
        }
    };
    view! {
        <div class="footprint" hidden=move||polygon.get() aria-hidden="true" style=move ||footprint.style(view.get())>
            <i/><i/><i/><i/>
        </div>
        <Polygon footprint view/>
        <small class="map-hint" hidden=move ||footprint.extent().is_some()>
            {move||crate::details(if polygon.get(){
                ["Click corners","Continue closes the polygon",""]
            }else{
                ["Drag to select","Shift-drag to pan","Scroll to zoom"]
            })}
        </small>
        <small class="key-hint" hidden=move ||footprint.extent().is_some()>
            {move||crate::details(["Arrows to move","Enter to set a corner","Plus or minus to zoom"])}
        </small>
        <form class="crop-tools" hidden=move ||footprint.extent().is_none() on:submit=submit
            data-draft=move||footprint.has_outline().then_some("")>
            <output class="crop-summary" title="Width × depth × height in blocks">{move ||crate::details(footprint.summary())}</output>
            <div class="row">
                <label>"Bottom"<input aria-label="Bottom" autocomplete="off" inputmode="numeric" placeholder=move||heights.placeholder(0) prop:value=move ||bottom.get()
                    on:focus=move |_|heights.focus(0) on:blur=move |_|heights.blur(0)
                    on:input=move |e|heights.edit(0,event_target_value(&e))/></label>
                <label>"Top"<input aria-label="Top" autocomplete="off" inputmode="numeric" placeholder=move||heights.placeholder(1) prop:value=move ||top.get()
                    on:focus=move |_|heights.focus(1) on:blur=move |_|heights.blur(1)
                    on:input=move |e|heights.edit(1,event_target_value(&e))/></label>
                <label><input type="checkbox" prop:checked=move ||detect.get()
                    on:change=move |e|detect.set(event_target_checked(&e))/>"Detect terrain"</label>
                <button class="primary" type="submit" disabled=move ||footprint.valid().is_err()>"Continue"</button>
                <button type="button" class="dismiss" aria-label="Clear footprint" title="Clear footprint" on:click=move |_|footprint.clear()>"×"</button>
            </div>
            <p class="crop-error" role="alert" hidden=move ||footprint.drawing.get().is_some()||heights.pending.get()||footprint.valid().is_ok()||polygon.get()&&points.with(|p|p.len()<3)>{move ||heights.error.get().or_else(|| footprint.valid().err().map(str::to_owned))}</p>
        </form>
    }
}

// when cells are large, shade the true block edges around the center-to-center line
fn shade_cells(path: &mut String, view: MapView, b: Bounds, mask: &[bool]) {
    use std::fmt::Write;
    let [x, _, z] = b.min;
    let [w, _, d] = b.size().map(|n| n as usize);
    let offset = |[px, pz]: [f64; 2]| {
        let [a, c] = view.world([px, pz]);
        [
            (a.floor() - f64::from(x)).max(0.) as usize,
            (c.floor() - f64::from(z)).max(0.) as usize,
        ]
    };
    let [left, top] = offset([0., 0.]);
    let [right, bottom] = offset(view.size);
    for row in top..d.min(bottom + 1) {
        let mut i = left;
        let end = w.min(right + 1);
        while i < end {
            if !mask[row * w + i] {
                i += 1;
                continue;
            }
            let start = i;
            while i < end && mask[row * w + i] {
                i += 1;
            }
            let [a, c] = view.pixel([f64::from(x) + start as f64, f64::from(z) + row as f64]);
            let [u, v] = view.pixel([f64::from(x) + i as f64, f64::from(z) + (row + 1) as f64]);
            let _ = write!(path, "M{a:.2} {c:.2}H{u:.2}V{v:.2}H{a:.2}Z");
        }
    }
}

#[component]
fn Polygon(footprint: Footprint, view: RwSignal<MapView>) -> impl IntoView {
    // one overlay in map coordinates, leave all input and picking on the WebGPU canvas
    let mask = Memo::new(move |_| {
        if !footprint.polygon.get() {
            return None;
        }
        footprint.points.with(|points| {
            let [a, b] = polygon::corners(points)?;
            let bounds = Bounds::from_corners(a, b, 0, 0);
            Some((bounds, polygon::mask(bounds, points).ok()?))
        })
    });
    let paths = Memo::new(move |_| {
        use std::fmt::Write;
        let v = view.get();
        let [w, h] = v.size;
        let mut line = String::new();
        let mut marks = String::new();
        let mut shade = String::new();
        footprint.points.with(|points| {
            for (i, p) in points.iter().enumerate() {
                let [x, y] = v.pixel(p.map(|x| f64::from(x) + 0.5));
                let op = if i == 0 { 'M' } else { 'L' };
                let _ = write!(line, "{op}{x} {y}");
                let _ = write!(marks, "M{x} {y}m-3 -3h6v6h-6Z");
            }
            if points.len() >= 3 {
                line.push('Z');
                shade = format!("M0 0H{w}V{h}H0Z");
                mask.with(|m| match m {
                    Some((bounds, inside)) if v.scale >= 4. => {
                        shade_cells(&mut shade, v, *bounds, inside)
                    }
                    _ => shade.push_str(&line),
                });
            }
        });
        (line, marks, shade)
    });
    view! {
        <svg class="polygon" aria-hidden="true" style:display=move||(!footprint.polygon.get()).then_some("none")>
            <path class="shade" d=move||paths.with(|p|p.2.clone())/>
            <path class="edge-back" d=move||paths.with(|p|p.0.clone())/>
            <path class="edge" d=move||paths.with(|p|p.0.clone())/>
            <path class="vertices" d=move||paths.with(|p|p.1.clone())/>
        </svg>
    }
}
