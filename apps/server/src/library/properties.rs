use std::{collections::BTreeMap, fs, sync::Arc};

use blueprint::{Bounds, Class, Decoration, JavaVersion, Saved, Selection, State, Volume};
use tempfile::tempdir;

use super::{Draft, Library, STALE, format};

struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x61d4_c0b2_a8e9_3571)
            ^ salt;
        (Self(seed), seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn usize(&mut self, upper: usize) -> usize {
        (self.next() % upper as u64) as usize
    }

    fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
        let span = lo.abs_diff(hi) as u64 + 1;
        lo.wrapping_add((self.next() % span) as i32)
    }

    fn bool(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

fn random_draft(rng: &mut Rng) -> Draft {
    let x0 = rng.range_i32(-20, 4);
    let y0 = rng.range_i32(-20, 4);
    let z0 = rng.range_i32(-20, 4);
    let bounds = Bounds {
        min: [x0, y0, z0],
        max: [
            x0 + rng.range_i32(0, 5),
            y0 + rng.range_i32(0, 5),
            z0 + rng.range_i32(0, 5),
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
    let mut sections: Vec<Vec<u16>> = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            if rng.bool() && b.volume() > 1 {
                vec![rng.usize(palette.len()) as u16]
            } else {
                (0..b.volume())
                    .map(|_| rng.usize(palette.len()) as u16)
                    .collect()
            }
        })
        .collect();
    // guarantee at least one solid block so the build is non-empty
    sections[0][0] = 1;
    let mut decorations = Vec::new();
    for i in 0..rng.usize(4) {
        let anchor = bounds.point(rng.usize(bounds.volume() as usize) as u32);
        decorations.push(Decoration {
            id: format!("d{i}"),
            kind: if i % 2 == 0 {
                "minecraft:item_frame".into()
            } else {
                "minecraft:sign".into()
            },
            anchor,
            position: anchor.map(|c| f64::from(c) + 0.5),
            rotation: [rng.range_i32(-180, 180) as f32, 0.0],
            details: if i % 2 == 0 {
                BTreeMap::from([("Item".into(), r#"{"id":"minecraft:diamond"}"#.into())])
            } else {
                BTreeMap::new()
            },
        });
    }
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
        selection.set_suggestion(ku, classes[rng.usize(4)], rng.usize(5) == 0);
        if slot != 0 && rng.usize(3) == 0 {
            let decision = match rng.usize(3) {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            };
            selection.set_override(ku, decision);
        }
    }
    // ensure key 0 (slot 1, stone) stays included so occupied() is always Some
    selection.set_override(0, Some(true));

    let version = JavaVersion::RELEASES[rng.usize(JavaVersion::RELEASES.len())];
    Draft {
        version,
        source: format!("World {}", rng.usize(100)),
        volume: Arc::new(volume),
        selection: Arc::new(selection),
    }
}

#[tokio::test]
async fn library_state_machine_round_trips_blueprints_and_tokens_across_restarts() {
    let (mut rng, seed) = Rng::seeded(50);
    let dir = tempdir().unwrap();
    let mut pool = crate::open_database(dir.path()).await.unwrap();
    let mut library = Library::new(pool.clone(), dir.path());

    let mut live: BTreeMap<String, (Saved, Draft)> = BTreeMap::new();
    let mut stale_tokens: Vec<(String, String)> = Vec::new();

    for step in 0..45 {
        match rng.usize(10) {
            // save a new blueprint
            0..=2 => {
                let draft = random_draft(&mut rng);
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
                    .unwrap_or_else(|e| panic!("seed={seed} step={step} create failed: {e:?}"));
                assert_eq!(saved.name, format!("Build {step}"));
                assert_eq!(saved.size, expected_size);
                let reopened = library.open(&saved.id).await.unwrap();
                assert_eq!(reopened, (saved.clone(), draft.clone()));
                live.insert(saved.id.clone(), (saved, draft));
            }
            // update an existing blueprint
            3..=4 if !live.is_empty() => {
                let ids: Vec<String> = live.keys().cloned().collect();
                let id = &ids[rng.usize(ids.len())];
                let (prev, _) = live[id].clone();
                let next_draft = random_draft(&mut rng);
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
                    .unwrap_or_else(|e| panic!("seed={seed} step={step} update failed: {e:?}"));
                assert_eq!(saved.id, prev.id);
                assert_ne!(saved.token, prev.token);
                assert_eq!(saved.size, expected_size);
                stale_tokens.push((prev.id.clone(), prev.token.clone()));
                live.insert(saved.id.clone(), (saved, next_draft));
            }
            // rename an existing blueprint
            5..=6 if !live.is_empty() => {
                let ids: Vec<String> = live.keys().cloned().collect();
                let id = &ids[rng.usize(ids.len())];
                let (prev, draft) = live[id].clone();
                let next_name = format!("Renamed {step}");
                let renamed = library
                    .rename(&prev.id, &prev.token, &format!(" {next_name} "))
                    .await
                    .unwrap_or_else(|e| panic!("seed={seed} step={step} rename failed: {e:?}"));
                assert_eq!(renamed.id, prev.id);
                assert_ne!(renamed.token, prev.token);
                assert_eq!(renamed.name, next_name);
                assert_eq!(renamed.size, prev.size);
                stale_tokens.push((prev.id.clone(), prev.token.clone()));
                live.insert(renamed.id.clone(), (renamed, draft));
            }
            // delete an existing blueprint
            7 if !live.is_empty() => {
                let ids: Vec<String> = live.keys().cloned().collect();
                let id = ids[rng.usize(ids.len())].clone();
                let (prev, _) = live.remove(&id).unwrap();
                library
                    .delete(&prev.id, &prev.token)
                    .await
                    .unwrap_or_else(|e| panic!("seed={seed} step={step} delete failed: {e:?}"));
                stale_tokens.push((prev.id, prev.token));
                assert_eq!(library.open(&id).await.unwrap_err(), STALE);
            }
            // attempt stale save/rename/delete
            8 if !stale_tokens.is_empty() => {
                let (id, old_token) = &stale_tokens[rng.usize(stale_tokens.len())];
                let fake_prev = Saved {
                    id: id.clone(),
                    token: old_token.clone(),
                    name: "Old".into(),
                    size: [1, 1, 1],
                };
                assert_eq!(
                    library
                        .save(random_draft(&mut rng), "Nope", Some(&fake_prev), None)
                        .await
                        .unwrap_err(),
                    STALE,
                    "seed={seed} step={step}"
                );
                assert_eq!(
                    library.rename(id, old_token, "Nope").await.unwrap_err(),
                    STALE,
                    "seed={seed} step={step}"
                );
                assert_eq!(
                    library.delete(id, old_token).await.unwrap_err(),
                    STALE,
                    "seed={seed} step={step}"
                );
            }
            // close and reopen database to verify full durability
            _ => {
                pool.close().await;
                pool = crate::open_database(dir.path()).await.unwrap();
                library = Library::new(pool.clone(), dir.path());
            }
        }

        // cards, file count, and reopened drafts must match the reference model
        let cards = library.cards().await.unwrap();
        assert_eq!(cards.len(), live.len(), "seed={seed} step={step}");
        for card in &cards {
            assert!(
                card.warning.is_none(),
                "seed={seed} step={step} unexpected warning: {:?}",
                card.warning
            );
            let (expected_saved, expected_draft) = &live[&card.saved.id];
            assert_eq!(&card.saved, expected_saved, "seed={seed} step={step}");
            let (got_saved, got_draft) = library.open(&card.saved.id).await.unwrap();
            assert_eq!(&got_saved, expected_saved);
            assert_eq!(&got_draft, expected_draft);
        }
        if library.dir.exists() {
            let files = fs::read_dir(&library.dir).unwrap().count();
            assert_eq!(
                files,
                live.len(),
                "seed={seed} step={step} leaked revision files"
            );
        }
    }
}

#[tokio::test]
async fn random_blueprint_file_corruptions_isolate_damage_and_never_panic() {
    let (mut rng, seed) = Rng::seeded(51);
    let dir = tempdir().unwrap();
    let pool = crate::open_database(dir.path()).await.unwrap();
    let library = Library::new(pool, dir.path());

    let healthy_draft = random_draft(&mut rng);
    let healthy = library
        .save(healthy_draft.clone(), "Healthy", None, None)
        .await
        .unwrap();

    for case in 0..40 {
        let draft = random_draft(&mut rng);
        let target = library
            .save(draft, &format!("Target {case}"), None, None)
            .await
            .unwrap();
        let path = format::path(&library.dir, &target.token).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        match rng.usize(4) {
            0 => {
                // flip a single random bit anywhere in the revision file
                let at = rng.usize(bytes.len());
                bytes[at] ^= 1u8 << rng.usize(8);
            }
            1 => {
                // truncate to a random shorter prefix
                let cut = rng.usize(bytes.len());
                bytes.truncate(cut);
            }
            2 => {
                // append trailing garbage bytes
                bytes.extend([0xde, 0xad, 0xbe, 0xef]);
            }
            _ => {
                // replace with another build's valid file (checksum/id mismatch)
                let other = format::path(&library.dir, &healthy.token).unwrap();
                bytes = fs::read(other).unwrap();
            }
        }
        fs::write(&path, bytes).unwrap();
        assert!(
            library.open(&target.id).await.is_err(),
            "seed={seed} case={case} corrupted file accepted"
        );
        let cards = library.cards().await.unwrap();
        let target_card = cards.iter().find(|c| c.saved.id == target.id).unwrap();
        let healthy_card = cards.iter().find(|c| c.saved.id == healthy.id).unwrap();
        assert!(target_card.warning.is_some(), "seed={seed} case={case}");
        assert!(healthy_card.warning.is_none(), "seed={seed} case={case}");
        assert_eq!(
            library.open(&healthy.id).await.unwrap(),
            (healthy.clone(), healthy_draft.clone())
        );
        library.delete(&target.id, &target.token).await.unwrap();
    }
}
