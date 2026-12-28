use std::sync::Arc;

use blueprint::{GameStatus, JavaVersion};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};

use crate::{Project, Ui, get, scene::Editor, send};

#[derive(Clone, Copy)]
struct Setup {
    version: JavaVersion,
    state: RwSignal<Option<GameStatus>>,
    handle: StoredValue<Option<String>>,
    epoch: StoredValue<u32>,
}

pub(super) fn path(version: JavaVersion) -> String {
    format!("/api/java/{}/game", version.data())
}

impl Setup {
    fn stop(self, id: String) {
        let url = format!("{}/{id}", path(self.version));
        spawn_local(async move {
            let _ = Request::delete(&url).send().await;
        });
    }

    fn cancel(self) {
        self.epoch.update_value(|n| *n += 1);
        if let Some(id) = self.handle.try_update_value(Option::take).flatten() {
            self.stop(id)
        }
        self.state.set(Some(GameStatus::Missing));
    }

    fn check(self, choose: bool) {
        let key = self
            .epoch
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap();
        if choose {
            self.state.set(Some(GameStatus::Choosing))
        }
        spawn_local(async move {
            if let Err(why) = self.poll(key, choose).await
                && self.epoch.try_get_value() == Some(key)
            {
                self.cancel();
                self.state.set(Some(GameStatus::Failed(why)));
            }
        });
    }

    async fn poll(self, key: u32, choose: bool) -> Result<(), String> {
        if choose {
            let id = send(Request::post(&path(self.version)))
                .await?
                .text()
                .await
                .map_err(|_| "Cannot start the file chooser.")?;
            if self.epoch.try_get_value() != Some(key) {
                self.stop(id);
                return Ok(());
            }
            self.handle.set_value(Some(id));
        }
        while self.epoch.try_get_value() == Some(key) {
            let status = get::<GameStatus>(&path(self.version)).await?;
            if self.epoch.try_get_value() != Some(key) {
                break;
            }
            let done = !matches!(status, GameStatus::Choosing | GameStatus::Reading(_));
            if done {
                self.handle.set_value(None);
            }
            if self.state.get_untracked().as_ref() != Some(&status) {
                self.state.set(Some(status))
            }
            if done {
                break;
            }
            TimeoutFuture::new(80).await;
        }
        Ok(())
    }
}

#[component]
pub fn GameGate(ui: Ui, project: Arc<Project>) -> impl IntoView {
    let version = project.version;
    let draft = project.saved().is_none().then_some("");
    let setup = Setup {
        version,
        state: RwSignal::new(None),
        handle: StoredValue::new(None),
        epoch: StoredValue::new(0),
    };
    setup.check(false);
    on_cleanup(move || {
        if let Some(id) = setup.handle.try_update_value(Option::take).flatten() {
            setup.stop(id)
        }
    });
    let previous = project.clone();
    let back = move |_| {
        setup.cancel();
        previous.back(ui);
    };
    view! {{move || match setup.state.get(){
        Some(GameStatus::Ready)=>view!{<Editor ui project=project.clone()/>}.into_any(),
        Some(GameStatus::Choosing|GameStatus::Reading(_))=>view!{
            <section class="center" data-draft=draft>
                <h1>{format!("Loading Minecraft {version}")}</h1>
                <progress aria-label="Loading game data" max="100" value=move ||match setup.state.get(){
                    Some(GameStatus::Reading(n))=>n.max(2), _=>2
                }></progress>
                <button on:click=move |_|setup.cancel()>"Cancel"</button>
            </section>
        }.into_any(),
        Some(status)=>view!{
            <section class="center" data-draft=draft>
                <h1>{format!("Minecraft {version} files needed")}</h1>
                {match status{
                    GameStatus::Failed(message)=>view!{<p role="alert">{message}</p>}.into_any(),
                    _=>view!{<p>"Choose "<strong>{format!("{version}.jar")}</strong>" on this Mac to load the models, textures and recipes for this build."</p>}.into_any(),
                }}
                <div class="row">
                    <button on:click=back.clone()>"← Back"</button>
                    <button node_ref=crate::focus::initial_button() class="primary" on:click=move |_|setup.check(true)>"Choose its file"</button>
                </div>
            </section>
        }.into_any(),
        None=>view!{<section class="center" role="status" data-draft=draft>"Checking game data…"</section>}.into_any(),
    }}}
}
