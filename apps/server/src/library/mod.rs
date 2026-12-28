mod cards;
mod format;
mod import;
pub(crate) use cards::routes;
pub(crate) use import::{imports, recover_imports};

use axum::http::StatusCode;
use blueprint::{Saved, Selection, Volume, title};
use sqlx::{Row, SqlitePool, sqlite::SqliteRow};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::{
    sync::{Mutex, RwLock},
    task::spawn_blocking,
};
use uuid::Uuid;

pub type Error = (StatusCode, &'static str);
pub type Reply<T> = Result<T, Error>;
pub const STALE: Error = (StatusCode::CONFLICT, blueprint::STALE_BUILD);
const DAMAGED: Error = (
    StatusCode::UNPROCESSABLE_ENTITY,
    "Cannot read this blueprint. Check its file or restore a backup.",
);
const WRITE: Error = (
    StatusCode::INSUFFICIENT_STORAGE,
    "Could not save this build. Check disk space and permissions, then try again.",
);
const SAVE_DB: Error = (
    StatusCode::SERVICE_UNAVAILABLE,
    "Could not save this build. Keep this page open. Check disk space and try again.",
);
const RENAME: Error = (
    StatusCode::SERVICE_UNAVAILABLE,
    "Could not rename this build. Try again.",
);
const DELETE: Error = (
    StatusCode::SERVICE_UNAVAILABLE,
    "Could not delete this build. Try again.",
);
const BUSY: Error = (
    StatusCode::SERVICE_UNAVAILABLE,
    "Cannot open the library. Try again.",
);

pub async fn init(pool: &SqlitePool) -> anyhow::Result<()> {
    sqlx::query(include_str!("schema.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Clone)]
pub struct Library {
    pool: SqlitePool,
    dir: PathBuf,
    writes: Arc<Mutex<()>>,
    import: import::ActiveImport,
    // pin immutable files from metadata lookup through the last read
    revisions: Arc<RwLock<()>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub version: blueprint::JavaVersion,
    pub source: String,
    pub volume: Arc<Volume>,
    pub selection: Arc<Selection>,
}

struct Record {
    saved: Saved,
    revision: String,
    checksum: u32,
}

impl Record {
    fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            saved: Saved {
                id: row.try_get("id")?,
                token: row.try_get("token")?,
                name: row.try_get("name")?,
                size: [
                    row.try_get("width")?,
                    row.try_get("height")?,
                    row.try_get("depth")?,
                ],
            },
            revision: row.try_get("revision")?,
            checksum: row.try_get("checksum")?,
        })
    }
}

fn db_error(action: Error) -> impl FnOnce(sqlx::Error) -> Error {
    move |err| {
        // extended SQLite result codes keep the primary code in the low byte
        let code = err
            .as_database_error()
            .and_then(|db| db.code())
            .and_then(|code| code.parse::<u32>().ok())
            .map(|code| code & 0xff);
        eprintln!(
            "{}",
            serde_json::json!({"event":"library_error","action":action.1,"error":err.to_string()})
        );
        if action == SAVE_DB && matches!(code, Some(5 | 6)) {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                "The library is busy. Keep this page open and try saving again.",
            );
        }
        action
    }
}

impl Library {
    pub fn new(pool: SqlitePool, dir: &Path) -> Self {
        Self {
            pool,
            dir: dir.join("blueprints"),
            writes: Arc::default(),
            import: import::ActiveImport::default(),
            revisions: Arc::default(),
        }
    }

    async fn record(&self, id: &str, action: Error) -> Reply<Record> {
        let row = sqlx::query(
            "SELECT id,token,name,width,height,depth,revision,checksum FROM builds WHERE id=?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error(action))?
        .ok_or(STALE)?;
        Record::read(&row).map_err(db_error(action))
    }

    pub async fn open(&self, id: &str) -> Reply<(Saved, Draft)> {
        let permit = crate::worlds::WORKERS.acquire().await.map_err(|_| BUSY)?;
        let _read = self.revisions.read().await;
        let record = self.record(id, BUSY).await?;
        let dir = self.dir.clone();
        spawn_blocking(move || {
            let _permit = permit;
            let file = format::path(&dir, &record.revision).map_err(|_| DAMAGED)?;
            let build = format::load(&file, record.checksum, &record.saved).map_err(|e| {
                if e.to_string() == format::UNSUPPORTED {
                    (StatusCode::UNPROCESSABLE_ENTITY, format::UNSUPPORTED)
                } else {
                    DAMAGED
                }
            })?;
            Ok((record.saved, build))
        })
        .await
        .map_err(|_| DAMAGED)?
    }

    pub async fn save(
        &self,
        draft: Draft,
        name: &str,
        previous: Option<&Saved>,
        picture: Option<String>,
    ) -> Reply<Saved> {
        let name = title(name)
            .map_err(|e| (StatusCode::BAD_REQUEST, e))?
            .to_owned();
        let _lock = self.writes.lock().await;
        let old = if let Some(prev) = previous {
            let current = self.record(&prev.id, SAVE_DB).await?;
            if current.saved.token != prev.token {
                return Err(STALE);
            }
            Some(current.revision)
        } else {
            None
        };
        let id = previous
            .map(|s| s.id.clone())
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        let dir = self.dir.clone();
        let (saved, checksum, thumbnail) = spawn_blocking(move || {
            let thumbnail = picture.as_deref().map(cards::picture).transpose()?;
            let occupied = draft.selection.occupied(&draft.volume).ok_or((
                StatusCode::UNPROCESSABLE_ENTITY,
                "Add at least one block or decoration before saving.",
            ))?;
            let saved = Saved {
                id,
                token: Uuid::new_v4().simple().to_string(),
                name,
                size: occupied.bounds.size(),
            };
            let checksum = format::write(&dir, &draft, &saved).map_err(|err| {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"save_failed","error":format!("{err:#}")})
                );
                WRITE
            })?;
            Ok((saved, checksum, thumbnail))
        })
        .await
        .map_err(|_| WRITE)??;
        // one statement is the commit point. a stale editor cannot replace a newer snapshot
        let query = if previous.is_some() {
            "UPDATE builds SET token=?1,revision=?1,name=?2,width=?3,height=?4,depth=?5,checksum=?6,
                updated=CAST(unixepoch('subsec')*1000 AS INTEGER),thumbnail=?8 WHERE id=?7 AND token=?9"
        } else {
            "INSERT INTO builds(token,revision,name,width,height,depth,checksum,updated,id,thumbnail)
                VALUES(?1,?1,?2,?3,?4,?5,?6,CAST(unixepoch('subsec')*1000 AS INTEGER),?7,?8)"
        };
        let [w, h, d] = saved.size;
        let mut statement = sqlx::query(query)
            .bind(&saved.token)
            .bind(&saved.name)
            .bind(w)
            .bind(h)
            .bind(d)
            .bind(checksum)
            .bind(&saved.id)
            .bind(thumbnail);
        if let Some(prev) = previous {
            statement = statement.bind(&prev.token);
        }
        let result = statement
            .execute(&self.pool)
            .await
            .map_err(db_error(SAVE_DB))?;
        if result.rows_affected() != 1 {
            return Err(STALE);
        }
        if let Some(revision) = old {
            self.retire(revision).await;
        }
        Ok(saved)
    }

    pub async fn rename(&self, id: &str, token: &str, name: &str) -> Reply<Saved> {
        let name = title(name).map_err(|why| (StatusCode::BAD_REQUEST, why))?;
        let _lock = self.writes.lock().await;
        let next = Uuid::new_v4().simple().to_string();
        let row = sqlx::query(
            "UPDATE builds SET name=?, token=?, updated=CAST(unixepoch('subsec')*1000 AS INTEGER)
             WHERE id=? AND token=? RETURNING id,token,name,width,height,depth,revision,checksum",
        )
        .bind(name)
        .bind(next)
        .bind(id)
        .bind(token)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error(RENAME))?
        .ok_or(STALE)?;
        Ok(Record::read(&row).map_err(db_error(RENAME))?.saved)
    }

    pub(super) async fn delete(&self, id: &str, token: &str) -> Reply<()> {
        let _lock = self.writes.lock().await;
        let current = self.record(id, DELETE).await?;
        let deleted = sqlx::query("DELETE FROM builds WHERE id=? AND token=?")
            .bind(id)
            .bind(token)
            .execute(&self.pool)
            .await
            .map_err(db_error(DELETE))?;
        if deleted.rows_affected() != 1 {
            return Err(STALE);
        }
        self.retire(current.revision).await;
        Ok(())
    }

    async fn retire(&self, revision: String) {
        // writers may publish immediately, but cannot unlink a file a reader just looked up
        let _retire = self.revisions.write().await;
        let dir = self.dir.clone();
        let _ = spawn_blocking(move || {
            if let Ok(file) = format::path(&dir, &revision)
                && let Err(error) = fs::remove_file(file)
                && error.kind()!=std::io::ErrorKind::NotFound
            {
                eprintln!("{}",serde_json::json!({"event":"unused_revision","revision":revision,"error":error.to_string()}));
            }
        })
        .await;
    }
}

#[cfg(test)]
mod properties;
#[cfg(test)]
mod tests;
