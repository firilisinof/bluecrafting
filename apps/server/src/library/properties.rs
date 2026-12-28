use std::{
    collections::BTreeMap,
    fs,
    sync::{Arc, OnceLock},
};

use blueprint::{Bounds, Class, Decoration, JavaVersion, Saved, Selection, State, Volume};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use tempfile::tempdir;

use super::{Draft, Library, STALE, format};

fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x61d4_c0b2_a8e9_3571)
            ^ salt;
        RngSeed::Fixed(seed)
    };
    ProptestConfig {
        cases,
        max_shrink_iters: 10_000,
        rng_seed,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        ..default
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    })
}

#[derive(Clone, Debug)]
struct DraftSpec {
    min: [i32; 3],
    size: [i32; 3],
    section_uniform: Vec<bool>,
    cell_pattern: Vec<u16>,
    decorations: Vec<(u32, i32)>,
    classes: Vec<u8>,
    outside: Vec<bool>,
    overrides: Vec<u8>,
    version_idx: usize,
    source_id: u8,
}

impl DraftSpec {
    fn build(&self) -> Draft {
        let bounds = Bounds {
            min: self.min,
            max: [
                self.min[0] + self.size[0] - 1,
                self.min[1] + self.size[1] - 1,
                self.min[2] + self.size[2] - 1,
            ],
        }
        .validate()
        .unwrap();
        let palette = [
            ("air", None),
            ("stone", None),
            ("oak_planks", None),
            ("stone_brick_stairs", Some(("facing", "north"))),
            ("dirt", None),
        ]
        .into_iter()
        .map(|(id, prop)| State {
            name: format!("minecraft:{id}"),
            properties: prop
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        })
        .collect::<Vec<_>>();
        let mut cursor = 0usize;
        let mut next_cell = || {
            let v = self.cell_pattern[cursor % self.cell_pattern.len()] % palette.len() as u16;
            cursor += 1;
            v
        };
        let mut sections: Vec<Vec<u16>> = (0..bounds.sections().volume())
            .map(|slot| {
                let b = bounds.section(slot);
                let uniform = self.section_uniform[slot as usize % self.section_uniform.len()];
                if uniform && b.volume() > 1 {
                    vec![next_cell()]
                } else {
                    (0..b.volume()).map(|_| next_cell()).collect()
                }
            })
            .collect();
        // guarantee at least one solid block so the build is non-empty
        sections[0][0] = 1;
        let vol = bounds.volume();
        let decorations = self
            .decorations
            .iter()
            .enumerate()
            .map(|(i, &(raw, yaw))| {
                let anchor = bounds.point(raw % vol);
                Decoration {
                    id: format!("d{i}"),
                    kind: if i % 2 == 0 {
                        "minecraft:item_frame".into()
                    } else {
                        "minecraft:sign".into()
                    },
                    anchor,
                    position: anchor.map(|c| f64::from(c) + 0.5),
                    rotation: [yaw as f32, 0.0],
                    details: if i % 2 == 0 {
                        BTreeMap::from([("Item".into(), r#"{"id":"minecraft:diamond"}"#.into())])
                    } else {
                        BTreeMap::new()
                    },
                }
            })
            .collect();
        let volume = Volume {
            bounds,
            palette,
            decorations,
            sections,
        };
        volume.validate().unwrap();

        let expanded = volume.expand();
        let classes = [
            Class::Unassessed,
            Class::Construction,
            Class::Terrain,
            Class::Uncertain,
        ];
        let mut selection = Selection::new(&volume);
        for (k, &slot) in expanded.iter().enumerate() {
            let ku = k as u32;
            let cls = classes[self.classes[k % self.classes.len()] as usize % 4];
            let out = self.outside[k % self.outside.len()];
            selection.set_suggestion(ku, cls, out);
            if slot != 0 {
                let ov = self.overrides[k % self.overrides.len()];
                if ov < 3 {
                    let decision = match ov {
                        0 => None,
                        1 => Some(false),
                        _ => Some(true),
                    };
                    selection.set_override(ku, decision);
                }
            }
        }
        selection.set_override(0, Some(true));

        let version = JavaVersion::RELEASES[self.version_idx % JavaVersion::RELEASES.len()];
        Draft {
            version,
            source: format!("World {}", self.source_id),
            volume: Arc::new(volume),
            selection: Arc::new(selection),
        }
    }
}

fn draft_spec() -> impl Strategy<Value = DraftSpec> {
    (
        [-20i32..=4, -20i32..=4, -20i32..=4],
        [1i32..=5, 1i32..=5, 1i32..=5],
        prop::collection::vec(any::<bool>(), 1..=8),
        prop::collection::vec(0u16..5, 1..=32),
        prop::collection::vec((0u32..256, -180i32..=180), 0..=3),
        prop::collection::vec(0u8..4, 1..=32),
        prop::collection::vec(prop_oneof![1 => Just(true), 4 => Just(false)], 1..=32),
        prop::collection::vec(0u8..9, 1..=32),
        0usize..JavaVersion::RELEASES.len(),
        0u8..100,
    )
        .prop_map(
            |(
                min,
                size,
                section_uniform,
                cell_pattern,
                decorations,
                classes,
                outside,
                overrides,
                version_idx,
                source_id,
            )| DraftSpec {
                min,
                size,
                section_uniform,
                cell_pattern,
                decorations,
                classes,
                outside,
                overrides,
                version_idx,
                source_id,
            },
        )
}

#[derive(Clone, Debug)]
enum LibraryOp {
    Create(DraftSpec),
    Update(usize, DraftSpec),
    Rename(usize),
    Delete(usize),
    TryStale(usize, DraftSpec),
    Restart,
}

fn library_op() -> impl Strategy<Value = LibraryOp> {
    prop_oneof![
        3 => draft_spec().prop_map(LibraryOp::Create),
        2 => (0usize..16, draft_spec()).prop_map(|(i, d)| LibraryOp::Update(i, d)),
        2 => (0usize..16).prop_map(LibraryOp::Rename),
        1 => (0usize..16).prop_map(LibraryOp::Delete),
        1 => (0usize..16, draft_spec()).prop_map(|(i, d)| LibraryOp::TryStale(i, d)),
        1 => Just(LibraryOp::Restart),
    ]
}

#[derive(Clone, Debug)]
enum FileCorruption {
    FlipBit(usize, u8),
    Truncate(usize),
    TrailingBytes,
    SwapWithHealthy,
}

fn file_corruption() -> impl Strategy<Value = FileCorruption> {
    prop_oneof![
        (0usize..4096, 0u8..8).prop_map(|(pos, bit)| FileCorruption::FlipBit(pos, bit)),
        (0usize..4096).prop_map(FileCorruption::Truncate),
        Just(FileCorruption::TrailingBytes),
        Just(FileCorruption::SwapWithHealthy),
    ]
}

proptest! {
    #![proptest_config(prop_config(16, 50))]

    #[test]
    fn library_state_machine_round_trips_blueprints_and_tokens_across_restarts(
        ops in prop::collection::vec(library_op(), 1..=16),
    ) {
        runtime().block_on(async move {
            let dir = tempdir().unwrap();
            let mut pool = crate::open_database(dir.path()).await.unwrap();
            let mut library = Library::new(pool.clone(), dir.path());

            let mut live: BTreeMap<String, (Saved, Draft)> = BTreeMap::new();
            let mut stale_tokens: Vec<(String, String)> = Vec::new();

            for (step, op) in ops.into_iter().enumerate() {
                match op {
                    LibraryOp::Create(spec) => {
                        let draft = spec.build();
                        let expected_size = draft
                            .selection
                            .occupied(&draft.volume)
                            .unwrap()
                            .bounds
                            .size();
                        let raw_name = format!("  Build {step}  ");
                        let saved = library
                            .save(draft.clone(), &raw_name, None, None)
                            .await
                            .unwrap();
                        prop_assert_eq!(&saved.name, &format!("Build {step}"));
                        prop_assert_eq!(saved.size, expected_size);
                        let reopened = library.open(&saved.id).await.unwrap();
                        prop_assert_eq!(reopened, (saved.clone(), draft.clone()));
                        live.insert(saved.id.clone(), (saved, draft));
                    }
                    LibraryOp::Update(idx, spec) if !live.is_empty() => {
                        let ids: Vec<String> = live.keys().cloned().collect();
                        let id = &ids[idx % ids.len()];
                        let (prev, _) = live[id].clone();
                        let next_draft = spec.build();
                        let expected_size = next_draft
                            .selection
                            .occupied(&next_draft.volume)
                            .unwrap()
                            .bounds
                            .size();
                        let next_name = format!("Updated {step}");
                        let saved = library
                            .save(next_draft.clone(), &next_name, Some(&prev), None)
                            .await
                            .unwrap();
                        prop_assert_eq!(&saved.id, &prev.id);
                        prop_assert_ne!(&saved.token, &prev.token);
                        prop_assert_eq!(saved.size, expected_size);
                        stale_tokens.push((prev.id.clone(), prev.token.clone()));
                        live.insert(saved.id.clone(), (saved, next_draft));
                    }
                    LibraryOp::Rename(idx) if !live.is_empty() => {
                        let ids: Vec<String> = live.keys().cloned().collect();
                        let id = &ids[idx % ids.len()];
                        let (prev, draft) = live[id].clone();
                        let next_name = format!("Renamed {step}");
                        let renamed = library
                            .rename(&prev.id, &prev.token, &format!(" {next_name} "))
                            .await
                            .unwrap();
                        prop_assert_eq!(&renamed.id, &prev.id);
                        prop_assert_ne!(&renamed.token, &prev.token);
                        prop_assert_eq!(&renamed.name, &next_name);
                        prop_assert_eq!(renamed.size, prev.size);
                        stale_tokens.push((prev.id.clone(), prev.token.clone()));
                        live.insert(renamed.id.clone(), (renamed, draft));
                    }
                    LibraryOp::Delete(idx) if !live.is_empty() => {
                        let ids: Vec<String> = live.keys().cloned().collect();
                        let id = ids[idx % ids.len()].clone();
                        let (prev, _) = live.remove(&id).unwrap();
                        library.delete(&prev.id, &prev.token).await.unwrap();
                        stale_tokens.push((prev.id, prev.token));
                        prop_assert_eq!(library.open(&id).await.unwrap_err(), STALE);
                    }
                    LibraryOp::TryStale(idx, spec) if !stale_tokens.is_empty() => {
                        let (id, old_token) = &stale_tokens[idx % stale_tokens.len()];
                        let fake_prev = Saved {
                            id: id.clone(),
                            token: old_token.clone(),
                            name: "Old".into(),
                            size: [1, 1, 1],
                        };
                        prop_assert_eq!(
                            library
                                .save(spec.build(), "Nope", Some(&fake_prev), None)
                                .await
                                .unwrap_err(),
                            STALE
                        );
                        prop_assert_eq!(
                            library.rename(id, old_token, "Nope").await.unwrap_err(),
                            STALE
                        );
                        prop_assert_eq!(
                            library.delete(id, old_token).await.unwrap_err(),
                            STALE
                        );
                    }
                    LibraryOp::Restart => {
                        pool.close().await;
                        pool = crate::open_database(dir.path()).await.unwrap();
                        library = Library::new(pool.clone(), dir.path());
                    }
                    _ => {}
                }

                let cards = library.cards().await.unwrap();
                prop_assert_eq!(cards.len(), live.len());
                for card in &cards {
                    prop_assert!(card.warning.is_none());
                    let (expected_saved, expected_draft) = &live[&card.saved.id];
                    prop_assert_eq!(&card.saved, expected_saved);
                    let (got_saved, got_draft) = library.open(&card.saved.id).await.unwrap();
                    prop_assert_eq!(&got_saved, expected_saved);
                    prop_assert_eq!(&got_draft, expected_draft);
                }
                if library.dir.exists() {
                    let files = fs::read_dir(&library.dir).unwrap().count();
                    prop_assert_eq!(files, live.len());
                }
            }
            pool.close().await;
            Ok(())
        })?;
    }
}

proptest! {
    #![proptest_config(prop_config(32, 51))]

    #[test]
    fn random_blueprint_file_corruptions_isolate_damage_and_never_panic(
        healthy_spec in draft_spec(),
        target_spec in draft_spec(),
        corruption in file_corruption(),
    ) {
        runtime().block_on(async move {
            let dir = tempdir().unwrap();
            let pool = crate::open_database(dir.path()).await.unwrap();
            let library = Library::new(pool.clone(), dir.path());

            let healthy_draft = healthy_spec.build();
            let healthy = library
                .save(healthy_draft.clone(), "Healthy", None, None)
                .await
                .unwrap();

            let target = library
                .save(target_spec.build(), "Target", None, None)
                .await
                .unwrap();
            let path = format::path(&library.dir, &target.token).unwrap();
            let mut bytes = fs::read(&path).unwrap();
            match corruption {
                FileCorruption::FlipBit(pos, bit) => {
                    let at = pos % bytes.len();
                    bytes[at] ^= 1u8 << bit;
                }
                FileCorruption::Truncate(raw) => {
                    let cut = raw % bytes.len();
                    bytes.truncate(cut);
                }
                FileCorruption::TrailingBytes => {
                    bytes.extend([0xde, 0xad, 0xbe, 0xef]);
                }
                FileCorruption::SwapWithHealthy => {
                    let other = format::path(&library.dir, &healthy.token).unwrap();
                    bytes = fs::read(other).unwrap();
                }
            }
            fs::write(&path, bytes).unwrap();
            prop_assert!(library.open(&target.id).await.is_err());
            let cards = library.cards().await.unwrap();
            let target_card = cards.iter().find(|c| c.saved.id == target.id).unwrap();
            let healthy_card = cards.iter().find(|c| c.saved.id == healthy.id).unwrap();
            prop_assert!(target_card.warning.is_some());
            prop_assert!(healthy_card.warning.is_none());
            prop_assert_eq!(
                library.open(&healthy.id).await.unwrap(),
                (healthy.clone(), healthy_draft)
            );
            library.delete(&target.id, &target.token).await.unwrap();
            pool.close().await;
            Ok(())
        })?;
    }
}
