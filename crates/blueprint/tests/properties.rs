use std::collections::BTreeMap;

use blueprint::{
    ATLAS_WIDTH, BOTTOM, Bounds, Class, Decoration, Detail, MAX_BLOCKS, MAX_CHUNKS, Models,
    Occupied, Position, Selection, Shape, State, TOP, Volume, WORLD_LIMIT, title,
};

// deterministic splitmix64 generator so every failure replays from one seed
struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x5e3d_b10c_c2a7_9411)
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

    fn u8(&mut self) -> u8 {
        self.next() as u8
    }

    fn anchor(&mut self) -> i32 {
        match self.usize(6) {
            0 => self.range_i32(-32, 32),
            1 => self.range_i32(-20, -1),
            2 => self.range_i32(-WORLD_LIMIT, -WORLD_LIMIT + 64),
            3 => self.range_i32(WORLD_LIMIT - 64, WORLD_LIMIT),
            4 => self.range_i32(-512, 512),
            _ => self.range_i32(-100_000, 100_000),
        }
    }
}

fn small_bounds(rng: &mut Rng) -> Bounds {
    let x0 = rng.anchor().clamp(-WORLD_LIMIT, WORLD_LIMIT - 35);
    let z0 = rng.anchor().clamp(-WORLD_LIMIT, WORLD_LIMIT - 35);
    let y0 = rng.range_i32(BOTTOM, TOP - 35);
    let dx = rng.range_i32(0, 34);
    let dy = rng.range_i32(0, 34);
    let dz = rng.range_i32(0, 34);
    Bounds {
        min: [x0, y0, z0],
        max: [x0 + dx, y0 + dy, z0 + dz],
    }
}

fn sample_palette(rng: &mut Rng) -> Vec<State> {
    let names = [
        "minecraft:air",
        "minecraft:cave_air",
        "minecraft:void_air",
        "minecraft:stone",
        "minecraft:oak_planks",
        "minecraft:stone_brick_stairs",
        "minecraft:glass",
        "minecraft:water",
    ];
    let mut palette = vec![State {
        name: "minecraft:air".into(),
        properties: BTreeMap::new(),
    }];
    let extras = rng.usize(7);
    for i in 0..extras {
        let name = names[rng.usize(names.len())].to_string();
        let mut properties = BTreeMap::new();
        if rng.bool() {
            properties.insert(
                "facing".into(),
                ["north", "east", "south", "west"][i % 4].into(),
            );
        }
        palette.push(State { name, properties });
    }
    palette
}

fn sample_volume(rng: &mut Rng, max_edge: i32) -> Volume {
    let x0 = rng.anchor().clamp(-WORLD_LIMIT, WORLD_LIMIT - max_edge);
    let z0 = rng.anchor().clamp(-WORLD_LIMIT, WORLD_LIMIT - max_edge);
    let y0 = rng.range_i32(BOTTOM, TOP - max_edge);
    let bounds = Bounds {
        min: [x0, y0, z0],
        max: [
            x0 + rng.range_i32(0, max_edge),
            y0 + rng.range_i32(0, max_edge),
            z0 + rng.range_i32(0, max_edge),
        ],
    }
    .validate()
    .unwrap();
    let palette = sample_palette(rng);
    let mut sections = Vec::with_capacity(bounds.sections().volume() as usize);
    for slot in 0..bounds.sections().volume() {
        let count = bounds.section(slot).volume() as usize;
        if rng.bool() || count == 1 {
            sections.push(vec![rng.usize(palette.len()) as u16]);
        } else {
            sections.push(
                (0..count)
                    .map(|_| rng.usize(palette.len()) as u16)
                    .collect(),
            );
        }
    }
    let kinds = [
        "minecraft:sign",
        "minecraft:banner",
        "minecraft:decorated_pot",
        "minecraft:item_frame",
        "minecraft:painting",
        "minecraft:armor_stand",
    ];
    let mut decorations = Vec::new();
    for i in 0..rng.usize(8) {
        let anchor = bounds.point(rng.usize(bounds.volume() as usize) as u32);
        let mut details = BTreeMap::new();
        if rng.bool() {
            details.insert("Item".into(), r#"{"id":"minecraft:diamond"}"#.into());
        }
        decorations.push(Decoration {
            id: format!("dec-{i}"),
            kind: kinds[rng.usize(kinds.len())].into(),
            anchor,
            position: anchor.map(|c| f64::from(c) + 0.5),
            rotation: [(rng.range_i32(-180, 180)) as f32, 0.0],
            details,
        });
    }
    let volume = Volume {
        bounds,
        palette,
        decorations,
        sections,
    };
    volume.validate().unwrap();
    volume
}

#[test]
fn bounds_coordinate_bijection_and_section_partition() {
    let (mut rng, seed) = Rng::seeded(1);
    for case in 0..300 {
        let b = small_bounds(&mut rng);
        assert_eq!(
            Bounds::from_corners(
                [b.min[0], b.min[2]],
                [b.max[0], b.max[2]],
                b.min[1],
                b.max[1]
            ),
            Bounds::from_corners(
                [b.max[0], b.max[2]],
                [b.min[0], b.min[2]],
                b.min[1],
                b.max[1]
            ),
            "seed={seed} case={case} bounds={b:?}"
        );
        assert_eq!(b.validate(), Ok(b), "seed={seed} case={case} bounds={b:?}");

        let [w, h, d] = b.size();
        assert_eq!(b.volume(), w * h * d, "seed={seed} case={case}");
        assert_eq!(
            b.sections().size(),
            b.section_counts(),
            "seed={seed} case={case} bounds={b:?}"
        );

        // verify every point inside the crop round-trips through key and offset
        for key in 0..b.volume() {
            let p = b.point(key);
            assert!(b.contains(p), "seed={seed} case={case} key={key} p={p:?}");
            assert_eq!(b.key(p), Some(key), "seed={seed} case={case} p={p:?}");
            assert_eq!(b.offset(p), key, "seed={seed} case={case} p={p:?}");
        }

        // points just outside each of the six faces must be rejected
        for axis in 0..3 {
            let mut below = b.min;
            below[axis] = below[axis].saturating_sub(1);
            if below[axis] < b.min[axis] {
                assert!(
                    !b.contains(below),
                    "seed={seed} case={case} below={below:?}"
                );
                assert_eq!(b.key(below), None, "seed={seed} case={case}");
            }
            let mut above = b.max;
            above[axis] = above[axis].saturating_add(1);
            if above[axis] > b.max[axis] {
                assert!(
                    !b.contains(above),
                    "seed={seed} case={case} above={above:?}"
                );
                assert_eq!(b.key(above), None, "seed={seed} case={case}");
            }
        }

        // sections must form a disjoint partition covering every cell exactly once
        let mut seen = vec![0u8; b.volume() as usize];
        let mut total = 0u32;
        for slot in 0..b.sections().volume() {
            let sec = b.section(slot);
            assert_eq!(
                sec.validate(),
                Ok(sec),
                "seed={seed} case={case} slot={slot}"
            );
            for axis in 0..3 {
                assert_eq!(
                    sec.min[axis].div_euclid(16),
                    sec.max[axis].div_euclid(16),
                    "seed={seed} case={case} sec={sec:?}"
                );
            }
            total += sec.volume();
            for local in 0..sec.volume() {
                let p = sec.point(local);
                let key = b.key(p).expect("section point outside crop");
                seen[key as usize] += 1;
            }
        }
        assert_eq!(total, b.volume(), "seed={seed} case={case}");
        assert!(
            seen.iter().all(|&c| c == 1),
            "seed={seed} case={case} bounds={b:?}"
        );
    }
}

#[test]
fn bounds_validation_matches_limits_across_extremes() {
    let (mut rng, seed) = Rng::seeded(2);
    for case in 0..500 {
        let min = [
            rng.range_i32(-WORLD_LIMIT - 20, WORLD_LIMIT + 20),
            rng.range_i32(BOTTOM - 5, TOP + 5),
            rng.range_i32(-WORLD_LIMIT - 20, WORLD_LIMIT + 20),
        ];
        let max = [
            if rng.bool() {
                min[0].saturating_add(rng.range_i32(-5, 2000))
            } else {
                rng.range_i32(-WORLD_LIMIT - 20, WORLD_LIMIT + 20)
            },
            min[1].saturating_add(rng.range_i32(-5, 400)),
            if rng.bool() {
                min[2].saturating_add(rng.range_i32(-5, 2000))
            } else {
                rng.range_i32(-WORLD_LIMIT - 20, WORLD_LIMIT + 20)
            },
        ];
        let b = Bounds { min, max };
        let height_ok = min[1] >= BOTTOM && max[1] <= TOP && min[1] <= max[1];
        let horiz_ok = [0, 2]
            .into_iter()
            .all(|i| min[i] >= -WORLD_LIMIT && max[i] <= WORLD_LIMIT && min[i] <= max[i]);
        let expected_ok = if height_ok && horiz_ok {
            let [w, h, d] = b.size();
            let [sx, _, sz] = b.section_counts();
            u64::from(w) * u64::from(h) * u64::from(d) <= MAX_BLOCKS
                && u64::from(sx) * u64::from(sz) <= MAX_CHUNKS
        } else {
            false
        };
        assert_eq!(
            b.validate().is_ok(),
            expected_ok,
            "seed={seed} case={case} bounds={b:?}"
        );
    }
}

#[test]
fn volume_encode_decode_expand_and_rows_round_trip() {
    let (mut rng, seed) = Rng::seeded(3);
    for case in 0..160 {
        let v = sample_volume(&mut rng, 20);
        let bytes = v
            .encode()
            .unwrap_or_else(|e| panic!("seed={seed} case={case}: {e}"));
        let decoded =
            Volume::decode(&bytes).unwrap_or_else(|e| panic!("seed={seed} case={case}: {e}"));
        assert_eq!(decoded, v, "seed={seed} case={case}");

        // any truncation or trailing byte must be rejected cleanly
        for cut in [0, 1, 3, 4, bytes.len() / 2, bytes.len() - 1] {
            assert!(
                Volume::decode(&bytes[..cut]).is_err(),
                "seed={seed} case={case} cut={cut}"
            );
        }
        let mut extended = bytes.clone();
        extended.push(0);
        assert!(
            Volume::decode(&extended).is_err(),
            "seed={seed} case={case} trailing byte accepted"
        );

        let expanded = v.expand();
        assert_eq!(expanded.len(), v.bounds.volume() as usize);
        let mut brute_nonempty = v.decorations.iter().filter(|d| !d.attached()).count() as u32;
        for (key, &slot) in expanded.iter().enumerate() {
            let p = v.bounds.point(key as u32);
            let state = v.at(p).expect("point inside bounds");
            assert_eq!(
                state, &v.palette[slot as usize],
                "seed={seed} case={case} p={p:?}"
            );
            assert_eq!(v.identifier(key as u32), Some(state.name.as_str()));
            if !state.air() {
                brute_nonempty += 1;
            }
        }
        assert_eq!(
            v.nonempty_count(),
            brute_nonempty,
            "seed={seed} case={case}"
        );

        for (i, d) in v.decorations.iter().enumerate() {
            let dk = v.decoration_key(i);
            assert_eq!(
                v.anchor(dk),
                Some(d.anchor),
                "seed={seed} case={case} dec={i}"
            );
            if !d.attached() {
                assert_eq!(v.identifier(dk), Some(d.kind.as_str()));
            }
        }

        // layer row visits must cover every cell in that layer once with matching palette slots
        let [w, h, d] = v.bounds.size();
        let plane = (w * d) as usize;
        for layer in [0, h / 2, h - 1] {
            let mut visited = vec![0u8; plane];
            v.try_visit_rows(Some(layer), |start, width, row| -> Result<(), ()> {
                for i in 0..width {
                    let key = start as usize + i;
                    let slot = row[if row.len() == 1 { 0 } else { i }];
                    assert_eq!(expanded[key], slot, "seed={seed} case={case} layer={layer}");
                    let offset = key - layer as usize * plane;
                    visited[offset] += 1;
                }
                Ok(())
            })
            .unwrap();
            assert!(
                visited.iter().all(|&c| c == 1),
                "seed={seed} case={case} layer={layer}"
            );
        }
        let mut out_of_range = 0usize;
        v.try_visit_rows(Some(h), |_, _, _| -> Result<(), ()> {
            out_of_range += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(out_of_range, 0, "seed={seed} case={case}");
    }
}

#[test]
fn selection_masks_decode_and_occupied_invariants() {
    let (mut rng, seed) = Rng::seeded(4);
    let classes = [
        Class::Unassessed,
        Class::Construction,
        Class::Terrain,
        Class::Uncertain,
    ];
    for case in 0..160 {
        let v = sample_volume(&mut rng, 18);
        let expanded = v.expand();
        let total_keys = v.bounds.volume() as usize + v.decorations.len();
        let mut s = Selection::new(&v);
        let mut exp_class = vec![Class::Unassessed; total_keys];
        let mut exp_outside = vec![false; total_keys];
        let mut exp_decision = vec![None::<bool>; total_keys];

        // track which keys are editable (non-air blocks and free decorations)
        let editable = |k: usize| -> bool {
            if k < expanded.len() {
                !v.palette[expanded[k] as usize].air()
            } else {
                !v.decorations[k - expanded.len()].attached()
            }
        };

        for _ in 0..80 {
            let k = rng.usize(total_keys);
            if k >= expanded.len() && v.decorations[k - expanded.len()].attached() {
                continue;
            }
            if rng.bool() {
                let class = classes[rng.usize(4)];
                let outside = rng.bool();
                s.set_suggestion(k as u32, class, outside);
                exp_class[k] = class;
                exp_outside[k] = outside;
            } else if editable(k) {
                let decision = match rng.usize(3) {
                    0 => None,
                    1 => Some(false),
                    _ => Some(true),
                };
                s.set_override(k as u32, decision);
                exp_decision[k] = decision;
            }
        }

        // check every bitmask accessor against the independent model
        for k in 0..total_keys {
            let ku = k as u32;
            assert_eq!(s.class(ku), exp_class[k], "seed={seed} case={case} k={k}");
            assert_eq!(
                s.outside(ku),
                exp_outside[k],
                "seed={seed} case={case} k={k}"
            );
            assert_eq!(
                s.decision(ku),
                exp_decision[k],
                "seed={seed} case={case} k={k}"
            );
            let want_included = match exp_decision[k] {
                Some(b) => b,
                None => !exp_outside[k] && exp_class[k] != Class::Terrain,
            };
            assert_eq!(
                s.included(ku),
                want_included,
                "seed={seed} case={case} k={k}"
            );
        }
        assert_eq!(
            s.assessed(),
            exp_class.iter().any(|&c| c != Class::Unassessed),
            "seed={seed} case={case}"
        );

        // occupied must match brute-force scan of included solid blocks and free decorations
        let mut min = [i32::MAX; 3];
        let mut max = [i32::MIN; 3];
        let mut count = 0u32;
        let mut extend = |p: Position| {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        };
        for (k, &slot) in expanded.iter().enumerate() {
            if !v.palette[slot as usize].air() && s.included(k as u32) {
                count += 1;
                extend(v.bounds.point(k as u32));
            }
        }
        for (i, d) in v.decorations.iter().enumerate() {
            if !d.attached() && s.included(v.decoration_key(i)) {
                count += 1;
                extend(d.anchor);
            }
        }
        let expected_occupied = (count > 0).then_some(Occupied {
            bounds: Bounds { min, max },
            count,
        });
        assert_eq!(s.occupied(&v), expected_occupied, "seed={seed} case={case}");

        // valid selection round-trips through decode
        assert_eq!(
            Selection::decode(s.bytes().to_vec(), &v),
            Ok(s.clone()),
            "seed={seed} case={case}"
        );

        // apply_suggestions preserves manual overrides and footprint, updates only class
        let mut proposal = Selection::new(&v);
        let mut any_class_diff = false;
        for k in 0..total_keys {
            let class = if k >= expanded.len() && v.decorations[k - expanded.len()].attached() {
                Class::Unassessed
            } else {
                classes[rng.usize(4)]
            };
            proposal.set_suggestion(k as u32, class, exp_outside[k]);
            if class != exp_class[k] {
                any_class_diff = true;
            }
        }
        let mut applied = s.clone();
        assert_eq!(
            applied.apply_suggestions(&proposal),
            Ok(any_class_diff),
            "seed={seed} case={case}"
        );
        for k in 0..total_keys {
            let ku = k as u32;
            assert_eq!(applied.decision(ku), exp_decision[k]);
            assert_eq!(applied.outside(ku), exp_outside[k]);
            assert_eq!(applied.class(ku), proposal.class(ku));
        }

        // changing any footprint bit causes apply_suggestions to fail without mutating self
        let mut mismatch = proposal.clone();
        let flip = rng.usize(total_keys);
        mismatch.set_suggestion(flip as u32, Class::Unassessed, !exp_outside[flip]);
        let before = applied.clone();
        assert!(applied.apply_suggestions(&mismatch).is_err());
        assert_eq!(applied, before);

        // clear_suggestions clears class only, preserving overrides and footprint
        applied.clear_suggestions();
        assert!(!applied.assessed());
        for k in 0..total_keys {
            let ku = k as u32;
            assert_eq!(applied.class(ku), Class::Unassessed);
            assert_eq!(applied.decision(ku), exp_decision[k]);
            assert_eq!(applied.outside(ku), exp_outside[k]);
        }

        // invalid bytes: high bits, conflicting manual bits, or manual override on air
        let mut bad = s.bytes().to_vec();
        let idx = rng.usize(total_keys);
        bad[idx] |= 0x20;
        assert!(Selection::decode(bad, &v).is_err());

        let mut both_manual = s.bytes().to_vec();
        both_manual[idx] = (both_manual[idx] & !24) | 24;
        assert!(Selection::decode(both_manual, &v).is_err());

        if let Some(air_key) = expanded
            .iter()
            .position(|&slot| v.palette[slot as usize].air())
        {
            let mut air_edit = s.bytes().to_vec();
            air_edit[air_key] = (air_edit[air_key] & !24) | 8;
            assert!(
                Selection::decode(air_edit, &v).is_err(),
                "seed={seed} case={case} air edit accepted at {air_key}"
            );
        }
    }
}

#[test]
fn models_encode_decode_round_trip_and_reject_corrupt_bytes() {
    let (mut rng, seed) = Rng::seeded(5);
    for case in 0..100 {
        let v = sample_volume(&mut rng, 10);
        let face_count = rng.usize(12) + 1;
        let faces: Vec<_> = (0..face_count)
            .map(|_| {
                std::array::from_fn(|_| {
                    std::array::from_fn(|_| rng.range_i32(-100, 100) as f32 * 0.25)
                })
            })
            .collect();
        let make_shape = |rng: &mut Rng| {
            let a = rng.usize(face_count + 1) as u32;
            let b = rng.usize(face_count + 1) as u32;
            Shape {
                start: a.min(b),
                end: a.max(b),
                opaque: rng.u8() & 63,
                liquid: rng.u8() & 3,
                level: rng.u8() & 7,
                join: rng.next() as u16,
                missing: rng.bool(),
            }
        };
        let states = (0..v.palette.len()).map(|_| make_shape(&mut rng)).collect();
        let mut extras = Vec::new();
        for (i, d) in v.decorations.iter().enumerate() {
            if rng.bool() {
                extras.push(Detail {
                    shape: make_shape(&mut rng),
                    key: v.decoration_key(i),
                    anchor: v.bounds.offset(d.anchor),
                });
            }
        }
        let rows = rng.usize(3) + 1;
        let pixels = vec![rng.u8(); rows * ATLAS_WIDTH * 4];
        let mut names = BTreeMap::new();
        names.insert("minecraft:stone".into(), "Stone".into());
        let models = Models {
            names,
            faces,
            states,
            extras,
            pixels,
        };
        let encoded = models
            .encode()
            .unwrap_or_else(|e| panic!("seed={seed} case={case}: {e}"));
        let decoded =
            Models::decode(&encoded, &v).unwrap_or_else(|e| panic!("seed={seed} case={case}: {e}"));
        assert_eq!(decoded.names, models.names);
        assert_eq!(decoded.faces, models.faces);
        assert_eq!(decoded.pixels, models.pixels);
        assert_eq!(decoded.states.len(), models.states.len());
        assert_eq!(decoded.extras.len(), models.extras.len());

        // icons decode succeeds iff extras is empty
        assert_eq!(
            Models::icons(&encoded, v.palette.len()).is_ok(),
            models.extras.is_empty(),
            "seed={seed} case={case}"
        );

        // any truncation (including whole missing texture rows) or trailing data must fail cleanly
        let cut = rng.usize(encoded.len());
        assert!(
            Models::decode(&encoded[..cut], &v).is_err(),
            "seed={seed} case={case} cut={cut}"
        );
        if models.pixels.len() >= 2 * ATLAS_WIDTH * 4 {
            assert!(
                Models::decode(&encoded[..encoded.len() - ATLAS_WIDTH * 4], &v).is_err(),
                "seed={seed} case={case} missing full texture row accepted"
            );
        }
        let mut extra_row = encoded.clone();
        extra_row.resize(encoded.len() + ATLAS_WIDTH * 4, 255);
        assert!(Models::decode(&extra_row, &v).is_err());
        let mut unaligned = encoded.clone();
        unaligned.push(1);
        assert!(Models::decode(&unaligned, &v).is_err());
    }
}

#[test]
fn title_validation_matches_trimmed_length_and_control_rules() {
    let (mut rng, seed) = Rng::seeded(6);
    let alphabet = [
        'a', 'Z', '0', ' ', '\t', '\n', '\r', '\0', 'é', '中', '🏰', '-', '_', '.',
    ];
    for case in 0..400 {
        let len = rng.usize(120);
        let s: String = (0..len)
            .map(|_| alphabet[rng.usize(alphabet.len())])
            .collect();
        let trimmed = s.trim();
        let valid = !trimmed.is_empty()
            && trimmed.chars().count() <= 100
            && !trimmed.chars().any(char::is_control);
        assert_eq!(
            title(&s),
            if valid {
                Ok(trimmed)
            } else {
                Err("Use a name with 1 to 100 characters on one line.")
            },
            "seed={seed} case={case} input={s:?}"
        );
    }
}
