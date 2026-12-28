use std::{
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
    Json, Router,
    extract::{Path as Route, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use blueprint::GameStatus;
use materials::recipe::{Book, Graph};
use minecraft::assets::{CACHE_FILE, GameData};
use tempfile::NamedTempFile;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::worlds::pick;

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
    dir: PathBuf,
}

#[derive(Clone)]
pub struct Game(Arc<Mutex<Cache>>);

impl Game {
    pub fn new(dir: &Path) -> Self {
        let dir = dir.join("cache");
        let file = dir.join(CACHE_FILE);
        let (data, status) = if file.exists() {
            match GameData::load(&file,|_|Ok(())){
                Ok(data)=>(Some(Assets::new(data)),GameStatus::Ready),
                Err(_)=>(None,GameStatus::Failed("The cached game files are unreadable. Choose the original Java 1.21 client JAR again.".into()))
            }
        } else {
            (None, GameStatus::Missing)
        };
        Self(Arc::new(Mutex::new(Cache {
            data,
            status,
            dir,
            active: None,
        })))
    }

    pub fn data(&self) -> Option<Arc<Assets>> {
        self.0.lock().unwrap().data.clone()
    }

    pub fn routes(&self) -> Router {
        Router::new()
            .route("/api/game", get(status).post(start))
            .route("/api/game/{id}", delete(cancel))
            .route("/api/game/icons", axum::routing::post(icons))
            .with_state(self.clone())
    }

    fn import(&self, attempt: &Attempt) -> Result<Option<(GameData, NamedTempFile)>> {
        let Some(path) = pick("jar", &attempt.cancelled)? else {
            return Ok(None);
        };
        let report = |percent| -> Result<()> {
            let mut cache = self.0.lock().unwrap();
            ensure!(!attempt.cancelled.load(Ordering::Acquire), "Cancelled");
            cache.status = GameStatus::Reading(percent);
            Ok(())
        };
        let data =
            GameData::load(&path, |n| report((u16::from(n) * 3 / 4) as u8)).map_err(|why| {
                if why.is::<std::io::Error>() {
                    why.context(
                        "Cannot open that file. Choose the Minecraft 1.21 client JAR again.",
                    )
                } else {
                    why
                }
            })?;
        let dir = self.0.lock().unwrap().dir.clone();
        let storage =
            "Cannot save the game cache. Check disk space and permissions, then try again.";
        fs::create_dir_all(&dir).context(storage)?;
        let mut file = NamedTempFile::new_in(&dir).context(storage)?;
        let mut writer = BufWriter::new(file.as_file_mut());
        data.write_cache(&mut writer, |n| report(75 + n / 4))
            .context(storage)?;
        std::io::Write::flush(&mut writer).context(storage)?;
        drop(writer);
        file.as_file().sync_all().context(storage)?;
        Ok(Some((data, file)))
    }

    fn stop(&self, id: &str, reason: GameStatus) {
        let mut cache = self.0.lock().unwrap();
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

async fn status(State(game): State<Game>) -> Json<GameStatus> {
    Json(game.0.lock().unwrap().status.clone())
}

async fn cancel(State(game): State<Game>, Route(id): Route<String>) -> StatusCode {
    game.stop(&id, GameStatus::Missing);
    StatusCode::NO_CONTENT
}

async fn start(State(game): State<Game>) -> Result<String, (StatusCode, &'static str)> {
    let id = Uuid::new_v4().simple().to_string();
    let attempt = Arc::new(Attempt {
        id: id.clone(),
        cancelled: AtomicBool::new(false),
    });
    {
        let mut cache = game.0.lock().unwrap();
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
        let worker = game.clone();
        let control = attempt.clone();
        let task = spawn_blocking(move || worker.import(&control));
        let Ok(result) = tokio::time::timeout(Duration::from_secs(300), task).await else {
            game.stop(
                &attempt.id,
                GameStatus::Failed(
                    "The file chooser timed out. Choose the client JAR again.".into(),
                ),
            );
            return;
        };
        let mut cache = game.0.lock().unwrap();
        if attempt.cancelled.load(Ordering::Acquire) {
            return;
        }
        cache.active = None;
        cache.status = match result {
            Ok(Ok(Some((data, file)))) => match file.persist(cache.dir.join(CACHE_FILE)) {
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
    Json(ids): Json<Vec<String>>,
) -> Result<Response, StatusCode> {
    let data = game.data().ok_or(StatusCode::CONFLICT)?;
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
