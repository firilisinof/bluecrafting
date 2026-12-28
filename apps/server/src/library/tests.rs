use super::*;
use blueprint::{Bounds, Class, Decoration, State};
use tempfile::tempdir;

pub(super) fn sample() -> Draft {
    let bounds = Bounds::from_corners([-2, -1], [3, 2], -2, 1);
    let palette = ["air", "stone_brick_stairs", "dirt"].map(|id| State {
        name: format!("minecraft:{id}"),
        properties: if id.ends_with("stairs") {
            [
                ("facing".into(), "west".into()),
                ("half".into(), "top".into()),
                ("waterlogged".into(), "true".into()),
            ]
            .into()
        } else {
            Default::default()
        },
    });
    let mut sections = vec![];
    for i in 0..bounds.sections().volume() {
        let section = bounds.section(i);
        sections.push(
            (0..section.volume())
                .map(|key| match section.point(key) {
                    [-1, 0, 1] => 1,
                    [-2, -2, -1] | [2, 0, 2] => 2,
                    _ => 0,
                })
                .collect(),
        )
    }
    let volume = Volume {
        bounds,
        palette: palette.into(),
        sections,
        decorations: vec![Decoration {
            kind: "minecraft:item_frame".into(),
            id: "unique".into(),
            anchor: [3, 1, 1],
            position: [3.421234567890123, 1.51, 1.96875],
            rotation: [-90.1, 0.],
            details: [("Item".into(), r#"{"id":"minecraft:diamond"}"#.into())].into(),
        }],
    };
    volume.validate().unwrap();
    let mut selection = Selection::new(&volume);
    selection.set_suggestion(0, Class::Construction, false);
    selection.set_override(0, Some(false));
    selection.set_suggestion(bounds.offset([-1, 0, 1]), Class::Uncertain, false);
    selection.set_suggestion(bounds.offset([2, 0, 2]), Class::Terrain, false);
    selection.set_override(bounds.offset([2, 0, 2]), Some(true));
    Draft {
        version: blueprint::JavaVersion::V1_21,
        volume: Arc::new(volume),
        selection: Arc::new(selection),
        source: "Harbor".into(),
    }
}

#[tokio::test]
async fn stable_identity_round_trip_and_stale_editor() {
    let dir = tempdir().unwrap();
    let pool = crate::open_database(dir.path()).await.unwrap();
    let library = Library::new(pool.clone(), dir.path());
    let before = sample();
    let first = library
        .save(before.clone(), " Quay ", None, None)
        .await
        .unwrap();
    assert_eq!(first.name, "Quay");
    assert_eq!(first.size, [5, 2, 2]);
    pool.close().await;
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let (meta, mut draft) = library.open(&first.id).await.unwrap();
    assert_eq!(meta, first);
    assert_eq!(before, draft);
    Arc::make_mut(&mut draft.selection).set_override(0, Some(true));
    let second = library
        .save(draft.clone(), "Harbor", Some(&first), None)
        .await
        .unwrap();
    assert_eq!(first.id, second.id);
    assert_ne!(first.token, second.token);
    assert_eq!(second.size, [6, 4, 4]);
    assert_eq!(
        library
            .save(before, "Old", Some(&first), None)
            .await
            .unwrap_err(),
        STALE
    );
    assert_eq!(library.open(&first.id).await.unwrap(), (second, draft));
    assert!(!format::path(&library.dir, &first.token).unwrap().exists());
}

#[tokio::test]
async fn failed_sql_publication_keeps_last_good_file() {
    let dir = tempdir().unwrap();
    let pool = crate::open_database(dir.path()).await.unwrap();
    let library = Library::new(pool.clone(), dir.path());
    let first = library.save(sample(), "Steps", None, None).await.unwrap();
    sqlx::query("CREATE TRIGGER stop_save BEFORE UPDATE ON builds BEGIN SELECT RAISE(FAIL,'simulate interruption'); END")
        .execute(&pool).await.unwrap();
    assert_eq!(
        library
            .save(sample(), "Lost", Some(&first), None)
            .await
            .unwrap_err(),
        SAVE_DB
    );
    assert_eq!(
        library
            .rename(&first.id, &first.token, "Lost")
            .await
            .unwrap_err(),
        RENAME
    );
    sqlx::query("CREATE TRIGGER stop_delete BEFORE DELETE ON builds BEGIN SELECT RAISE(FAIL,'simulate interruption'); END")
        .execute(&pool).await.unwrap();
    assert_eq!(
        library.delete(&first.id, &first.token).await.unwrap_err(),
        DELETE
    );
    pool.close().await;
    // a failed lookup before publication must also preserve the draft
    assert_eq!(
        library
            .save(sample(), "Lost", Some(&first), None)
            .await
            .unwrap_err(),
        SAVE_DB
    );
    assert_eq!(
        library.delete(&first.id, &first.token).await.unwrap_err(),
        DELETE
    );
    assert_eq!(library.open(&first.id).await.unwrap_err(), BUSY);
    for (_, message) in [SAVE_DB, RENAME, DELETE, WRITE, BUSY] {
        assert!(message.contains("try again") || message.contains("Try again"));
        assert!(!message.to_lowercase().contains("restart"));
    }
    let again = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    assert_eq!(again.open(&first.id).await.unwrap(), (first, sample()));
}

#[tokio::test]
async fn corrupted_revisions_never_replace_a_good_build() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let first = library
        .save(sample(), "Original", None, None)
        .await
        .unwrap();
    let file = format::path(&library.dir, &first.token).unwrap();
    let bytes = fs::read(&file).unwrap();
    for change in 0..4 {
        let saved = library.save(sample(), "Copy", None, None).await.unwrap();
        let other = format::path(&library.dir, &saved.token).unwrap();
        let mut bad = fs::read(&other).unwrap();
        match change {
            0 => bad.truncate(bad.len() - 1),
            1 => bad[4] = 2,
            2 => bad[21] ^= 1,
            _ => bad = bytes.clone(),
        }
        fs::write(other, bad).unwrap();
        let error = library.open(&saved.id).await.unwrap_err();
        assert_eq!(
            error.1,
            if change == 1 {
                format::UNSUPPORTED
            } else {
                DAMAGED.1
            }
        );
        assert_eq!(
            library.open(&first.id).await.unwrap(),
            (first.clone(), sample())
        );
    }
    assert!(format::path(&library.dir, "../library.sqlite").is_err());
    assert_eq!(fs::read(file).unwrap(), bytes);
}

#[tokio::test]
async fn decompression_checks_the_declared_size_and_consumes_one_stream() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let saved = library.save(sample(), "Pier", None, None).await.unwrap();
    let file = format::path(&library.dir, &saved.token).unwrap();
    let mut bytes = fs::read(&file).unwrap();
    let size = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    // recompute checksums so these cases reach the size and stream checks
    for declared in [0, size - 1, size + 1, u32::MAX] {
        bytes[8..12].copy_from_slice(&declared.to_le_bytes());
        fs::write(&file, &bytes).unwrap();
        assert!(format::load(&file, crc32fast::hash(&bytes), &saved).is_err());
    }
    bytes[8..12].copy_from_slice(&size.to_le_bytes());
    bytes.push(0);
    let crc = crc32fast::hash(&bytes[16..]);
    bytes[12..16].copy_from_slice(&crc.to_le_bytes());
    fs::write(&file, &bytes).unwrap();
    assert!(format::load(&file, crc32fast::hash(&bytes), &saved).is_err());
}

#[tokio::test]
async fn reject_empty_builds_and_invalid_titles() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let mut draft = sample();
    for title in ["", "  ", "First\nSecond", &"a".repeat(101)] {
        assert!(
            library
                .save(draft.clone(), title, None, None)
                .await
                .is_err()
        );
    }
    for key in [
        draft.volume.bounds.offset([-1, 0, 1]),
        draft.volume.bounds.offset([2, 0, 2]),
        draft.volume.decoration_key(0),
    ] {
        Arc::make_mut(&mut draft.selection).set_override(key, Some(false));
    }
    assert_eq!(
        library
            .save(draft, "Empty", None, None)
            .await
            .unwrap_err()
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn each_card_has_its_own_warning_and_thumbnail() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    assert!(library.cards().await.unwrap().is_empty());
    let [w, h] = blueprint::THUMBNAIL;
    let image = STANDARD.encode(vec![255u8; (w * h * 4) as usize]);
    let first = library
        .save(sample(), "East", None, Some(image))
        .await
        .unwrap();
    let bad = library.save(sample(), "West", None, None).await.unwrap();
    let path = format::path(&library.dir, &bad.token).unwrap();
    fs::write(&path, "broken").unwrap();
    let cards = library.cards().await.unwrap();
    assert_eq!(cards.len(), 2);
    assert!(
        cards
            .iter()
            .any(|c| c.saved == first && c.thumbnail && c.warning.is_none())
    );
    assert!(
        cards
            .iter()
            .any(|c| c.saved == bad && !c.thumbnail && c.warning.is_some())
    );
    fs::remove_file(path).unwrap();
    assert!(
        library
            .cards()
            .await
            .unwrap()
            .iter()
            .any(|c| c.saved == bad && c.warning.is_some())
    );
    assert!(
        library
            .save(
                sample(),
                "Broken image",
                Some(&first),
                Some("invalid".to_owned())
            )
            .await
            .is_err()
    );
    assert_eq!(library.open(&first.id).await.unwrap().0, first);
}

#[tokio::test]
async fn renames_preserve_files_and_deletion_requires_the_current_token() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let saved = library
        .save(sample(), "The Quay", None, None)
        .await
        .unwrap();
    let file = format::path(&library.dir, &saved.token).unwrap();
    let before = fs::read(&file).unwrap();
    assert!(
        library
            .rename(&saved.id, &saved.token, "   ")
            .await
            .is_err()
    );
    let renamed = library
        .rename(&saved.id, &saved.token, "  East Quay  ")
        .await
        .unwrap();
    assert_ne!(saved.token, renamed.token);
    assert_eq!(renamed.name, "East Quay");
    assert_eq!(renamed.size, saved.size);
    assert_eq!(
        library
            .rename(&saved.id, &saved.token, "Stale")
            .await
            .unwrap_err(),
        STALE
    );
    assert_eq!(
        library.delete(&saved.id, &saved.token).await.unwrap_err(),
        STALE
    );
    assert_eq!(
        library
            .save(sample(), "Old", Some(&saved), None)
            .await
            .unwrap_err(),
        STALE
    );
    assert_eq!(
        library.open(&saved.id).await.unwrap(),
        (renamed.clone(), sample())
    );
    assert_eq!(fs::read(&file).unwrap(), before);
    library.delete(&renamed.id, &renamed.token).await.unwrap();
    assert!(!file.exists());
    assert!(library.cards().await.unwrap().is_empty());
    assert_eq!(library.open(&saved.id).await.unwrap_err(), STALE);
    assert_eq!(
        library
            .save(sample(), "Deleted", Some(&renamed), None)
            .await
            .unwrap_err(),
        STALE
    );
}

#[tokio::test]
async fn saving_and_listing_simultaneously_never_report_damage() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    let first = library.save(sample(), "Pier", None, None).await.unwrap();
    let write = async {
        let mut current = first.clone();
        for i in 0..18 {
            current = library
                .save(sample(), &format!("Pier {i}"), Some(&current), None)
                .await
                .unwrap();
        }
    };
    let read = async {
        for _ in 0..32 {
            let cards = library.cards().await.unwrap();
            assert_eq!(cards.len(), 1);
            assert!(cards[0].warning.is_none());
            assert_eq!(library.open(&first.id).await.unwrap().1, sample());
        }
    };
    tokio::join!(write, read);
    assert_eq!(fs::read_dir(&library.dir).unwrap().count(), 1);
}

#[tokio::test]
async fn saving_and_reopening_preserves_each_game_version() {
    let dir = tempdir().unwrap();
    let library = Library::new(crate::open_database(dir.path()).await.unwrap(), dir.path());
    for version in blueprint::JavaVersion::RELEASES {
        let mut draft = sample();
        draft.version = version;
        let saved = library
            .save(draft.clone(), "Dock", None, None)
            .await
            .unwrap();
        assert_eq!(library.open(&saved.id).await.unwrap(), (saved, draft));
    }
}

#[tokio::test]
async fn format_load_rejects_mismatched_id_and_size() {
    let dir = tempdir().unwrap();
    let draft = sample();
    let size = draft
        .selection
        .occupied(&draft.volume)
        .unwrap()
        .bounds
        .size();
    let saved = Saved {
        id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        token: "0123456789abcdef0123456789abcdef".into(),
        name: "Pier".into(),
        size,
    };
    let checksum = format::write(dir.path(), &draft, &saved).unwrap();
    let file = format::path(dir.path(), &saved.token).unwrap();
    assert!(format::load(&file, checksum, &saved).is_ok());

    let wrong_id = Saved {
        id: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
        ..saved.clone()
    };
    assert!(format::load(&file, checksum, &wrong_id).is_err());

    let wrong_size = Saved {
        size: [size[0] + 1, size[1], size[2]],
        ..saved
    };
    assert!(format::load(&file, checksum, &wrong_size).is_err());
}

#[tokio::test]
async fn concurrent_saves_with_same_token_commit_at_most_once() {
    let dir = tempdir().unwrap();
    let pool = crate::open_database(dir.path()).await.unwrap();
    let lib_a = Library::new(pool.clone(), dir.path());
    let lib_b = Library::new(pool, dir.path());
    let mut current = lib_a.save(sample(), "Race", None, None).await.unwrap();

    // race two independent Library handles sharing the same database and token
    for round in 0..16 {
        let prev = current.clone();
        let name_a = format!("A {round}");
        let name_b = format!("B {round}");
        let (a, b) = tokio::join!(
            lib_a.save(sample(), &name_a, Some(&prev), None),
            lib_b.save(sample(), &name_b, Some(&prev), None),
        );
        match (a, b) {
            (Ok(won), Err(err)) | (Err(err), Ok(won)) => {
                assert_eq!(err, STALE);
                current = won;
            }
            (Ok(_), Ok(_)) => panic!("both concurrent saves committed on round {round}"),
            (Err(ea), Err(eb)) => panic!("both concurrent saves failed: {ea:?} {eb:?}"),
        }
        assert_eq!(lib_a.open(&current.id).await.unwrap().0, current);
    }
}
