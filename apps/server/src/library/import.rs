mod recovery;
mod snapshot;
pub(crate) use recovery::recover_imports;

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result, ensure};
use axum::{
    Extension, Router,
    extract::{Path as Route, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use blueprint::{JavaVersion, title};
use minecraft::assets::{GameData, cache_file};
use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
use tempfile::NamedTempFile;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::{Library, Record, format};
use crate::{Input, Picker, game::Game};
use snapshot::{Snapshot, folder, stage};

const IN_USE: &str = "Close the previous copy of Bluecrafting before importing this library. If it stopped unexpectedly, reopen it once and close it again.";
const INVALID: &str = "Choose a complete data folder with library.sqlite and its blueprint files. Check folder permissions or try a backup.";
const STORAGE: &str =
    "Could not copy the library. Check free disk space and folder permissions, then try again.";

#[derive(Clone, Default)]
pub(super) struct ActiveImport {
    active: Arc<Mutex<(u32, Weak<AtomicBool>)>>,
}

impl ActiveImport {
    pub(super) fn running(&self) -> bool {
        self.active.lock().unwrap().1.upgrade().is_some()
    }
}

pub(crate) fn imports(picker: Picker) -> Router {
    Router::new()
        .route("/api/library/import/{id}", post(start).delete(cancel))
        .with_state(picker)
}

async fn cancel(Extension(library): Extension<Library>, Route(id): Route<u32>) -> StatusCode {
    let active = library.import.active.lock().unwrap();
    if active.0 == id
        && let Some(flag) = active.1.upgrade()
    {
        flag.store(true, Ordering::Relaxed);
    }
    StatusCode::NO_CONTENT
}

fn check(flag: &AtomicBool) -> Result<()> {
    ensure!(!flag.load(Ordering::Relaxed), "Import cancelled");
    Ok(())
}

async fn start(
    State(picker): State<Picker>,
    Route(id): Route<u32>,
    Extension(library): Extension<Library>,
    Extension(game): Extension<Game>,
) -> Response {
    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut active = library.import.active.lock().unwrap();
        if active.1.upgrade().is_some() {
            return (StatusCode::CONFLICT, "Another import is in progress.").into_response();
        }
        *active = (id, Arc::downgrade(&flag));
    }
    let cancel = flag.clone();
    // a confirmed copy outlives its HTTP request if WebKit loses the page
    let result = spawn_blocking(move || {
        let Some(source) = picker(Input::Library, &cancel)? else {
            return Ok(None);
        };
        tokio::runtime::Handle::current().block_on(async {
            let summary = merge(&library, &source, &cancel).await?;
            game.refresh().await;
            Ok(Some(summary))
        })
    })
    .await;
    match result {
        Ok(Ok(Some(summary))) => summary.message().into_response(),
        Ok(Ok(None)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(_)) if flag.load(Ordering::Relaxed) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => failure(e.into()),
        Ok(Err(e)) => failure(e),
    }
}

fn failure(error: anyhow::Error) -> Response {
    eprintln!(
        "{}",
        serde_json::json!({"event":"library_import_failed","error":format!("{error:#}")})
    );
    if error.to_string() == IN_USE {
        (StatusCode::CONFLICT, IN_USE).into_response()
    } else if error.to_string() == STORAGE
        || error
            .downcast_ref::<std::io::Error>()
            .is_some_and(|e| e.kind() == std::io::ErrorKind::StorageFull)
    {
        (StatusCode::INSUFFICIENT_STORAGE, STORAGE).into_response()
    } else {
        (StatusCode::UNPROCESSABLE_ENTITY, INVALID).into_response()
    }
}

#[derive(Default, Debug, PartialEq)]
struct Summary {
    added: usize,
    kept: usize,
    invalid_caches: usize,
}

impl Summary {
    fn message(&self) -> String {
        let builds = |n| if n == 1 { "build" } else { "builds" };
        let mut msg = format!("Added {} {}.", self.added, builds(self.added));
        if self.kept > 0 {
            msg.push_str(&format!(
                " Kept {} existing {} unchanged.",
                self.kept,
                builds(self.kept)
            ));
        }
        if self.invalid_caches > 0 {
            msg.push_str(
                " Some game files were unreadable. Choose the matching JAR when you open a build.",
            );
        }
        msg
    }
}

struct Pending {
    temp: NamedTempFile,
    path: PathBuf,
}

fn caches(
    root: &Path,
    destination: &Path,
    temp: &Path,
    summary: &mut Summary,
    cancel: &AtomicBool,
) -> Result<Vec<Pending>> {
    let source = root.join("cache");
    let output = destination.join("cache");
    let mut files = vec![];
    if !folder(&source)? {
        return Ok(files);
    }
    for version in JavaVersion::RELEASES {
        check(cancel)?;
        let name = cache_file(version);
        let path = output.join(&name);
        if path.try_exists()? {
            continue;
        }
        let Some(file) = stage(&source.join(name), temp, 128 << 20, cancel)? else {
            continue;
        };
        if GameData::load_for(file.path(), version, |_| check(cancel)).is_err() {
            summary.invalid_caches += 1;
            continue;
        }
        files.push(Pending { temp: file, path });
    }
    Ok(files)
}

// all files have been validated by this point. remove only our own new files on a failed publish
fn publish(pending: Vec<Pending>, cancel: &AtomicBool) -> Result<()> {
    let mut copied = vec![];
    let result = (|| -> Result<()> {
        for Pending { temp, path } in pending {
            check(cancel)?;
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            ensure!(folder(dir)?, "Invalid destination");
            if path.extension().is_some_and(|ext| ext == "mcbp") {
                recovery::remember(&temp, &path)?;
            }
            temp.persist_noclobber(&path)?;
            copied.push(path);
        }
        for dir in copied
            .iter()
            .filter_map(|path| path.parent())
            .collect::<std::collections::BTreeSet<_>>()
        {
            File::open(dir)?.sync_all()?;
        }
        Ok(())
    })();
    if result.is_err() {
        for file in copied {
            if let Err(error) = fs::remove_file(file) {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"import_cleanup_failed","error":error.to_string()})
                );
            }
        }
    }
    result
}

async fn merge(library: &Library, root: &Path, cancel: &AtomicBool) -> Result<Summary> {
    let _writer = library.writes.lock().await;
    let destination = library.dir.parent().unwrap();
    let snapshot = Snapshot::copy(root, destination, cancel)?;
    let temp = snapshot.temp.path();
    let mut source = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(temp.join("library.sqlite"))
            .pragma("trusted_schema", "OFF")
            .pragma("query_only", "ON"),
    )
    .await?;
    let integrity: String = sqlx::query_scalar("PRAGMA quick_check(1)")
        .fetch_one(&mut source)
        .await?;
    ensure!(integrity == "ok", "Damaged database");
    let rows = sqlx::query(
        "SELECT id,token,name,width,height,depth,revision,checksum,updated FROM builds ORDER BY id",
    )
    .fetch_all(&mut source)
    .await?;
    let mut summary = Summary::default();
    let mut pending = Vec::new();
    let mut transaction = library.pool.begin().await.context(STORAGE)?;
    for row in rows {
        check(cancel)?;
        let record = Record::read(&row)?;
        let saved = record.saved;
        for key in [&saved.id, &saved.token] {
            ensure!(
                key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid build identity"
            );
        }
        ensure!(
            title(&saved.name) == Ok(saved.name.as_str()),
            "Invalid build title"
        );
        let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM builds WHERE id=?)")
            .bind(&saved.id)
            .fetch_one(&mut *transaction)
            .await
            .context(STORAGE)?;
        if exists {
            summary.kept += 1;
            continue;
        }
        let path = format::path(&root.join("blueprints"), &record.revision)?;
        let file =
            stage(&path, temp, format::LIMIT as u64, cancel)?.context("Missing blueprint")?;
        format::load(file.path(), record.checksum, &saved)?;
        let updated: i64 = row.try_get("updated")?;
        // load just one bounded thumbnail at a time
        let png: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT CASE WHEN length(thumbnail)<=1048576 THEN thumbnail END FROM builds WHERE id=?",
        )
        .bind(&saved.id)
        .fetch_one(&mut source)
        .await?;
        let revision = Uuid::new_v4().simple().to_string();
        let [w, h, d] = saved.size;
        sqlx::query("INSERT INTO builds(id,token,name,width,height,depth,revision,checksum,updated,thumbnail)
               VALUES(?,?,?,?,?,?,?,?,?,?)")
            .bind(&saved.id).bind(&saved.token).bind(&saved.name)
            .bind(w).bind(h).bind(d).bind(&revision).bind(record.checksum)
            .bind(updated).bind(png.and_then(super::cards::imported_picture)).execute(&mut *transaction).await.context(STORAGE)?;
        pending.push(Pending {
            temp: file,
            path: library.dir.join(format!("{revision}.mcbp")),
        });
        summary.added += 1;
    }
    source.close().await?;
    pending.extend(caches(root, destination, temp, &mut summary, cancel)?);
    snapshot.verify()?;
    check(cancel)?;
    publish(pending, cancel).context(STORAGE)?;
    // a failed commit may leave unreferenced files, never a row pointing at a partial copy
    if let Err(error) = transaction.commit().await {
        // the next launch checks which rows committed before removing any files
        let _ = snapshot.temp.keep();
        return Err(error).context(STORAGE);
    }
    Ok(summary)
}

#[cfg(test)]
mod tests;
