mod access;
mod game;
mod library;
mod worlds;

use std::{
    fs,
    net::{Ipv4Addr, SocketAddrV4},
    path::{Path, PathBuf},
};

use access::Access;
use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    middleware,
    response::{Html, IntoResponse},
    routing::get,
};
use serde_json::json;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqliteSynchronous},
};
use tokio::net::TcpListener;
use tower_http::services::ServeFile;
pub use worlds::{Input, Picker, WorldSession};

const ADDRESS: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 4317);
const ASSETS: [&str; 2] = ["bluecrafting_web.js", "bluecrafting_web_bg.wasm"];

const LOCK: &str = ".bluecrafting.lock";

pub struct Server {
    listener: TcpListener,
    router: Router,
    access: Access,
    session: WorldSession,
    _lock: fs::File,
}

impl Server {
    pub async fn development(
        dir: &Path,
        assets: &Path,
        world: Option<PathBuf>,
        jar: Option<PathBuf>,
    ) -> Result<Self> {
        Self::bind(
            dir,
            assets,
            worlds::Inputs {
                world,
                jar,
                ..Default::default()
            },
        )
        .await
    }

    pub async fn desktop(dir: &Path, assets: &Path, picker: Picker) -> Result<Self> {
        Self::bind(
            dir,
            assets,
            worlds::Inputs {
                picker: Some(picker),
                ..Default::default()
            },
        )
        .await
    }

    async fn bind(dir: &Path, assets: &Path, inputs: worlds::Inputs) -> Result<Self> {
        prepare_directory(dir)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join(LOCK))
            .context("Cannot open the library lock. Check folder permissions.")?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => anyhow::bail!(
                "This library is already open. Switch to the other copy of Bluecrafting or close it first."
            ),
            Err(fs::TryLockError::Error(error)) => {
                return Err(error).context(
                    "Cannot lock this library. Check folder permissions and file locking support.",
                );
            }
        }
        let desktop = inputs.picker.is_some();
        let address = if desktop {
            SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)
        } else {
            ADDRESS
        };
        let listener = TcpListener::bind(address)
            .await
            .with_context(|| format!("Cannot bind {address}"))?;
        let access = Access::new(listener.local_addr()?.port(), desktop);
        let pool = open_database(dir).await?;
        if desktop {
            library::recover_imports(dir, &pool)
                .await
                .context("Cannot finish an interrupted library import")?;
        }
        let session = inputs.session.clone();
        let router = app(pool, assets, dir, inputs, access.clone())?;
        Ok(Self {
            listener,
            router,
            access,
            session,
            _lock: lock,
        })
    }

    pub fn origin(&self) -> String {
        format!("http://{}", self.access.host)
    }

    pub fn user_agent(&self) -> Option<&str> {
        self.access.agent.as_deref()
    }

    pub fn world_session(&self) -> WorldSession {
        self.session.clone()
    }

    pub async fn serve(self) -> Result<()> {
        axum::serve(self.listener, self.router).await?;
        Ok(())
    }
}

fn prepare_directory(dir: &Path) -> Result<()> {
    ensure!(
        !dir.as_os_str().is_empty(),
        "BLUECRAFTING_DATA_DIR must be a nonempty directory path"
    );
    fs::create_dir_all(dir)
        .with_context(|| format!("Cannot create directory {}", dir.display()))?;
    Ok(())
}

async fn open_database(dir: &Path) -> Result<SqlitePool> {
    prepare_directory(dir)?;
    let file = dir.join("library.sqlite");
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options)
        .await
        .with_context(|| format!("Cannot open {}", file.display()))?;
    library::init(&pool).await?;
    Ok(pool)
}

fn app(
    pool: SqlitePool,
    assets: &Path,
    dir: &Path,
    inputs: worlds::Inputs,
    access: Access,
) -> Result<Router> {
    let game = game::Game::new(dir);
    let library = library::Library::new(pool.clone(), dir);
    let index = include_str!("../../web/index.html");
    let desktop = inputs.picker.is_some();
    let mut router = Router::new()
        .route(
            "/",
            get(move || async move {
                Html(if desktop {
                    index.replacen("<html ", "<html data-desktop ", 1)
                } else {
                    index.to_owned()
                })
            }),
        )
        .route("/api/status", get(status));

    for name in ASSETS {
        let path = assets.join(name);
        ensure!(
            path.is_file(),
            "Missing {}. {}",
            path.display(),
            if desktop {
                "Reinstall Bluecrafting."
            } else {
                "Start the app with ./run.sh"
            }
        );
        router = router.route_service(&format!("/pkg/{name}"), ServeFile::new(path));
    }
    let mut router = router.with_state(pool);
    if let Some(picker) = inputs.picker {
        router = router.merge(library::imports(picker));
    }
    Ok(router
        .merge(worlds::router(&inputs.session))
        .merge(game.routes())
        .merge(library::routes())
        .layer(axum::Extension(std::sync::Arc::new(inputs)))
        .layer(axum::Extension(game))
        .layer(axum::Extension(library))
        .merge(theme())
        .layer(middleware::from_fn_with_state(access, access::local_only)))
}

// bundle only the named design resources, independent of the working directory
fn theme() -> Router {
    macro_rules! asset {
        ($name:literal,$mime:literal) => {
            get(async || {
                (
                    [(header::CONTENT_TYPE, $mime)],
                    include_bytes!(concat!("../../web/", $name)).as_slice(),
                )
            })
        };
    }
    Router::new()
        .route("/start.js", asset!("start.js", "text/javascript"))
        .route("/icons/edit.svg", asset!("icons/edit.svg", "image/svg+xml"))
        .route(
            "/icons/terrain.svg",
            asset!("icons/terrain.svg", "image/svg+xml"),
        )
        .route(
            "/icons/brush.svg",
            asset!("icons/brush.svg", "image/svg+xml"),
        )
        .route("/icons/wand.svg", asset!("icons/wand.svg", "image/svg+xml"))
        .route("/icons/box.svg", asset!("icons/box.svg", "image/svg+xml"))
        .route("/icons/add.svg", asset!("icons/add.svg", "image/svg+xml"))
        .route(
            "/icons/remove.svg",
            asset!("icons/remove.svg", "image/svg+xml"),
        )
        .route("/icons/undo.svg", asset!("icons/undo.svg", "image/svg+xml"))
        .route("/icons/redo.svg", asset!("icons/redo.svg", "image/svg+xml"))
        .route(
            "/icons/folder.svg",
            asset!("icons/folder.svg", "image/svg+xml"),
        )
        .route(
            "/icons/model.svg",
            asset!("icons/model.svg", "image/svg+xml"),
        )
        .route(
            "/icons/layers.svg",
            asset!("icons/layers.svg", "image/svg+xml"),
        )
        .route(
            "/icons/inspect.svg",
            asset!("icons/inspect.svg", "image/svg+xml"),
        )
        .route(
            "/icons/measure.svg",
            asset!("icons/measure.svg", "image/svg+xml"),
        )
        .route(
            "/theme/background.png",
            asset!("theme/background.png", "image/png"),
        )
        .route(
            "/theme/medium.ttf",
            asset!("theme/BarlowSemiCondensed-Medium.ttf", "font/ttf"),
        )
        .route(
            "/theme/semibold.ttf",
            asset!("theme/BarlowSemiCondensed-SemiBold.ttf", "font/ttf"),
        )
        .route("/theme/OFL.txt", asset!("theme/OFL.txt", "text/plain"))
}

async fn status(State(pool): State<SqlitePool>) -> Result<impl IntoResponse, StatusCode> {
    let sqlite: String = sqlx::query_scalar("SELECT sqlite_version()")
        .fetch_one(&pool)
        .await
        .map_err(|error| {
            eprintln!(
                "{}",
                json!({"event": "database_error", "error": error.to_string()})
            );
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    Ok((
        [("x-bluecrafting-version", env!("CARGO_PKG_VERSION"))],
        sqlite,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        extract::Request,
    };
    use tower::ServiceExt;

    fn test_app(pool: SqlitePool, dir: &Path) -> Router {
        for name in ASSETS {
            fs::write(dir.join(name), "fixture").unwrap();
        }
        app(pool, dir, dir, Default::default(), Access::development()).unwrap()
    }

    fn get_local(uri: &str) -> Request {
        Request::get(uri)
            .header(header::HOST, ADDRESS.to_string())
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn database_survives_restart_and_reports_invalid_paths() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("fresh");
        let pool = open_database(&dir).await.unwrap();
        sqlx::query("PRAGMA user_version = 12")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;

        let reopened = open_database(&dir).await.unwrap();
        let version: i64 = sqlx::query_scalar("PRAGMA user_version")
            .fetch_one(&reopened)
            .await
            .unwrap();
        assert_eq!(version, 12);
        assert!(open_database(&dir.join("library.sqlite")).await.is_err());
    }

    #[tokio::test]
    async fn reject_malformed_databases_without_overwriting_them() {
        let temp = tempfile::tempdir().unwrap();
        let db_path = temp.path().join("library.sqlite");
        let fixture = b"cannot be opened as an SQLite database";
        fs::write(&db_path, fixture).unwrap();
        assert!(open_database(temp.path()).await.is_err());
        assert_eq!(fs::read(db_path).unwrap(), fixture);
    }

    #[tokio::test]
    async fn local_routes_read_the_live_database_and_limit_file_access() {
        let temp = tempfile::tempdir().unwrap();
        let pool = open_database(temp.path()).await.unwrap();
        assert!(
            app(
                pool.clone(),
                temp.path(),
                temp.path(),
                Default::default(),
                Access::development()
            )
            .is_err()
        );
        let router = test_app(pool.clone(), temp.path());

        let index = router.clone().oneshot(get_local("/")).await.unwrap();
        assert_eq!(index.status(), StatusCode::OK);
        let response = router
            .clone()
            .oneshot(get_local("/api/status"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()["x-bluecrafting-version"],
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let version = to_bytes(response.into_body(), 100).await.unwrap();
        assert!(version.starts_with(b"3."));
        let wasm = router
            .clone()
            .oneshot(get_local("/pkg/bluecrafting_web_bg.wasm"))
            .await
            .unwrap();
        assert_eq!(wasm.headers()[header::CONTENT_TYPE], "application/wasm");
        for uri in ["/data/library.sqlite", "/pkg/library.sqlite"] {
            let private = router.clone().oneshot(get_local(uri)).await.unwrap();
            assert_eq!(private.status(), StatusCode::NOT_FOUND);
        }

        pool.close().await;
        let unavailable = router.oneshot(get_local("/api/status")).await.unwrap();
        assert_eq!(unavailable.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn reject_unexpected_hosts_and_origins() {
        assert!(ADDRESS.ip().is_loopback());
        let pool = SqlitePool::connect_lazy("sqlite::memory:").unwrap();
        let temp = tempfile::tempdir().unwrap();
        let router = test_app(pool, temp.path());
        for (header, value) in [
            (header::HOST, "other.test:4317"),
            (header::ORIGIN, "https://other.test"),
        ] {
            let mut request = get_local("/");
            request.headers_mut().insert(header, value.parse().unwrap());
            let response = router.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
        for origin in [None, Some("https://other.test"), Some("null")] {
            let mut request =
                Request::post("/api/worlds").header(header::HOST, ADDRESS.to_string());
            if let Some(value) = origin {
                request = request.header(header::ORIGIN, value);
            }
            let response = router
                .clone()
                .oneshot(request.body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
    }
}
