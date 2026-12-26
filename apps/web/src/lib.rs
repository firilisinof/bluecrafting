#![cfg(target_arch = "wasm32")]

use gloo_net::http::Request;
use leptos::prelude::*;
use renderer::Probe;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(start)]
pub fn start() {
    leptos::mount::mount_to_body(App);
}

async fn database_status() -> String {
    let response = match Request::get("/api/status").send().await {
        Ok(response) => response,
        Err(_) => return "Local server unreachable".into(),
    };
    if !response.ok() {
        return format!("Database unavailable (HTTP {})", response.status());
    }
    match response.text().await {
        Ok(version) => format!("Local · SQLite {version}"),
        Err(_) => "Could not read database status".into(),
    }
}

#[component]
fn App() -> impl IntoView {
    let (status, set_status) = signal("Connecting to local database…".to_string());
    leptos::task::spawn_local(async move {
        set_status.set(database_status().await);
    });

    view! {
        <main>
            <header class="app-header">
                <h1>"Minecraft Blueprints"</h1>
                <span role="status">{status}</span>
            </header>
            <Probe/>
        </main>
    }
}
