use super::*;
use crate::{library::tests::sample, open_database, worlds::tests::write_synthetic_jar_clean};
use axum::body::to_bytes;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::io::{self, Write};
use tempfile::{TempDir, tempdir};

async fn new_library() -> (TempDir, Library) {
    let dir = tempdir().unwrap();
    let library = Library::new(open_database(dir.path()).await.unwrap(), dir.path());
    (dir, library)
}

fn tree(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    for entry in dir.read_dir().unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(tree(&path));
        } else {
            files.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    files
}

fn thumbnail() -> String {
    let [w, h] = blueprint::THUMBNAIL;
    let mut x = 1u32;
    let random: Vec<u8> = (0..w * h * 4)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect();
    STANDARD.encode(random)
}

#[tokio::test]
async fn copies_build_thumbnail_and_cache_once_without_changing_the_source() {
    let (source, old) = new_library().await;
    let (new, library) = new_library().await;
    let original = old
        .save(sample(), "Old", None, Some(thumbnail()))
        .await
        .unwrap();
    let renamed = old
        .rename(&original.id, &original.token, "Renamed")
        .await
        .unwrap();
    let current = library.save(sample(), "Current", None, None).await.unwrap();
    let cache = source.path().join("cache");
    fs::create_dir(&cache).unwrap();
    let name = cache_file(JavaVersion::V1_21);
    write_synthetic_jar_clean(&cache.join(&name), "1.21", 3953);
    fs::write(cache.join("junk"), b"unrelated").unwrap();
    fs::write(cache.join(cache_file(JavaVersion::RELEASES[1])), b"corrupt").unwrap();
    fs::write(source.path().join("secrets.txt"), b"unrelated").unwrap();
    let placeholder = source.path().join(crate::LOCK);
    File::create(&placeholder).unwrap();
    old.pool.close().await;
    let before = tree(source.path());
    let cancel = AtomicBool::new(false);
    let summary = merge(&library, source.path(), &cancel).await.unwrap();
    assert_eq!(
        summary,
        Summary {
            added: 1,
            invalid_caches: 1,
            kept: 0
        }
    );
    assert!(
        summary
            .message()
            .starts_with("Added 1 build. Some game files")
    );
    assert_eq!(
        library.open(&renamed.id).await.unwrap(),
        (renamed.clone(), sample())
    );
    assert_eq!(library.open(&current.id).await.unwrap().0, current);
    let cards = library.cards().await.unwrap();
    assert_eq!(cards.len(), 2);
    assert!(
        cards
            .iter()
            .any(|c| c.saved == renamed && c.thumbnail && c.warning.is_none())
    );
    assert_eq!(
        fs::read(new.path().join("cache").join(&name)).unwrap(),
        fs::read(cache.join(name)).unwrap()
    );
    assert_eq!(new.path().join("cache").read_dir().unwrap().count(), 1);
    assert!(!new.path().join("secrets.txt").exists());
    let edited = library
        .rename(&renamed.id, &renamed.token, "Newer name")
        .await
        .unwrap();
    let repeated = merge(&library, source.path(), &cancel).await.unwrap();
    assert_eq!(
        repeated,
        Summary {
            kept: 1,
            invalid_caches: 1,
            ..Default::default()
        }
    );
    assert!(
        repeated
            .message()
            .contains("Kept 1 existing build unchanged.")
    );
    assert_eq!(library.open(&edited.id).await.unwrap().0, edited);
    assert_eq!(library.cards().await.unwrap().len(), 2);
    assert_eq!(library.dir.read_dir().unwrap().count(), 2);
    assert_eq!(tree(source.path()), before);
}

#[cfg(unix)]
#[tokio::test]
async fn refuse_a_live_legacy_server_then_recover_its_uncheckpointed_wal() {
    use std::{
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    const ENV: &str = "BLUECRAFTING_TEST_WAL_CHILD";
    if let Some(dir) = std::env::var_os(ENV) {
        let dir = PathBuf::from(dir);
        let library = Library::new(open_database(&dir).await.unwrap(), &dir);
        library
            .save(sample(), "Committed to WAL", None, None)
            .await
            .unwrap();
        fs::write(dir.join("ready"), b"ready").unwrap();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        return;
    }
    let source = tempdir().unwrap();
    let (_new, library) = new_library().await;
    let mut child=Command::new(std::env::current_exe().unwrap())
        .args(["--exact","library::import::tests::refuse_a_live_legacy_server_then_recover_its_uncheckpointed_wal"])
        .env(ENV,source.path())
        .stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
    let start = Instant::now();
    while !source.path().join("ready").exists() {
        assert!(child.try_wait().unwrap().is_none() && start.elapsed() < Duration::from_secs(30));
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let cancel = AtomicBool::new(false);
    let result = merge(&library, source.path(), &cancel).await;
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(result.unwrap_err().to_string(), IN_USE);
    assert!(
        source
            .path()
            .join("library.sqlite-wal")
            .metadata()
            .unwrap()
            .len()
            > 32
    );
    let before = tree(source.path());
    assert_eq!(
        merge(&library, source.path(), &cancel).await.unwrap().added,
        1
    );
    assert_eq!(
        library.cards().await.unwrap()[0].saved.name,
        "Committed to WAL"
    );
    assert_eq!(tree(source.path()), before);
}

#[tokio::test]
async fn corrupt_partial_or_cancelled_import_does_not_replace_a_build() {
    let (source, old) = new_library().await;
    let (new, library) = new_library().await;
    let original = library.save(sample(), "Keep", None, None).await.unwrap();
    let a = old.save(sample(), "First", None, None).await.unwrap();
    let b = old.save(sample(), "Second", None, None).await.unwrap();
    old.pool.close().await;
    let cancel = AtomicBool::new(false);
    let lock = File::create(source.path().join(crate::LOCK)).unwrap();
    lock.lock().unwrap();
    let error = merge(&library, source.path(), &cancel).await.unwrap_err();
    assert_eq!(failure(error).status(), StatusCode::CONFLICT);
    drop(lock);
    assert!(merge(&library, new.path(), &cancel).await.is_err());
    cancel.store(true, Ordering::Relaxed);
    assert!(merge(&library, source.path(), &cancel).await.is_err());
    cancel.store(false, Ordering::Relaxed);
    let bad = if a.id > b.id { a } else { b };
    fs::write(format::path(&old.dir, &bad.token).unwrap(), b"MCBP").unwrap();
    let before = tree(source.path());
    let error = merge(&library, source.path(), &cancel).await.unwrap_err();
    assert_eq!(failure(error).status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(tree(source.path()), before);
    assert_eq!(library.open(&original.id).await.unwrap().0, original);
    assert_eq!(library.cards().await.unwrap().len(), 1);
    assert_eq!(library.dir.read_dir().unwrap().count(), 1);
    let snapshot = Snapshot::copy(source.path(), new.path(), &cancel).unwrap();
    fs::write(source.path().join("library.sqlite-journal"), b"journal").unwrap();
    assert_eq!(snapshot.verify().unwrap_err().to_string(), IN_USE);
    assert!(Snapshot::copy(source.path(), new.path(), &cancel).is_err());
}

#[tokio::test]
async fn sqlite_full_rolls_back_every_row_and_all_staged_files() {
    let (source, old) = new_library().await;
    old.save(sample(), "First", None, Some(thumbnail()))
        .await
        .unwrap();
    old.pool.close().await;
    let (new, initial) = new_library().await;
    let existing = initial.save(sample(), "Keep", None, None).await.unwrap();
    initial.pool.close().await;
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::new().filename(new.path().join("library.sqlite")))
        .await
        .unwrap();
    sqlx::query("PRAGMA max_page_count=1")
        .execute(&pool)
        .await
        .unwrap();
    let library = Library::new(pool, new.path());
    let before = tree(source.path());
    let error = merge(&library, source.path(), &AtomicBool::new(false))
        .await
        .unwrap_err();
    assert!(format!("{error:#}").contains("full"));
    assert_eq!(failure(error).status(), StatusCode::INSUFFICIENT_STORAGE);
    assert_eq!(tree(source.path()), before);
    assert_eq!(library.cards().await.unwrap().len(), 1);
    assert_eq!(library.open(&existing.id).await.unwrap().0, existing);
    assert_eq!(library.dir.read_dir().unwrap().count(), 1);
}

#[test]
fn short_reads_and_interrupted_publication_are_reversible() {
    let cancel = AtomicBool::new(false);
    assert!(snapshot::transfer(&b"x"[..], io::sink(), 2, &cancel).is_err());
    assert!(snapshot::transfer(&b"xy"[..], io::sink(), 1, &cancel).is_err());
    struct Full;
    impl Write for Full {
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::StorageFull.into())
        }
    }
    let error = snapshot::transfer(&b"data"[..], Full, 4, &cancel).unwrap_err();
    assert_eq!(failure(error).status(), StatusCode::INSUFFICIENT_STORAGE);
    let tmp = tempdir().unwrap();
    let first = tmp.path().join("first");
    let existing = tmp.path().join("existing");
    fs::write(&existing, b"keep").unwrap();
    let files = [&first, &existing].map(|path| Pending {
        path: path.to_path_buf(),
        temp: NamedTempFile::new_in(tmp.path()).unwrap(),
    });
    assert!(publish(files.into(), &cancel).is_err());
    assert!(!first.exists());
    assert_eq!(fs::read(existing).unwrap(), b"keep");
}

#[cfg(unix)]
#[tokio::test]
async fn links_cannot_substitute_an_unrelated_folder_or_file() {
    use std::os::unix::fs::symlink;
    let (new, library) = new_library().await;
    let other = tempdir().unwrap();
    let source = other.path();
    symlink(
        new.path().join("library.sqlite"),
        source.join("library.sqlite"),
    )
    .unwrap();
    symlink(new.path(), source.join("cache")).unwrap();
    assert!(
        merge(&library, source, &AtomicBool::new(false))
            .await
            .is_err()
    );
    assert!(folder(&source.join("cache")).is_err());
}

#[tokio::test]
async fn only_the_matching_request_can_cancel_a_copy() {
    let flag = Arc::new(AtomicBool::new(false));
    let (new, library) = new_library().await;
    *library.import.active.lock().unwrap() = (19, Arc::downgrade(&flag));
    let game = Game::new(new.path());
    let submit = || {
        start(
            State(|_, _| Ok(None)),
            Route(22),
            Extension(library.clone()),
            Extension(game.clone()),
        )
    };
    assert_eq!(submit().await.status(), StatusCode::CONFLICT);
    assert_eq!(
        cancel(Extension(library.clone()), Route(12)).await,
        StatusCode::NO_CONTENT
    );
    assert!(!flag.load(Ordering::Relaxed));
    assert_eq!(
        cancel(Extension(library.clone()), Route(19)).await,
        StatusCode::NO_CONTENT
    );
    assert!(flag.load(Ordering::Relaxed));
    drop(flag);
    let cancelled = submit().await;
    assert_eq!(cancelled.status(), StatusCode::NO_CONTENT);
    assert!(to_bytes(cancelled.into_body(), 1).await.unwrap().is_empty());
}

#[tokio::test]
async fn reopening_during_a_copy_shows_the_build_and_cache_and_allows_a_retry() {
    use axum::{body::Body, http::Request};
    use std::{sync::OnceLock, time::Duration};
    use tokio::{sync::Notify, time::timeout};
    use tower::ServiceExt;

    static SOURCE: OnceLock<PathBuf> = OnceLock::new();
    static CHOSEN: Notify = Notify::const_new();
    let (source, old) = new_library().await;
    old.save(sample(), "Harbor", None, None).await.unwrap();
    old.pool.close().await;
    let cache = source.path().join("cache");
    fs::create_dir(&cache).unwrap();
    let version = JavaVersion::V1_21;
    write_synthetic_jar_clean(&cache.join(cache_file(version)), "1.21", 3953);
    SOURCE.set(source.path().to_owned()).unwrap();

    let (dest, library) = new_library().await;
    let game = Game::new(dest.path());
    assert!(matches!(
        game.data(version).await,
        Err(StatusCode::CONFLICT)
    ));
    let submit = |id| {
        start(
            State(|_, _| {
                CHOSEN.notify_waiters();
                Ok(SOURCE.get().cloned())
            }),
            Route(id),
            Extension(library.clone()),
            Extension(game.clone()),
        )
    };

    let list = || async {
        let request = Request::get("/api/builds").body(Body::empty()).unwrap();
        crate::library::routes()
            .layer(Extension(library.clone()))
            .oneshot(request)
            .await
            .unwrap()
    };
    for id in [1, 2] {
        // the second attempt fails and must leave the previous cards available
        if id == 2 {
            fs::write(source.path().join("library.sqlite"), b"broken").unwrap();
        }
        // hold the copy after the player has chosen a folder, then lose the HTTP request
        let writer = library.writes.lock().await;
        let chosen = CHOSEN.notified();
        let request = tokio::spawn(submit(id));
        timeout(Duration::from_secs(5), chosen).await.unwrap();
        request.abort();
        assert!(request.await.unwrap_err().is_cancelled());
        assert_eq!(list().await.status(), StatusCode::ACCEPTED);
        drop(writer);
        timeout(Duration::from_secs(5), async {
            while library.import.running() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        let ready = list().await;
        assert_eq!(ready.status(), StatusCode::OK);
        let body = to_bytes(ready.into_body(), 8192).await.unwrap();
        let cards: Vec<blueprint::Card> = serde_json::from_slice(&body).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].saved.name, "Harbor");
        assert!(game.data(version).await.is_ok());
        let retry = submit(id).await;
        if id == 1 {
            assert_eq!(retry.status(), StatusCode::OK);
            let report = to_bytes(retry.into_body(), 128).await.unwrap();
            assert_eq!(
                &report[..],
                b"Added 0 builds. Kept 1 existing build unchanged."
            );
        } else {
            assert_eq!(retry.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    }
}

#[tokio::test]
async fn the_desktop_route_offers_the_chooser_and_refreshes_missing_game_data() {
    use crate::{ASSETS, Access, app, worlds::Inputs};
    use axum::{
        body::Body,
        http::{Request, header},
    };
    use std::sync::OnceLock;
    use tower::ServiceExt;
    static SOURCE: OnceLock<PathBuf> = OnceLock::new();
    let (source, old) = new_library().await;
    old.save(sample(), "Test", None, None).await.unwrap();
    old.pool.close().await;
    let cache = source.path().join("cache");
    fs::create_dir(&cache).unwrap();
    write_synthetic_jar_clean(&cache.join(cache_file(JavaVersion::V1_21)), "1.21", 3953);
    SOURCE.set(source.path().to_owned()).unwrap();
    let (dest, library) = new_library().await;
    for name in ASSETS {
        fs::write(dest.path().join(name), "test").unwrap();
    }
    let access = Access::new(11718, true);
    let picker = |kind: Input, _: &AtomicBool| {
        assert!(matches!(kind, Input::Library));
        Ok(SOURCE.get().cloned())
    };
    let router = app(
        library.pool.clone(),
        dest.path(),
        dest.path(),
        Inputs {
            picker: Some(picker),
            ..Default::default()
        },
        access.clone(),
    )
    .unwrap();
    for (method, path, text) in [
        ("GET", "/", "data-desktop"),
        ("GET", "/api/java/3953/game", "Missing"),
        ("POST", "/api/library/import/1", "Added 1 build."),
        ("GET", "/api/java/3953/game", "Ready"),
        ("GET", "/api/builds", "Test"),
        (
            "POST",
            "/api/library/import/2",
            "Added 0 builds. Kept 1 existing build unchanged.",
        ),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, &access.host)
            .header(header::USER_AGENT, access.agent.as_ref().unwrap())
            .header(header::ORIGIN, format!("http://{}", access.host))
            .body(Body::empty())
            .unwrap();
        let reply = router.clone().oneshot(request).await.unwrap();
        assert_eq!(reply.status(), StatusCode::OK);
        let body = to_bytes(reply.into_body(), 8192).await.unwrap();
        assert!(std::str::from_utf8(&body).unwrap().contains(text), "{path}");
    }
    let browser = app(
        library.pool.clone(),
        dest.path(),
        dest.path(),
        Inputs::default(),
        Access::development(),
    )
    .unwrap();
    let req = Request::post("/api/library/import/3")
        .header(header::HOST, "127.0.0.1:4317")
        .header(header::ORIGIN, "http://127.0.0.1:4317")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        browser.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_bad_thumbnail_is_optional_and_other_files_are_ignored() {
    let (source, old) = new_library().await;
    let (_new, library) = new_library().await;
    let build = old
        .save(sample(), "Damaged picture", None, None)
        .await
        .unwrap();
    sqlx::query("UPDATE builds SET thumbnail=X'4231'")
        .execute(&old.pool)
        .await
        .unwrap();
    old.pool.close().await;
    let summary = merge(&library, source.path(), &AtomicBool::new(false))
        .await
        .unwrap();
    assert_eq!(summary.message(), "Added 1 build.");
    let cards = library.cards().await.unwrap();
    assert!(!cards[0].thumbnail);
    assert_eq!(library.open(&build.id).await.unwrap().1, sample());
}

#[cfg(unix)]
#[tokio::test]
async fn restart_only_reclaims_unreferenced_files_from_our_interrupted_copy() {
    let (dir, library) = new_library().await;
    let saved = library.save(sample(), "Keep", None, None).await.unwrap();
    let live = format::path(&library.dir, &saved.token).unwrap();
    let workspace = recovery::workspace(dir.path()).unwrap().keep();
    fs::hard_link(&live, workspace.join(live.file_name().unwrap())).unwrap();
    let orphan = library
        .dir
        .join(format!("{}.mcbp", Uuid::new_v4().simple()));
    let file = NamedTempFile::new_in(&workspace).unwrap();
    recovery::remember(&file, &orphan).unwrap();
    file.persist_noclobber(&orphan).unwrap();
    let different = library
        .dir
        .join(format!("{}.mcbp", Uuid::new_v4().simple()));
    fs::write(&different, b"another file").unwrap();
    fs::write(workspace.join(different.file_name().unwrap()), b"old").unwrap();
    let unrelated = dir
        .path()
        .join(format!(".bluecrafting-import-{}", "y".repeat(24)));
    fs::create_dir(&unrelated).unwrap();
    fs::write(unrelated.join("notes"), "keep").unwrap();
    let link = dir
        .path()
        .join(format!(".bluecrafting-import-{}", "x".repeat(24)));
    std::os::unix::fs::symlink(&unrelated, &link).unwrap();
    recover_imports(dir.path(), &library.pool).await.unwrap();
    assert!(!workspace.exists());
    assert!(!orphan.exists());
    assert!(unrelated.is_dir() && link.is_symlink());
    assert_eq!(fs::read(unrelated.join("notes")).unwrap(), b"keep");
    assert_eq!(fs::read(&different).unwrap(), b"another file");
    assert_eq!(library.open(&saved.id).await.unwrap().0, saved);
    recover_imports(dir.path(), &library.pool).await.unwrap();
}
