use std::collections::{BTreeMap, BTreeSet, VecDeque};

use blueprint::{Bounds, Class, Decoration, Position, Selection, State, Volume, WORLD_LIMIT};
use extraction::{
    detect,
    history::{Edit, History},
    polygon::{self, Point},
    tools::{Match, Targets, Wand, Work},
};

struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x4a1e_73b0_9c52_d81f)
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

// independent exact winding-number and boundary oracle in i128 arithmetic
fn cross128(a: Point, b: Point, p: Point) -> i128 {
    let ax = i128::from(a[0]);
    let az = i128::from(a[1]);
    let bx = i128::from(b[0]);
    let bz = i128::from(b[1]);
    let px = i128::from(p[0]);
    let pz = i128::from(p[1]);
    (bx - ax) * (pz - az) - (bz - az) * (px - ax)
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    cross128(a, b, p) == 0
        && (a[0].min(b[0])..=a[0].max(b[0])).contains(&p[0])
        && (a[1].min(b[1])..=a[1].max(b[1])).contains(&p[1])
}

fn oracle_contains(points: &[Point], p: Point) -> bool {
    let mut winding = 0i32;
    let n = points.len();
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        if on_segment(a, b, p) {
            return true;
        }
        if a[1] <= p[1] {
            if b[1] > p[1] && cross128(a, b, p) > 0 {
                winding += 1;
            }
        } else if b[1] <= p[1] && cross128(a, b, p) < 0 {
            winding -= 1;
        }
    }
    winding != 0
}

// build a guaranteed-simple star-shaped polygon (often concave, with optional collinear points)
fn random_simple_polygon(rng: &mut Rng) -> Vec<Point> {
    let base_x = match rng.usize(5) {
        0 => rng.range_i32(-24, 24),
        1 => rng.range_i32(-WORLD_LIMIT + 30, -WORLD_LIMIT + 80),
        2 => rng.range_i32(WORLD_LIMIT - 80, WORLD_LIMIT - 30),
        _ => rng.range_i32(-200, 200),
    };
    let base_z = rng.range_i32(-200, 200);
    let radius = rng.range_i32(3, 14);

    // generate candidate vertices around the origin and order by polar angle
    let mut raw: Vec<Point> = Vec::new();
    let target = rng.usize(10) + 3;
    for _ in 0..target * 4 {
        let dx = rng.range_i32(-radius, radius);
        let dz = rng.range_i32(-radius, radius);
        if dx == 0 && dz == 0 {
            continue;
        }
        // drop points that share an angle ray with an existing point so the star polygon is simple
        let same_ray = raw.iter().any(|&[ox, oz]| {
            i64::from(ox) * i64::from(dz) == i64::from(oz) * i64::from(dx)
                && (i64::from(ox) * i64::from(dx) + i64::from(oz) * i64::from(dz)) > 0
        });
        if !same_ray {
            raw.push([dx, dz]);
            if raw.len() == target {
                break;
            }
        }
    }
    raw.sort_by(|a, b| {
        let ang_a = f64::from(a[1]).atan2(f64::from(a[0]));
        let ang_b = f64::from(b[1]).atan2(f64::from(b[0]));
        ang_a.total_cmp(&ang_b)
    });

    let mut pts: Vec<Point> = raw
        .into_iter()
        .map(|[dx, dz]| [base_x + dx, base_z + dz])
        .collect();

    // optionally inject a collinear midpoint on an edge to exercise collinear vertices
    if pts.len() >= 3 && rng.bool() {
        let i = rng.usize(pts.len());
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        if (a[0] + b[0]) % 2 == 0 && (a[1] + b[1]) % 2 == 0 {
            let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
            if mid != a && mid != b && !pts.contains(&mid) {
                pts.insert(i + 1, mid);
            }
        }
    }
    pts
}

// build a random axis-aligned orthogonal concave polygon (horizontal shelves and notches)
fn random_orthogonal_polygon(rng: &mut Rng) -> Vec<Point> {
    let x0 = rng.range_i32(-30, 30);
    let z0 = rng.range_i32(-30, 30);
    let w = rng.range_i32(6, 16);
    let d = rng.range_i32(6, 16);
    let cut_x = rng.range_i32(2, w - 3);
    let cut_x2 = rng.range_i32(cut_x + 1, w - 2);
    let notch = rng.range_i32(2, d - 2);
    match rng.usize(3) {
        // top U-notch
        0 => vec![
            [x0, z0],
            [x0 + w, z0],
            [x0 + w, z0 + d],
            [x0 + cut_x2, z0 + d],
            [x0 + cut_x2, z0 + notch],
            [x0 + cut_x, z0 + notch],
            [x0 + cut_x, z0 + d],
            [x0, z0 + d],
        ],
        // bottom U-notch
        1 => vec![
            [x0, z0],
            [x0 + cut_x, z0],
            [x0 + cut_x, z0 + notch],
            [x0 + cut_x2, z0 + notch],
            [x0 + cut_x2, z0],
            [x0 + w, z0],
            [x0 + w, z0 + d],
            [x0, z0 + d],
        ],
        // stepped shelf
        _ => vec![
            [x0, z0],
            [x0 + w, z0],
            [x0 + w, z0 + notch],
            [x0 + cut_x2, z0 + notch],
            [x0 + cut_x2, z0 + d],
            [x0 + cut_x, z0 + d],
            [x0 + cut_x, z0 + notch],
            [x0, z0 + notch],
        ],
    }
}

#[test]
fn polygon_masks_match_exact_winding_oracle_and_symmetry() {
    let (mut rng, seed) = Rng::seeded(10);
    let mut tested = 0usize;
    for case in 0..400 {
        let points = if case % 3 == 0 {
            random_orthogonal_polygon(&mut rng)
        } else {
            random_simple_polygon(&mut rng)
        };
        let Some([lo, hi]) = polygon::corners(&points) else {
            continue;
        };
        let y0 = rng.range_i32(-18, 2);
        let y1 = y0 + rng.range_i32(0, 3);
        let bounds = Bounds::from_corners(lo, hi, y0, y1);
        if polygon::validate(bounds, &points).is_err() {
            continue;
        }
        tested += 1;
        let mask = polygon::mask(bounds, &points)
            .unwrap_or_else(|e| panic!("seed={seed} case={case} points={points:?}: {e}"));
        let [w, _, d] = bounds.size();
        assert_eq!(mask.len(), (w * d) as usize);

        for dz in 0..d {
            for dx in 0..w {
                let p = [bounds.min[0] + dx as i32, bounds.min[2] + dz as i32];
                let expected = oracle_contains(&points, p);
                let got = mask[(dz * w + dx) as usize];
                assert_eq!(
                    got, expected,
                    "seed={seed} case={case} p={p:?} points={points:?}"
                );
            }
        }

        // rotating and reversing the vertex list must produce the exact same mask
        let mut rotated = points.clone();
        let shift = rng.usize(rotated.len());
        rotated.rotate_left(shift);
        assert_eq!(
            polygon::mask(bounds, &rotated).unwrap(),
            mask,
            "seed={seed} case={case} rotated={rotated:?}"
        );
        rotated.reverse();
        assert_eq!(
            polygon::mask(bounds, &rotated).unwrap(),
            mask,
            "seed={seed} case={case} reversed={rotated:?}"
        );

        // translation across zero and section seams must preserve the mask
        let tx = rng.range_i32(-100, 100);
        let tz = rng.range_i32(-100, 100);
        let shifted: Vec<Point> = points.iter().map(|&[x, z]| [x + tx, z + tz]).collect();
        let [slo, shi] = polygon::corners(&shifted).unwrap();
        let sbounds = Bounds::from_corners(slo, shi, y0, y1);
        if sbounds.validate().is_ok() {
            assert_eq!(
                polygon::mask(sbounds, &shifted).unwrap(),
                mask,
                "seed={seed} case={case} shifted={shifted:?}"
            );
        }

        // polygon::selection marks every layer and free decorations identically to mask
        let dec_anchor = bounds.point(rng.usize(bounds.volume() as usize) as u32);
        let volume = Volume {
            bounds,
            palette: vec![State {
                name: "minecraft:air".into(),
                properties: BTreeMap::new(),
            }],
            decorations: vec![
                Decoration {
                    id: "free".into(),
                    kind: "minecraft:item_frame".into(),
                    anchor: dec_anchor,
                    position: dec_anchor.map(f64::from),
                    rotation: [0.; 2],
                    details: BTreeMap::new(),
                },
                Decoration {
                    id: "att".into(),
                    kind: "minecraft:sign".into(),
                    anchor: dec_anchor,
                    position: dec_anchor.map(f64::from),
                    rotation: [0.; 2],
                    details: BTreeMap::new(),
                },
            ],
            sections: vec![vec![0]; bounds.sections().volume() as usize],
        };
        let sel = polygon::selection(&volume, &points).unwrap();
        let plane = w * d;
        for k in 0..bounds.volume() {
            assert_eq!(
                sel.outside(k),
                !mask[(k % plane) as usize],
                "seed={seed} case={case} k={k}"
            );
            assert_eq!(sel.included(k), mask[(k % plane) as usize]);
        }
        let free_key = volume.decoration_key(0);
        let anchor_plane = (bounds.offset(dec_anchor) % plane) as usize;
        assert_eq!(sel.outside(free_key), !mask[anchor_plane]);
        assert_eq!(sel.bytes()[bounds.volume() as usize + 1], 0);
        assert_eq!(Selection::decode(sel.bytes().to_vec(), &volume), Ok(sel));
    }
    assert!(tested >= 250, "too few valid polygons generated: {tested}");
}

#[test]
fn polygon_rejects_self_crossing_quads_and_wrong_bounds() {
    let (mut rng, seed) = Rng::seeded(11);
    for case in 0..200 {
        let x0 = rng.range_i32(-40, 40);
        let z0 = rng.range_i32(-40, 40);
        let w = rng.range_i32(2, 20);
        let d = rng.range_i32(2, 20);
        // bowtie quadrilateral crosses itself
        let bowtie = [[x0, z0], [x0 + w, z0 + d], [x0 + w, z0], [x0, z0 + d]];
        let bounds = Bounds::from_corners([x0, z0], [x0 + w, z0 + d], 0, 0);
        assert!(
            polygon::validate(bounds, &bowtie).is_err(),
            "seed={seed} case={case} bowtie={bowtie:?}"
        );

        // valid rectangle with mismatched bounds must fail
        let rect = [[x0, z0], [x0 + w, z0], [x0 + w, z0 + d], [x0, z0 + d]];
        let wrong = Bounds::from_corners([x0, z0], [x0 + w + 1, z0 + d], 0, 0);
        assert!(
            polygon::validate(wrong, &rect).is_err(),
            "seed={seed} case={case}"
        );
    }
}

fn random_tool_volume(rng: &mut Rng) -> Volume {
    let x0 = rng.range_i32(-18, 2);
    let y0 = rng.range_i32(-18, 2);
    let z0 = rng.range_i32(-18, 2);
    let bounds = Bounds {
        min: [x0, y0, z0],
        max: [
            x0 + rng.range_i32(2, 6),
            y0 + rng.range_i32(1, 4),
            z0 + rng.range_i32(2, 6),
        ],
    }
    .validate()
    .unwrap();
    let palette = [
        ("air", None),
        ("stone_bricks", None),
        ("stone_brick_stairs", Some(("facing", "east"))),
        ("stone_brick_stairs", Some(("facing", "west"))),
        ("stone_brick_slab", None),
        ("oak_planks", None),
        ("oak_stairs", None),
        ("short_grass", None),
        ("water", None),
        ("glass", None),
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
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|_| {
                    if rng.usize(4) == 0 {
                        0
                    } else {
                        rng.usize(palette.len()) as u16
                    }
                })
                .collect()
        })
        .collect();
    let mut decorations = Vec::new();
    for i in 0..rng.usize(5) {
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
            rotation: [0.; 2],
            details: BTreeMap::new(),
        });
    }
    let v = Volume {
        bounds,
        palette,
        decorations,
        sections,
    };
    v.validate().unwrap();
    v
}

#[test]
fn history_random_walks_match_snapshot_model_across_suggestion_updates() {
    let (mut rng, seed) = Rng::seeded(12);
    let classes = [
        Class::Unassessed,
        Class::Construction,
        Class::Terrain,
        Class::Uncertain,
    ];
    for case in 0..40 {
        let v = random_tool_volume(&mut rng);
        let cells = v.expand();
        let total = v.bounds.volume() as usize + v.decorations.len();
        let editable: Vec<u32> = (0..total as u32)
            .filter(|&k| {
                if (k as usize) < cells.len() {
                    !v.palette[cells[k as usize] as usize].air()
                } else {
                    !v.decorations[k as usize - cells.len()].attached()
                }
            })
            .collect();
        if editable.is_empty() {
            continue;
        }

        let mut selection = Selection::new(&v);
        let mut history = History::default();
        // reference stack of manual decisions: undo_stack[cursor] is current state
        let mut snapshots: Vec<Vec<Option<bool>>> = vec![vec![None; total]];
        let mut cursor = 0usize;

        let count_included =
            |s: &Selection| -> i32 { (0..total as u32).filter(|&k| s.included(k)).count() as i32 };

        for step in 0..120 {
            match rng.usize(10) {
                // apply a new edit
                0..=4 => {
                    let mut targets = Targets::new(&v);
                    let picks = rng.usize(editable.len().min(20)) + 1;
                    for _ in 0..picks {
                        let k = editable[rng.usize(editable.len())];
                        targets.insert(k);
                    }
                    let action = match rng.usize(3) {
                        0 => None,
                        1 => Some(false),
                        _ => Some(true),
                    };
                    let mut next_decisions = snapshots[cursor].clone();
                    let mut expected_keys = Vec::new();
                    for k in targets.keys() {
                        if next_decisions[k as usize] != action {
                            next_decisions[k as usize] = action;
                            expected_keys.push(k);
                        }
                    }
                    let edit = Edit::new(&selection, &targets, action);
                    if expected_keys.is_empty() {
                        assert!(edit.is_none(), "seed={seed} case={case} step={step}");
                        continue;
                    }
                    let edit = edit.expect("non-empty edit expected");
                    assert_eq!(edit.count(), expected_keys.len());
                    assert_eq!(edit.keys().collect::<Vec<_>>(), expected_keys);
                    let before_inc = count_included(&selection);
                    let delta = edit.apply(&mut selection, true);
                    assert_eq!(
                        before_inc + delta,
                        count_included(&selection),
                        "seed={seed} case={case} step={step}"
                    );
                    // applying the same edit again must be a no-op
                    assert!(Edit::new(&selection, &targets, action).is_none());
                    history.record(edit);
                    assert!(!history.can_redo());
                    snapshots.truncate(cursor + 1);
                    snapshots.push(next_decisions);
                    cursor += 1;
                }
                // undo
                5..=6 => {
                    if let Some(edit) = history.step(false) {
                        let before_inc = count_included(&selection);
                        let delta = edit.apply(&mut selection, false);
                        assert_eq!(
                            before_inc + delta,
                            count_included(&selection),
                            "seed={seed} case={case} step={step} undo"
                        );
                        cursor -= 1;
                    } else {
                        assert_eq!(cursor, 0, "seed={seed} case={case} step={step}");
                    }
                }
                // redo
                7..=8 => {
                    if let Some(edit) = history.step(true) {
                        let before_inc = count_included(&selection);
                        let delta = edit.apply(&mut selection, true);
                        assert_eq!(
                            before_inc + delta,
                            count_included(&selection),
                            "seed={seed} case={case} step={step} redo"
                        );
                        cursor += 1;
                    } else {
                        assert_eq!(
                            cursor + 1,
                            snapshots.len(),
                            "seed={seed} case={case} step={step}"
                        );
                    }
                }
                // mutate suggestions independently between edits and undos
                _ => {
                    for _ in 0..10 {
                        let k = editable[rng.usize(editable.len())];
                        let class = classes[rng.usize(4)];
                        let outside = rng.bool();
                        selection.set_suggestion(k, class, outside);
                    }
                }
            }

            assert_eq!(history.can_undo(), cursor > 0);
            assert_eq!(history.can_redo(), cursor + 1 < snapshots.len());
            for (k, &expected) in snapshots[cursor].iter().enumerate() {
                assert_eq!(
                    selection.decision(k as u32),
                    expected,
                    "seed={seed} case={case} step={step} k={k}"
                );
            }
            assert!(
                Selection::decode(selection.bytes().to_vec(), &v).is_ok(),
                "seed={seed} case={case} step={step}"
            );
        }
    }
}

fn oracle_family(name: &str) -> &str {
    match name {
        "minecraft:stone_bricks"
        | "minecraft:stone_brick_stairs"
        | "minecraft:stone_brick_slab" => "stone_bricks",
        "minecraft:oak_planks" | "minecraft:oak_stairs" => "oak",
        other => other,
    }
}

fn oracle_solid(name: &str) -> bool {
    !matches!(
        name,
        "minecraft:air" | "minecraft:short_grass" | "minecraft:water"
    )
}

fn naive_wand(work: &Work<'_>, seed: u32, wand: Wand) -> (BTreeSet<u32>, bool) {
    let b = work.volume.bounds;
    let start = &work.volume.palette[work.cells[seed as usize] as usize];
    let matches = |k: u32| -> bool {
        let s = &work.volume.palette[work.cells[k as usize] as usize];
        if s.air() || (!work.filter.is_empty() && s.name != work.filter) {
            return false;
        }
        if !(work.revealed || work.selection.included(k)) {
            return false;
        }
        match wand.mode {
            Match::Part => unreachable!("surface selection has its own geometry tests"),
            Match::Block => k == seed,
            Match::Material => s.name == start.name,
            Match::State => s == start,
            Match::Family => oracle_family(&s.name) == oracle_family(&start.name),
            Match::Solid => oracle_solid(&s.name),
        }
    };
    let mut visited = BTreeSet::from([seed]);
    let mut queue = VecDeque::from([seed]);
    let mut truncated = false;
    while let Some(k) = queue.pop_front() {
        let p = b.point(k);
        for (dir, &allow) in wand.directions.iter().enumerate() {
            if !allow {
                continue;
            }
            let mut next = p;
            next[dir / 2] += if dir % 2 == 0 { -1 } else { 1 };
            if !work.bounds.contains(next) || !b.contains(next) {
                continue;
            }
            let nk = b.offset(next);
            if visited.contains(&nk) || !matches(nk) {
                continue;
            }
            if visited.len() as u32 == wand.limit {
                truncated = true;
                return (visited, truncated);
            }
            visited.insert(nk);
            queue.push_back(nk);
        }
    }
    (visited, truncated)
}

#[test]
fn wand_matches_bfs_oracle_and_is_symmetric_on_connected_components() {
    let (mut rng, seed) = Rng::seeded(13);
    let modes = [
        Match::Material,
        Match::State,
        Match::Family,
        Match::Solid,
        Match::Block,
    ];
    let filters = [
        "",
        "minecraft:stone_bricks",
        "minecraft:stone_brick_stairs",
        "minecraft:oak_planks",
    ];
    for case in 0..80 {
        let v = random_tool_volume(&mut rng);
        let cells = v.expand();
        let mut s = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if rng.usize(5) == 0 {
                s.set_suggestion(k, Class::Terrain, false);
            }
        }
        let sub_a = v.bounds.point(rng.usize(v.bounds.volume() as usize) as u32);
        let sub_b = v.bounds.point(rng.usize(v.bounds.volume() as usize) as u32);
        let sub_bounds = Bounds::from_corners(
            [sub_a[0], sub_a[2]],
            [sub_b[0], sub_b[2]],
            sub_a[1].min(sub_b[1]),
            sub_a[1].max(sub_b[1]),
        );
        let work = Work {
            volume: &v,
            cells: &cells,
            selection: &s,
            bounds: if rng.bool() { v.bounds } else { sub_bounds },
            revealed: rng.bool(),
            filter: filters[rng.usize(filters.len())],
        };

        for _ in 0..8 {
            let start = rng.usize(v.bounds.volume() as usize) as u32;
            let mode = modes[rng.usize(modes.len())];
            let symmetric = rng.bool();
            let directions = if symmetric {
                let x = rng.bool();
                let y = rng.bool();
                let z = rng.bool();
                [x, x, y, y, z, z]
            } else {
                std::array::from_fn(|_| rng.bool())
            };
            let limit = rng.range_i32(1, 25) as u32;
            let wand = Wand {
                mode,
                directions,
                limit,
            };
            let Ok(found) = work.wand(start, wand) else {
                continue;
            };
            let keys: BTreeSet<u32> = found.keys().collect();
            assert_eq!(keys.len(), found.count() as usize);
            assert!(keys.contains(&start));
            assert!(found.count() <= limit);
            for &k in &keys {
                assert!(found.contains(k));
                assert!(work.bounds.contains(v.bounds.point(k)));
                assert!(work.revealed || s.included(k));
            }

            // exact oracle comparison across all four wand modes
            let (expected, exp_trunc) = naive_wand(&work, start, wand);
            assert_eq!(
                keys, expected,
                "seed={seed} case={case} mode={mode:?} dirs={directions:?}"
            );
            assert_eq!(
                found.truncated(),
                exp_trunc,
                "seed={seed} case={case} limit={limit}"
            );

            // for symmetric directions without truncation, every member finds the same component
            if symmetric && !found.truncated() {
                for &other in &keys {
                    let again = work.wand(other, wand).unwrap();
                    assert_eq!(
                        again.words(),
                        found.words(),
                        "seed={seed} case={case} mode={mode:?} start={start} other={other}"
                    );
                    assert!(!again.truncated());
                }
            }
        }
    }
}

#[test]
fn rectangle_is_corner_symmetric_and_agrees_with_brush_paint() {
    let (mut rng, seed) = Rng::seeded(14);
    let filters = [
        "",
        "minecraft:stone_bricks",
        "minecraft:item_frame",
        "minecraft:oak_planks",
    ];
    for case in 0..100 {
        let v = random_tool_volume(&mut rng);
        let cells = v.expand();
        let mut s = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if rng.usize(4) == 0 {
                s.set_suggestion(k, Class::Terrain, false);
            }
        }
        let work = Work {
            volume: &v,
            cells: &cells,
            selection: &s,
            bounds: v.bounds,
            revealed: rng.bool(),
            filter: filters[rng.usize(filters.len())],
        };
        let a: Position = v.bounds.point(rng.usize(v.bounds.volume() as usize) as u32);
        let b: Position = v.bounds.point(rng.usize(v.bounds.volume() as usize) as u32);
        let box_bounds =
            Bounds::from_corners([a[0], a[2]], [b[0], b[2]], a[1].min(b[1]), a[1].max(b[1]));
        let mut painted = Targets::new(&v);
        for key in 0..s.bytes().len() as u32 {
            if let Some(anchor) = v.anchor(key)
                && box_bounds.contains(anchor)
            {
                let first = work.paint(&mut painted, key);
                assert!(!work.paint(&mut painted, key));
                let _ = first;
            }
        }
        let ab = work.rectangle(a, b);
        let ba = work.rectangle(b, a);
        match (ab, ba) {
            (Ok(r1), Ok(r2)) => {
                assert_eq!(r1.words(), r2.words(), "seed={seed} case={case}");
                assert_eq!(r1.words(), painted.words(), "seed={seed} case={case}");
                assert_eq!(r1.count(), painted.count());
            }
            (Err(_), Err(_)) => {
                assert_eq!(painted.count(), 0, "seed={seed} case={case}");
            }
            _ => panic!("seed={seed} case={case} rectangle(a,b) != rectangle(b,a)"),
        }
    }
}

fn transform_xz([x, y, z]: [u32; 3], [w, _, d]: [u32; 3], sym: usize) -> ([u32; 3], [u32; 2]) {
    match sym {
        0 => ([x, y, z], [w, d]),
        1 => ([w - 1 - x, y, z], [w, d]),
        2 => ([x, y, d - 1 - z], [w, d]),
        3 => ([w - 1 - x, y, d - 1 - z], [w, d]),
        4 => ([z, y, x], [d, w]),
        5 => ([d - 1 - z, y, x], [d, w]),
        6 => ([z, y, w - 1 - x], [d, w]),
        _ => ([d - 1 - z, y, w - 1 - x], [d, w]),
    }
}

fn build_volume_from_cells(bounds: Bounds, palette: Vec<State>, cells: &[u16]) -> Volume {
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let sec = bounds.section(slot);
            (0..sec.volume())
                .map(|local| cells[bounds.offset(sec.point(local)) as usize])
                .collect()
        })
        .collect();
    let v = Volume {
        bounds,
        palette,
        decorations: vec![],
        sections,
    };
    v.validate().unwrap();
    v
}

#[test]
fn detector_preserves_overrides_outside_mask_translation_and_horizontal_symmetry() {
    let (mut rng, seed) = Rng::seeded(15);
    let palette: Vec<State> = [
        "air",
        "stone",
        "dirt",
        "grass_block",
        "bricks",
        "oak_planks",
        "short_grass",
        "oak_log",
        "oak_leaves",
        "glow_lichen",
        "water",
    ]
    .into_iter()
    .map(|id| State {
        name: format!("minecraft:{id}"),
        properties: BTreeMap::new(),
    })
    .collect();

    for case in 0..45 {
        let w = rng.range_i32(4, 9) as u32;
        let h = rng.range_i32(4, 9) as u32;
        let d = rng.range_i32(4, 9) as u32;
        let min = [
            rng.range_i32(-20, 4),
            rng.range_i32(-20, 4),
            rng.range_i32(-20, 4),
        ];
        let bounds = Bounds {
            min,
            max: [
                min[0] + w as i32 - 1,
                min[1] + h as i32 - 1,
                min[2] + d as i32 - 1,
            ],
        };
        let mut cells = vec![0u16; bounds.volume() as usize];
        // lay down a ground slab with random caves, walls, and vegetation
        let grade = rng.range_i32(1, (h as i32 - 2).max(1)) as u32;
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let k = ((y * d + z) * w + x) as usize;
                    cells[k] = if y < grade {
                        if rng.usize(7) == 0 {
                            0
                        } else if rng.bool() {
                            1
                        } else {
                            2
                        }
                    } else if y == grade {
                        match rng.usize(6) {
                            0 => 0,
                            1 => 3,
                            2 => 1,
                            3 => 4,
                            _ => 2,
                        }
                    } else {
                        match rng.usize(10) {
                            0..=5 => 0,
                            6 => 4,
                            7 => 1,
                            8 => 6 + rng.usize(4) as u16,
                            _ => 10,
                        }
                    };
                }
            }
        }
        let v = build_volume_from_cells(bounds, palette.clone(), &cells);
        let mut previous = Selection::new(&v);
        for (k, &slot) in cells.iter().enumerate() {
            let ku = k as u32;
            if rng.usize(6) == 0 {
                previous.set_suggestion(ku, Class::Unassessed, true);
            } else if slot != 0 && rng.usize(5) == 0 {
                previous.set_override(ku, Some(rng.bool()));
            }
        }
        let snapshot = previous.clone();

        // progress must be monotonic within 0..=100 and end at 100
        let mut last = 0u8;
        let proposed = detect(&v, &previous, |p| -> Result<(), ()> {
            assert!(
                p >= last && p <= 100,
                "seed={seed} case={case} progress {last} -> {p}"
            );
            last = p;
            Ok(())
        })
        .unwrap();
        assert_eq!(last, 100, "seed={seed} case={case}");
        assert_eq!(previous, snapshot);
        assert!(
            Selection::decode(proposed.bytes().to_vec(), &v).is_ok(),
            "seed={seed} case={case}"
        );

        // outside bytes stay untouched, overrides stay untouched, and air stays Unassessed
        for (k, &slot) in cells.iter().enumerate() {
            let ku = k as u32;
            if previous.outside(ku) {
                assert_eq!(
                    proposed.bytes()[k],
                    previous.bytes()[k],
                    "seed={seed} case={case} outside mutated at {k}"
                );
            } else {
                assert_eq!(proposed.decision(ku), previous.decision(ku));
                assert!(!proposed.outside(ku));
                if palette[slot as usize].air() {
                    assert_eq!(proposed.class(ku), Class::Unassessed);
                } else {
                    assert_ne!(proposed.class(ku), Class::Unassessed);
                }
            }
        }

        // cancellation at an arbitrary percent leaves input unchanged and returns the error
        let stop = (rng.usize(101)) as u8;
        let cancelled = detect(
            &v,
            &previous,
            |p| if p >= stop { Err(stop) } else { Ok(()) },
        );
        assert_eq!(cancelled, Err(stop));
        assert_eq!(previous, snapshot);

        // 3D translation across zero and section boundaries must yield identical bytes
        let shift = [
            rng.range_i32(-40, 40),
            rng.range_i32(-30, 30),
            rng.range_i32(-40, 40),
        ];
        let shifted_bounds = Bounds {
            min: std::array::from_fn(|i| bounds.min[i] + shift[i]),
            max: std::array::from_fn(|i| bounds.max[i] + shift[i]),
        };
        if shifted_bounds.validate().is_ok() {
            let sv = build_volume_from_cells(shifted_bounds, palette.clone(), &cells);
            let sp = detect(&sv, &previous, |_| Ok::<_, ()>(())).unwrap();
            assert_eq!(
                sp.bytes(),
                proposed.bytes(),
                "seed={seed} case={case} translation changed detection"
            );
        }

        // horizontal reflection and 90-degree rotation symmetry (D4 group)
        let sym = 1 + rng.usize(7);
        let (_, [tw, td]) = transform_xz([0, 0, 0], [w, h, d], sym);
        let tbounds = Bounds {
            min: [0, 0, 0],
            max: [tw as i32 - 1, h as i32 - 1, td as i32 - 1],
        };
        let mut tcells = vec![0u16; tbounds.volume() as usize];
        let mut tprev_bytes = vec![0u8; tbounds.volume() as usize];
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let src = ((y * d + z) * w + x) as usize;
                    let ([tx, ty, tz], _) = transform_xz([x, y, z], [w, h, d], sym);
                    let dst = ((ty * td + tz) * tw + tx) as usize;
                    tcells[dst] = cells[src];
                    tprev_bytes[dst] = previous.bytes()[src];
                }
            }
        }
        let tv = build_volume_from_cells(tbounds, palette.clone(), &tcells);
        let tprev = Selection::decode(tprev_bytes, &tv).unwrap();
        let tprop = detect(&tv, &tprev, |_| Ok::<_, ()>(())).unwrap();
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let src = (y * d + z) * w + x;
                    let ([tx, ty, tz], _) = transform_xz([x, y, z], [w, h, d], sym);
                    let dst = (ty * td + tz) * tw + tx;
                    assert_eq!(
                        tprop.class(dst),
                        proposed.class(src),
                        "seed={seed} case={case} sym={sym} at [{x},{y},{z}]"
                    );
                }
            }
        }
    }
}
