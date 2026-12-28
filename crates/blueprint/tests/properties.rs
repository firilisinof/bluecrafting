use std::collections::BTreeMap;

use blueprint::{
    ATLAS_WIDTH, BOTTOM, Bounds, Class, Decoration, Detail, MAX_BLOCKS, MAX_CHUNKS, Models,
    Occupied, Position, Selection, Shape, State, TOP, Volume, WORLD_LIMIT, title,
};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};

fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x5e3d_b10c_c2a7_9411)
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

fn anchor_coord(max_edge: i32) -> impl Strategy<Value = i32> {
    let hi = WORLD_LIMIT - max_edge;
    prop_oneof![
        -32i32..=32,
        -20i32..=-1,
        -WORLD_LIMIT..=(-WORLD_LIMIT + 64).min(hi),
        (hi - 64).max(-WORLD_LIMIT)..=hi,
        -512i32..=512,
        -100_000i32..=100_000,
    ]
    .prop_map(move |v| v.clamp(-WORLD_LIMIT, hi))
}

fn small_bounds(max_edge: i32) -> impl Strategy<Value = Bounds> {
    (
        anchor_coord(max_edge),
        BOTTOM..=(TOP - max_edge),
        anchor_coord(max_edge),
        0i32..=max_edge,
        0i32..=max_edge,
        0i32..=max_edge,
    )
        .prop_map(|(x0, y0, z0, dx, dy, dz)| Bounds {
            min: [x0, y0, z0],
            max: [x0 + dx, y0 + dy, z0 + dz],
        })
}

#[derive(Clone, Debug)]
struct PaletteEntrySpec {
    name_idx: usize,
    with_facing: bool,
}

#[derive(Clone, Debug)]
struct DecorationSpec {
    kind_idx: usize,
    anchor_raw: u32,
    yaw: i32,
    with_item: bool,
}

#[derive(Clone, Debug)]
struct VolumeSpec {
    bounds: Bounds,
    extras: Vec<PaletteEntrySpec>,
    section_uniform: Vec<bool>,
    section_values: Vec<u16>,
    decorations: Vec<DecorationSpec>,
}

impl VolumeSpec {
    fn build(&self) -> Volume {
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
        for (i, spec) in self.extras.iter().enumerate() {
            let mut properties = BTreeMap::new();
            if spec.with_facing {
                properties.insert(
                    "facing".into(),
                    ["north", "east", "south", "west"][i % 4].into(),
                );
            }
            palette.push(State {
                name: names[spec.name_idx % names.len()].into(),
                properties,
            });
        }
        let p_len = palette.len() as u16;
        let bounds = self.bounds.validate().unwrap();
        let mut cursor = 0usize;
        let mut next_val = || {
            let v = self.section_values[cursor % self.section_values.len()] % p_len;
            cursor += 1;
            v
        };
        let mut sections = Vec::with_capacity(bounds.sections().volume() as usize);
        for slot in 0..bounds.sections().volume() {
            let count = bounds.section(slot).volume() as usize;
            let uniform = self.section_uniform[slot as usize % self.section_uniform.len()];
            if uniform || count == 1 {
                sections.push(vec![next_val()]);
            } else {
                sections.push((0..count).map(|_| next_val()).collect());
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
        let vol = bounds.volume();
        let decorations = self
            .decorations
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let anchor = bounds.point(d.anchor_raw % vol);
                let mut details = BTreeMap::new();
                if d.with_item {
                    details.insert("Item".into(), r#"{"id":"minecraft:diamond"}"#.into());
                }
                Decoration {
                    id: format!("dec-{i}"),
                    kind: kinds[d.kind_idx % kinds.len()].into(),
                    anchor,
                    position: anchor.map(|c| f64::from(c) + 0.5),
                    rotation: [d.yaw as f32, 0.0],
                    details,
                }
            })
            .collect();
        let v = Volume {
            bounds,
            palette,
            decorations,
            sections,
        };
        v.validate().unwrap();
        v
    }
}

fn volume_spec(max_edge: i32) -> impl Strategy<Value = VolumeSpec> {
    let entry = (0usize..8, any::<bool>()).prop_map(|(name_idx, with_facing)| PaletteEntrySpec {
        name_idx,
        with_facing,
    });
    let dec = (0usize..6, 0u32..8192, -180i32..=180, any::<bool>()).prop_map(
        |(kind_idx, anchor_raw, yaw, with_item)| DecorationSpec {
            kind_idx,
            anchor_raw,
            yaw,
            with_item,
        },
    );
    (
        small_bounds(max_edge),
        prop::collection::vec(entry, 0..=6),
        prop::collection::vec(any::<bool>(), 1..=16),
        prop::collection::vec(0u16..16, 1..=128),
        prop::collection::vec(dec, 0..=7),
    )
        .prop_map(
            |(bounds, extras, section_uniform, section_values, decorations)| VolumeSpec {
                bounds,
                extras,
                section_uniform,
                section_values,
                decorations,
            },
        )
}

#[derive(Clone, Debug)]
enum SelectionOp {
    Suggest {
        key_raw: usize,
        class_idx: usize,
        outside: bool,
    },
    Override {
        key_raw: usize,
        decision: Option<bool>,
    },
}

fn selection_op() -> impl Strategy<Value = SelectionOp> {
    prop_oneof![
        (0usize..4096, 0usize..4, any::<bool>()).prop_map(|(key_raw, class_idx, outside)| {
            SelectionOp::Suggest {
                key_raw,
                class_idx,
                outside,
            }
        }),
        (
            0usize..4096,
            prop_oneof![Just(None), Just(Some(false)), Just(Some(true))],
        )
            .prop_map(|(key_raw, decision)| SelectionOp::Override { key_raw, decision }),
    ]
}

fn extreme_bounds() -> impl Strategy<Value = Bounds> {
    let general = (
        (-WORLD_LIMIT - 20)..=(WORLD_LIMIT + 20),
        (BOTTOM - 5)..=(TOP + 5),
        (-WORLD_LIMIT - 20)..=(WORLD_LIMIT + 20),
        any::<bool>(),
        -5i32..=2000,
        (-WORLD_LIMIT - 20)..=(WORLD_LIMIT + 20),
        -5i32..=400,
        any::<bool>(),
        -5i32..=2000,
        (-WORLD_LIMIT - 20)..=(WORLD_LIMIT + 20),
    )
        .prop_map(|(x0, y0, z0, rel_x, dx, x1, dy, rel_z, dz, z1)| Bounds {
            min: [x0, y0, z0],
            max: [
                if rel_x { x0.saturating_add(dx) } else { x1 },
                y0.saturating_add(dy),
                if rel_z { z0.saturating_add(dz) } else { z1 },
            ],
        });
    // exercise exact MAX_BLOCKS (500 * 320 * 400 = 64,000,000) and MAX_CHUNKS (64 * 64 = 4,096) limits
    let near_max_blocks = (-1i32..=1, -1i32..=1).prop_map(|(dw, dd)| Bounds {
        min: [0, BOTTOM, 0],
        max: [499 + dw, BOTTOM + 319, 399 + dd],
    });
    let near_max_chunks = (-1i32..=1, -1i32..=1).prop_map(|(dx, dz)| Bounds {
        min: [0, 0, 0],
        max: [64 * 16 - 1 + dx, 0, 64 * 16 - 1 + dz],
    });
    prop_oneof![
        8 => general,
        1 => near_max_blocks,
        1 => near_max_chunks,
    ]
}

proptest! {
    #![proptest_config(prop_config(512, 1))]

    #[test]
    fn bounds_coordinate_bijection_and_section_partition(b in small_bounds(22)) {
        prop_assert_eq!(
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
            )
        );
        prop_assert_eq!(b.validate(), Ok(b));

        let [w, h, d] = b.size();
        prop_assert_eq!(b.volume(), w * h * d);
        prop_assert_eq!(b.sections().size(), b.section_counts());

        for key in 0..b.volume() {
            let p = b.point(key);
            prop_assert!(b.contains(p), "key={} p={:?}", key, p);
            prop_assert_eq!(b.key(p), Some(key));
            prop_assert_eq!(b.offset(p), key);
        }

        for axis in 0..3 {
            let mut below = b.min;
            below[axis] = below[axis].saturating_sub(1);
            if below[axis] < b.min[axis] {
                prop_assert!(!b.contains(below));
                prop_assert_eq!(b.key(below), None);
            }
            let mut above = b.max;
            above[axis] = above[axis].saturating_add(1);
            if above[axis] > b.max[axis] {
                prop_assert!(!b.contains(above));
                prop_assert_eq!(b.key(above), None);
            }
        }

        let mut seen = vec![0u8; b.volume() as usize];
        let mut total = 0u32;
        for slot in 0..b.sections().volume() {
            let sec = b.section(slot);
            prop_assert_eq!(sec.validate(), Ok(sec));
            for axis in 0..3 {
                prop_assert_eq!(sec.min[axis].div_euclid(16), sec.max[axis].div_euclid(16));
            }
            total += sec.volume();
            for local in 0..sec.volume() {
                let p = sec.point(local);
                let key = b.key(p).expect("section point outside crop");
                seen[key as usize] += 1;
            }
        }
        prop_assert_eq!(total, b.volume());
        prop_assert!(seen.iter().all(|&c| c == 1));
    }
}

proptest! {
    #![proptest_config(prop_config(1024, 2))]

    #[test]
    fn bounds_validation_matches_limits_across_extremes(b in extreme_bounds()) {
        let height_ok = b.min[1] >= BOTTOM && b.max[1] <= TOP && b.min[1] <= b.max[1];
        let horiz_ok = [0, 2]
            .into_iter()
            .all(|i| b.min[i] >= -WORLD_LIMIT && b.max[i] <= WORLD_LIMIT && b.min[i] <= b.max[i]);
        let expected_ok = if height_ok && horiz_ok {
            let [w, h, d] = b.size();
            let [sx, _, sz] = b.section_counts();
            u64::from(w) * u64::from(h) * u64::from(d) <= MAX_BLOCKS
                && u64::from(sx) * u64::from(sz) <= MAX_CHUNKS
        } else {
            false
        };
        prop_assert_eq!(b.validate().is_ok(), expected_ok, "bounds={:?}", b);
    }

    #[test]
    fn title_validation_matches_trimmed_length_and_control_rules(
        chars in prop::collection::vec(
            prop::sample::select(vec![
                'a', 'Z', '0', ' ', '\t', '\n', '\r', '\0', 'é', '中', '🏰', '-', '_', '.',
            ]),
            0..=115,
        )
    ) {
        let s: String = chars.into_iter().collect();
        let trimmed = s.trim();
        let valid = !trimmed.is_empty()
            && trimmed.chars().count() <= 100
            && !trimmed.chars().any(char::is_control);
        prop_assert_eq!(
            title(&s),
            if valid {
                Ok(trimmed)
            } else {
                Err("Use a name with 1 to 100 characters on one line.")
            }
        );
    }
}

proptest! {
    #![proptest_config(prop_config(256, 3))]

    #[test]
    fn volume_encode_decode_expand_and_rows_round_trip(spec in volume_spec(18)) {
        let v = spec.build();
        let bytes = v.encode().unwrap();
        let decoded = Volume::decode(&bytes).unwrap();
        prop_assert_eq!(&decoded, &v);

        for cut in [0, 1, 3, 4, bytes.len() / 2, bytes.len() - 1] {
            prop_assert!(Volume::decode(&bytes[..cut]).is_err(), "cut={}", cut);
        }
        let mut extended = bytes.clone();
        extended.push(0);
        prop_assert!(Volume::decode(&extended).is_err());

        let expanded = v.expand();
        prop_assert_eq!(expanded.len(), v.bounds.volume() as usize);
        let mut brute_nonempty = v.decorations.iter().filter(|d| !d.attached()).count() as u32;
        for (key, &slot) in expanded.iter().enumerate() {
            let p = v.bounds.point(key as u32);
            let state = v.at(p).expect("point inside bounds");
            prop_assert_eq!(state, &v.palette[slot as usize]);
            prop_assert_eq!(v.identifier(key as u32), Some(state.name.as_str()));
            if !state.air() {
                brute_nonempty += 1;
            }
        }
        prop_assert_eq!(v.nonempty_count(), brute_nonempty);

        for (i, d) in v.decorations.iter().enumerate() {
            let dk = v.decoration_key(i);
            prop_assert_eq!(v.anchor(dk), Some(d.anchor));
            if !d.attached() {
                prop_assert_eq!(v.identifier(dk), Some(d.kind.as_str()));
            }
        }

        let [w, h, d] = v.bounds.size();
        let plane = (w * d) as usize;
        for layer in [0, h / 2, h - 1] {
            let mut visited = vec![0u8; plane];
            v.try_visit_rows(Some(layer), |start, width, row| -> Result<(), ()> {
                for i in 0..width {
                    let key = start as usize + i;
                    let slot = row[if row.len() == 1 { 0 } else { i }];
                    assert_eq!(expanded[key], slot);
                    let offset = key - layer as usize * plane;
                    visited[offset] += 1;
                }
                Ok(())
            })
            .unwrap();
            prop_assert!(visited.iter().all(|&c| c == 1));
        }
        let mut out_of_range = 0usize;
        v.try_visit_rows(Some(h), |_, _, _| -> Result<(), ()> {
            out_of_range += 1;
            Ok(())
        })
        .unwrap();
        prop_assert_eq!(out_of_range, 0);
    }

    #[test]
    fn selection_masks_decode_and_occupied_invariants(
        spec in volume_spec(16),
        ops in prop::collection::vec(selection_op(), 0..=40),
        same_proposal in any::<bool>(),
        proposal_classes in prop::collection::vec(0usize..4, 1..=64),
        flip_raw in 0usize..4096,
        bad_raw in 0usize..4096,
    ) {
        let classes = [
            Class::Unassessed,
            Class::Construction,
            Class::Terrain,
            Class::Uncertain,
        ];
        let v = spec.build();
        let expanded = v.expand();
        let total_keys = v.bounds.volume() as usize + v.decorations.len();
        let mut s = Selection::new(&v);
        let mut exp_class = vec![Class::Unassessed; total_keys];
        let mut exp_outside = vec![false; total_keys];
        let mut exp_decision = vec![None::<bool>; total_keys];

        let editable = |k: usize| -> bool {
            if k < expanded.len() {
                !v.palette[expanded[k] as usize].air()
            } else {
                !v.decorations[k - expanded.len()].attached()
            }
        };

        for op in ops {
            match op {
                SelectionOp::Suggest {
                    key_raw,
                    class_idx,
                    outside,
                } => {
                    let k = key_raw % total_keys;
                    if k >= expanded.len() && v.decorations[k - expanded.len()].attached() {
                        continue;
                    }
                    let class = classes[class_idx];
                    s.set_suggestion(k as u32, class, outside);
                    exp_class[k] = class;
                    exp_outside[k] = outside;
                }
                SelectionOp::Override { key_raw, decision } => {
                    let k = key_raw % total_keys;
                    if editable(k) {
                        s.set_override(k as u32, decision);
                        exp_decision[k] = decision;
                    }
                }
            }
        }

        for k in 0..total_keys {
            let ku = k as u32;
            prop_assert_eq!(s.class(ku), exp_class[k]);
            prop_assert_eq!(s.outside(ku), exp_outside[k]);
            prop_assert_eq!(s.decision(ku), exp_decision[k]);
            let want_included = match exp_decision[k] {
                Some(b) => b,
                None => !exp_outside[k] && exp_class[k] != Class::Terrain,
            };
            prop_assert_eq!(s.included(ku), want_included);
        }
        prop_assert_eq!(
            s.assessed(),
            exp_class.iter().any(|&c| c != Class::Unassessed)
        );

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
        prop_assert_eq!(s.occupied(&v), expected_occupied);
        prop_assert_eq!(Selection::decode(s.bytes().to_vec(), &v), Ok(s.clone()));

        // exercise both identical and differing proposals so unchanged returns Ok(false)
        let mut proposal = Selection::new(&v);
        let mut any_class_diff = false;
        for k in 0..total_keys {
            let class = if same_proposal {
                exp_class[k]
            } else if k >= expanded.len() && v.decorations[k - expanded.len()].attached() {
                Class::Unassessed
            } else {
                classes[proposal_classes[k % proposal_classes.len()]]
            };
            proposal.set_suggestion(k as u32, class, exp_outside[k]);
            if class != exp_class[k] {
                any_class_diff = true;
            }
        }
        let mut applied = s.clone();
        prop_assert_eq!(applied.apply_suggestions(&proposal), Ok(any_class_diff));
        for k in 0..total_keys {
            let ku = k as u32;
            prop_assert_eq!(applied.decision(ku), exp_decision[k]);
            prop_assert_eq!(applied.outside(ku), exp_outside[k]);
            prop_assert_eq!(applied.class(ku), proposal.class(ku));
        }

        let mut mismatch = proposal.clone();
        let flip = flip_raw % total_keys;
        mismatch.set_suggestion(flip as u32, Class::Unassessed, !exp_outside[flip]);
        let before = applied.clone();
        prop_assert!(applied.apply_suggestions(&mismatch).is_err());
        prop_assert_eq!(&applied, &before);

        applied.clear_suggestions();
        prop_assert!(!applied.assessed());
        for k in 0..total_keys {
            let ku = k as u32;
            prop_assert_eq!(applied.class(ku), Class::Unassessed);
            prop_assert_eq!(applied.decision(ku), exp_decision[k]);
            prop_assert_eq!(applied.outside(ku), exp_outside[k]);
        }

        let idx = bad_raw % total_keys;
        let mut bad = s.bytes().to_vec();
        bad[idx] |= 0x20;
        prop_assert!(Selection::decode(bad, &v).is_err());

        let mut both_manual = s.bytes().to_vec();
        both_manual[idx] = (both_manual[idx] & !24) | 24;
        prop_assert!(Selection::decode(both_manual, &v).is_err());

        if let Some(air_key) = expanded
            .iter()
            .position(|&slot| v.palette[slot as usize].air())
        {
            let mut air_edit = s.bytes().to_vec();
            air_edit[air_key] = (air_edit[air_key] & !24) | 8;
            prop_assert!(Selection::decode(air_edit, &v).is_err());
        }
    }

    #[test]
    fn models_encode_decode_round_trip_and_reject_corrupt_bytes(
        spec in volume_spec(10),
        face_count in 1usize..=12,
        face_vals in prop::collection::vec(-100i32..=100, 1..=32),
        shape_seeds in prop::collection::vec((0u32..32, 0u32..32, 0u8..64, 0u8..4, 0u8..8, any::<u16>(), any::<bool>()), 1..=16),
        include_extras in prop::collection::vec(any::<bool>(), 1..=8),
        rows in 1usize..=3,
        pixel_fill in any::<u8>(),
        cut_raw in 0usize..65536,
    ) {
        let v = spec.build();
        let mut fi = 0usize;
        let faces: Vec<_> = (0..face_count)
            .map(|_| {
                std::array::from_fn(|_| {
                    std::array::from_fn(|_| {
                        let val = face_vals[fi % face_vals.len()] as f32 * 0.25;
                        fi += 1;
                        val
                    })
                })
            })
            .collect();
        let make_shape = |i: usize| {
            let (a, b, opaque, liquid, level, join, missing) = shape_seeds[i % shape_seeds.len()];
            let lo = a % (face_count as u32 + 1);
            let hi = b % (face_count as u32 + 1);
            Shape {
                start: lo.min(hi),
                end: lo.max(hi),
                opaque,
                liquid,
                level,
                join,
                missing,
            }
        };
        let states = (0..v.palette.len()).map(&make_shape).collect();
        let mut extras = Vec::new();
        for (i, d) in v.decorations.iter().enumerate() {
            if include_extras[i % include_extras.len()] {
                extras.push(Detail {
                    shape: make_shape(v.palette.len() + i),
                    key: v.decoration_key(i),
                    anchor: v.bounds.offset(d.anchor),
                });
            }
        }
        let pixels = vec![pixel_fill; rows * ATLAS_WIDTH * 4];
        let mut names = BTreeMap::new();
        names.insert("minecraft:stone".into(), "Stone".into());
        let models = Models {
            names,
            faces,
            states,
            extras,
            pixels,
        };
        let encoded = models.encode().unwrap();
        let decoded = Models::decode(&encoded, &v).unwrap();
        prop_assert_eq!(&decoded.names, &models.names);
        prop_assert_eq!(&decoded.faces, &models.faces);
        prop_assert_eq!(&decoded.pixels, &models.pixels);
        prop_assert_eq!(decoded.states.len(), models.states.len());
        prop_assert_eq!(decoded.extras.len(), models.extras.len());

        prop_assert_eq!(
            Models::icons(&encoded, v.palette.len()).is_ok(),
            models.extras.is_empty()
        );

        let cut = cut_raw % encoded.len();
        prop_assert!(Models::decode(&encoded[..cut], &v).is_err(), "cut={}", cut);
        if models.pixels.len() >= 2 * ATLAS_WIDTH * 4 {
            prop_assert!(Models::decode(&encoded[..encoded.len() - ATLAS_WIDTH * 4], &v).is_err());
        }
        let mut extra_row = encoded.clone();
        extra_row.resize(encoded.len() + ATLAS_WIDTH * 4, 255);
        prop_assert!(Models::decode(&extra_row, &v).is_err());
        let mut unaligned = encoded.clone();
        unaligned.push(1);
        prop_assert!(Models::decode(&unaligned, &v).is_err());
    }
}
