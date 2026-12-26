use crate::{
    gpu::Gpu,
    scene::{self, SIZE, TOP},
};
use leptos::{html, prelude::*, task::spawn_local};

#[component]
pub fn Probe() -> impl IntoView {
    let [width, height] = SIZE.map(|dimension| (dimension * 2.) as u32);
    let canvas = NodeRef::<html::Canvas>::new();
    let gpu = RwSignal::new_local(None::<Gpu>);
    let error = RwSignal::new(None::<String>);
    let layer = RwSignal::new(TOP);
    let selected = RwSignal::new(None::<scene::Block>);

    canvas.on_load(move |element| {
        spawn_local(async move {
            let result = Gpu::open(element, move |message| {
                error.try_set(Some(message));
            })
            .await;
            match result {
                Ok(renderer) => {
                    gpu.try_set(Some(renderer));
                }
                Err(message) => {
                    error.try_set(Some(message));
                }
            }
        });
    });

    let geometry = Memo::new(move |_| scene::faces(layer.get()));
    Effect::new(move |_| {
        gpu.with(|renderer| {
            if let Some(renderer) = renderer {
                let result = geometry.with(|faces| renderer.draw(faces, selected.get()));
                if let Err(message) = result {
                    error.set(Some(message));
                }
            }
        });
    });

    let pick = move |event: web_sys::MouseEvent| {
        let Some(canvas) = canvas.get_untracked() else {
            return;
        };
        let rect = canvas.get_bounding_client_rect();
        let point = [
            (f64::from(event.client_x()) - rect.left()) as f32 * SIZE[0] / rect.width() as f32,
            (f64::from(event.client_y()) - rect.top()) as f32 * SIZE[1] / rect.height() as f32,
        ];
        let hit = geometry.with_untracked(|faces| scene::pick(faces, point));
        if let Some([_, y, _]) = hit {
            layer.set(y);
        }
        selected.set(hit);
    };

    let inspect = move || match selected.get() {
        Some(pos @ [x, y, z]) => format!("{:?}   ·   X {x}   Y {y}   Z {z}", scene::block(pos)),
        None => "Click a block in either view to inspect its layer.".to_owned(),
    };

    view! {
        <section class="probe">
            <style>{include_str!("probe.css")}</style>
            <div class="probe-toolbar">
                <h2>"Watchtower"</h2>
                <label>"Cut height"
                    <input type="range" min="0" max=TOP step="1" prop:value=move || layer.get()
                        disabled=move || gpu.with(Option::is_none) || error.get().is_some()
                        on:input=move |event| {
                            if let Ok(y) = event_target_value(&event).parse::<u8>() {
                                layer.set(y.min(TOP));
                                selected.set(None);
                            }
                        }/>
                    <output>{move || format!("Y {}",layer.get())}</output>
                </label>
            </div>
            <div class="probe-stage" hidden=move || error.get().is_some()>
                <div class="probe-labels"><span>"3D cutaway"</span><span>"Active layer"</span></div>
                <canvas node_ref=canvas width=width height=height
                        aria-label="Watchtower cutaway and top-down grid" on:click=pick/>
            </div>
            <p role="status">{move || match error.get() {
                Some(message) => message,
                None if gpu.with(Option::is_none) => "Starting WebGPU…".to_owned(),
                None => inspect(),
            }}</p>
        </section>
    }
}
