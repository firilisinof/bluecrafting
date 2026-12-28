use std::{
    collections::VecDeque,
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use axum::{
    Extension, Json, Router,
    extract::{Path as Route, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use blueprint::{GameStatus, JavaVersion};
use materials::recipe::{Book, Graph};
use minecraft::assets::{GameData, cache_file};
use tempfile::NamedTempFile;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::worlds::{Input, Inputs};

struct Attempt {
    id: String,
    cancelled: AtomicBool,
}

pub struct Assets {
    pub session: Uuid,
    pub client: GameData,
    recipes: OnceLock<Graph>,
}

impl Assets {
    fn new(client: GameData) -> Arc<Self> {
        Arc::new(Self {
            session: Uuid::new_v4(),
            client,
            recipes: OnceLock::new(),
        })
    }

    pub fn recipes(&self) -> &Graph {
        self.recipes
            .get_or_init(|| Book::read(&self.client).defaults())
    }
}

struct Cache {
    data: Option<Arc<Assets>>,
    status: GameStatus,
    active: Option<Arc<Attempt>>,
}

#[derive(Clone)]
struct Client {
    version: JavaVersion,
    dir: PathBuf,
    cache: Arc<Mutex<Cache>>,
}

#[derive(Clone)]
pub struct Game {
    dir: PathBuf,
    clients: Arc<tokio::sync::Mutex<VecDeque<Client>>>,
}

impl Game {
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.join("cache"),
            clients: Default::default(),
        }
    }

    pub fn routes(&self) -> Router {
        Router::new()
            .route("/api/java/{version}/game", get(status).post(start))
            .route("/api/java/{version}/game/{id}", delete(cancel))
            .route("/api/java/{version}/game/icons", axum::routing::post(icons))
            .with_state(self.clone())
    }

    async fn client(&self, version: JavaVersion) -> Result<Client, StatusCode> {
        // serialize cold cache opens without holding a synchronous lock over io
        let mut clients = self.clients.lock().await;
        if let Some(i) = clients.iter().position(|c| c.version == version) {
            let client = clients.remove(i).unwrap();
            clients.push_back(client.clone());
            return Ok(client);
        }
        // four open worlds can use four clients, with no eviction of active imports
        if clients.len() >= 4 {
            let i = clients
                .iter()
                .position(|c| {
                    Arc::strong_count(&c.cache) == 1 && c.cache.lock().unwrap().active.is_none()
                })
                .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
            clients.remove(i);
        }
        let dir = self.dir.clone();
        let client = spawn_blocking(move || Client::open(dir, version))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        clients.push_back(client.clone());
        Ok(client)
    }

    // keep any live job, but let a missing client see an imported cache on the next open
    pub async fn refresh(&self) {
        self.clients.lock().await.retain(|client| {
            let cache = client.cache.lock().unwrap();
            cache.data.is_some() || cache.active.is_some()
        });
    }

    pub async fn data(&self, version: JavaVersion) -> Result<Arc<Assets>, StatusCode> {
        let client = self.client(version).await?;
        let cache = client.cache.lock().unwrap();
        cache.data.clone().ok_or(StatusCode::CONFLICT)
    }
}

impl Client {
    fn open(dir: PathBuf, version: JavaVersion) -> Self {
        let file = dir.join(cache_file(version));
        let (data, status) = if file.exists() {
            match GameData::load_for(&file, version, |_| Ok(())) {
                Ok(data) => (Some(Assets::new(data)), GameStatus::Ready),
                Err(why) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"event":"game_cache_invalid","version":version,"error":format!("{why:#}")})
                    );
                    (
                        None,
                        GameStatus::Failed(format!(
                            "The cached game files are unreadable. Choose the original {version}.jar again."
                        )),
                    )
                }
            }
        } else {
            (None, GameStatus::Missing)
        };
        Self {
            dir,
            version,
            cache: Arc::new(Mutex::new(Cache {
                data,
                status,
                active: None,
            })),
        }
    }

    fn import(
        &self,
        attempt: &Attempt,
        inputs: &Inputs,
    ) -> Result<Option<(GameData, NamedTempFile)>> {
        let Some(path) = inputs.pick(Input::Client(self.version), &attempt.cancelled)? else {
            return Ok(None);
        };
        let report = |percent| -> Result<()> {
            let mut cache = self.cache.lock().unwrap();
            ensure!(!attempt.cancelled.load(Ordering::Acquire), "Cancelled");
            cache.status = GameStatus::Reading(percent);
            Ok(())
        };
        let data = GameData::load_for(&path, self.version, |n| {
            report((u16::from(n) * 3 / 4) as u8)
        })
        .map_err(|why| {
            if why.is::<std::io::Error>() {
                why.context(format!(
                    "Cannot open that file. Choose {}.jar again.",
                    self.version
                ))
            } else {
                why
            }
        })?;
        let dir = &self.dir;
        let storage =
            "Cannot save the game cache. Check disk space and permissions, then try again.";
        fs::create_dir_all(dir).context(storage)?;
        let mut file = NamedTempFile::new_in(dir).context(storage)?;
        let mut writer = BufWriter::new(file.as_file_mut());
        data.write_cache(&mut writer, |n| report(75 + n / 4))
            .context(storage)?;
        std::io::Write::flush(&mut writer).context(storage)?;
        drop(writer);
        file.as_file().sync_all().context(storage)?;
        Ok(Some((data, file)))
    }

    fn stop(&self, id: &str, reason: GameStatus) {
        let mut cache = self.cache.lock().unwrap();
        if cache.active.as_ref().is_some_and(|a| a.id == id) {
            cache
                .active
                .take()
                .unwrap()
                .cancelled
                .store(true, Ordering::Release);
            cache.status = reason;
        }
    }
}

async fn status(
    State(game): State<Game>,
    Route(version): Route<JavaVersion>,
) -> Result<Json<GameStatus>, StatusCode> {
    let client = game.client(version).await?;
    let status = client.cache.lock().unwrap().status.clone();
    Ok(Json(status))
}

async fn cancel(
    State(game): State<Game>,
    Route((version, id)): Route<(JavaVersion, String)>,
) -> Result<StatusCode, StatusCode> {
    game.client(version).await?.stop(&id, GameStatus::Missing);
    Ok(StatusCode::NO_CONTENT)
}

async fn start(
    State(game): State<Game>,
    Extension(inputs): Extension<Arc<Inputs>>,
    Route(version): Route<JavaVersion>,
) -> Result<String, (StatusCode, &'static str)> {
    let client = game
        .client(version)
        .await
        .map_err(|status| (status, "Cannot open the game cache. Try again."))?;
    let id = Uuid::new_v4().simple().to_string();
    let attempt = Arc::new(Attempt {
        id: id.clone(),
        cancelled: AtomicBool::new(false),
    });
    {
        let mut cache = client.cache.lock().unwrap();
        if cache.data.is_some() {
            return Ok(id);
        }
        if cache.active.is_some() {
            return Err((
                StatusCode::CONFLICT,
                "Finish choosing the client JAR in the other window.",
            ));
        }
        cache.active = Some(attempt.clone());
        cache.status = GameStatus::Choosing;
    }
    tokio::spawn(async move {
        let worker = client.clone();
        let control = attempt.clone();
        let task = spawn_blocking(move || worker.import(&control, &inputs));
        let Ok(result) = tokio::time::timeout(Duration::from_secs(300), task).await else {
            client.stop(
                &attempt.id,
                GameStatus::Failed(
                    "The file chooser timed out. Choose the client JAR again.".into(),
                ),
            );
            return;
        };
        let mut cache = client.cache.lock().unwrap();
        if attempt.cancelled.load(Ordering::Acquire) {
            return;
        }
        cache.active = None;
        cache.status = match result {
            Ok(Ok(Some((data, file)))) => match file.persist(client.dir.join(cache_file(version))) {
                Ok(_) => {
                    cache.data = Some(Assets::new(data));
                    GameStatus::Ready
                }
                Err(_) => GameStatus::Failed(
                    "Cannot save the game cache. Check disk space and permissions, then try again."
                        .into(),
                ),
            },
            Ok(Ok(None)) => GameStatus::Missing,
            Ok(Err(reason)) => GameStatus::Failed(reason.to_string()),
            Err(_) => {
                GameStatus::Failed("Could not read the client JAR. Choose a complete file.".into())
            }
        };
    });
    Ok(id)
}

async fn icons(
    State(game): State<Game>,
    Route(version): Route<JavaVersion>,
    Json(ids): Json<Vec<String>>,
) -> Result<Response, StatusCode> {
    let data = game.data(version).await?;
    let permit = crate::worlds::WORKERS
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let images = spawn_blocking(move || {
        let _permit = permit;
        data.client
            .inventory(&ids)?
            .encode()
            .map_err(anyhow::Error::msg)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(match images {
        Ok(bytes) => bytes.into_response(),
        Err(reason) => (StatusCode::UNPROCESSABLE_ENTITY, format!("{reason:#}")).into_response(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn evict_only_idle_clients_and_keep_unrelated_choosers_running() {
        let dir = tempfile::tempdir().unwrap();
        let game = Game::new(dir.path());
        let versions = JavaVersion::RELEASES;
        for version in versions.into_iter().take(4) {
            let client = game.client(version).await.unwrap();
            client.cache.lock().unwrap().active = Some(Arc::new(Attempt {
                id: version.id().to_owned(),
                cancelled: AtomicBool::new(false),
            }));
        }
        let status = game.client(versions[4]).await.err().unwrap();
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        let client = game.client(versions[1]).await.unwrap();
        client.stop(versions[0].id(), GameStatus::Missing);
        assert!(client.cache.lock().unwrap().active.is_some());
        client.stop(versions[1].id(), GameStatus::Missing);
        assert!(game.client(versions[4]).await.is_err());
        drop(client);
        for version in versions.into_iter().skip(4) {
            let _ = game.client(version).await.unwrap();
        }
        let clients = game.clients.lock().await;
        assert_eq!(clients.len(), 4);
        for (i, c) in clients.iter().take(3).enumerate() {
            assert_eq!(c.version, versions[[0, 2, 3][i]]);
            assert!(c.cache.lock().unwrap().active.is_some());
        }
    }
}
