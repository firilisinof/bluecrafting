use std::collections::{BTreeMap, BTreeSet, VecDeque};

use blueprint::{Bounds, Class, Decoration, Position, Selection, State, Volume, WORLD_LIMIT};
use extraction::{
    detect,
    history::{Edit, History},
    polygon::{self, Point},
    tools::{Match, Targets, Wand, Work},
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
            .unwrap_or(0x4a1e_73b0_9c52_d81f)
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

fn star_base_x() -> impl Strategy<Value = i32> {
    prop_oneof![
        -24i32..=24,
        (-WORLD_LIMIT + 30)..=(-WORLD_LIMIT + 80),
        (WORLD_LIMIT - 80)..=(WORLD_LIMIT - 30),
        -200i32..=200,
    ]
}

fn simple_star_polygon() -> impl Strategy<Value = Vec<Point>> {
    (
        star_base_x(),
        -200i32..=200,
        prop::collection::vec((-14i32..=14, -14i32..=14), 3..=16),
        prop::option::of(0usize..16),
    )
        .prop_filter_map(
            "need at least 3 distinct polar rays",
            |(base_x, base_z, candidates, collinear)| {
                let mut raw: Vec<Point> = Vec::new();
                for (dx, dz) in candidates {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let same_ray = raw.iter().any(|&[ox, oz]| {
                        i64::from(ox) * i64::from(dz) == i64::from(oz) * i64::from(dx)
                            && (i64::from(ox) * i64::from(dx) + i64::from(oz) * i64::from(dz)) > 0
                    });
                    if !same_ray {
                        raw.push([dx, dz]);
                    }
                }
                if raw.len() < 3 {
                    return None;
                }
                raw.sort_by(|a, b| {
                    let ang_a = f64::from(a[1]).atan2(f64::from(a[0]));
                    let ang_b = f64::from(b[1]).atan2(f64::from(b[0]));
                    ang_a.total_cmp(&ang_b)
                });
                // star-shaped around the origin is guaranteed simple iff every cyclic wedge is < 180 degrees
                let wraps_origin = (0..raw.len()).all(|i| {
                    let a = raw[i];
                    let b = raw[(i + 1) % raw.len()];
                    i64::from(a[0]) * i64::from(b[1]) - i64::from(a[1]) * i64::from(b[0]) > 0
                });
                if !wraps_origin {
                    return None;
                }
                let mut pts: Vec<Point> = raw
                    .into_iter()
                    .map(|[dx, dz]| [base_x + dx, base_z + dz])
                    .collect();
                if let Some(idx) = collinear {
                    let i = idx % pts.len();
                    let a = pts[i];
                    let b = pts[(i + 1) % pts.len()];
                    if (a[0] + b[0]) % 2 == 0 && (a[1] + b[1]) % 2 == 0 {
                        let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
                        if mid != a && mid != b && !pts.contains(&mid) {
                            pts.insert(i + 1, mid);
                        }
                    }
                }
                Some(pts)
            },
        )
}

fn orthogonal_polygon() -> impl Strategy<Value = Vec<Point>> {
    (-30i32..=30, -30i32..=30, 6i32..=16, 6i32..=16, 0u8..3).prop_flat_map(
        |(x0, z0, w, d, variant)| {
            (2i32..=(w - 3), 2i32..=(d - 2)).prop_flat_map(move |(cut_x, notch)| {
                ((cut_x + 1)..=(w - 2)).prop_map(move |cut_x2| match variant {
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
                })
            })
        },
    )
}

fn any_valid_polygon() -> impl Strategy<Value = Vec<Point>> {
    prop_oneof![
        2 => simple_star_polygon(),
        1 => orthogonal_polygon(),
    ]
}

fn tool_palette() -> Vec<State> {
    [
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
    .collect()
}

#[derive(Clone, Debug)]
struct ToolVolumeSpec {
    min: [i32; 3],
    size: [u32; 3],
    palette_picks: Vec<usize>,
    cells: Vec<u16>,
    decoration_anchors: Vec<u32>,
}

impl ToolVolumeSpec {
    fn build(&self) -> Volume {
        let bounds = Bounds {
            min: self.min,
            max: [
                self.min[0] + self.size[0] as i32 - 1,
                self.min[1] + self.size[1] as i32 - 1,
                self.min[2] + self.size[2] as i32 - 1,
            ],
        }
        .validate()
        .unwrap();
        let all = tool_palette();
        let mut palette = vec![all[0].clone()];
        for &idx in &self.palette_picks {
            let state = &all[1 + (idx % (all.len() - 1))];
            if !palette.contains(state) {
                palette.push(state.clone());
            }
        }
        let p_len = palette.len() as u16;
        let sections = (0..bounds.sections().volume())
            .map(|slot| {
                let sec = bounds.section(slot);
                (0..sec.volume())
                    .map(|local| self.cells[bounds.offset(sec.point(local)) as usize] % p_len)
                    .collect()
            })
            .collect();
        let volume_len = bounds.volume();
        let decorations = self
            .decoration_anchors
            .iter()
            .enumerate()
            .map(|(i, &raw)| {
                let anchor = bounds.point(raw % volume_len);
                Decoration {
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

fn tool_volume_spec() -> impl Strategy<Value = ToolVolumeSpec> {
    // small 2 to 4 entry palettes (air + 1..=3 block states), often pairing two facings of the same stair
    let palette_picks = prop_oneof![
        1 => prop::collection::vec(0usize..9, 1..=3),
        1 => (0usize..9).prop_map(|extra| vec![1, 2, extra]),
    ];
    (
        [-18i32..=2, -18i32..=2, -18i32..=2],
        [2u32..=6, 1u32..=4, 2u32..=6],
        palette_picks,
    )
        .prop_flat_map(|(min, size, palette_picks)| {
            let vol = (size[0] * size[1] * size[2]) as usize;
            let n_non_air = palette_picks.len() as u16;
            let cell = prop_oneof![
                1 => Just(0u16),
                3 => 1u16..=n_non_air,
            ];
            (
                Just(min),
                Just(size),
                Just(palette_picks),
                prop::collection::vec(cell, vol),
                prop::collection::vec(0u32..256, 0..=4),
            )
        })
        .prop_map(
            |(min, size, palette_picks, cells, decoration_anchors)| ToolVolumeSpec {
                min,
                size,
                palette_picks,
                cells,
                decoration_anchors,
            },
        )
}

#[derive(Clone, Debug)]
enum HistoryOp {
    Apply {
        picks: Vec<usize>,
        action: Option<bool>,
    },
    Undo,
    Redo,
    Suggest(Vec<(usize, u8, bool)>),
}

fn history_op() -> impl Strategy<Value = HistoryOp> {
    prop_oneof![
        5 => (
            prop::collection::vec(0usize..256, 1..=12),
            prop_oneof![Just(None), Just(Some(false)), Just(Some(true))],
        )
            .prop_map(|(picks, action)| HistoryOp::Apply { picks, action }),
        2 => Just(HistoryOp::Undo),
        2 => Just(HistoryOp::Redo),
        1 => prop::collection::vec((0usize..256, 0u8..4, any::<bool>()), 1..=6)
            .prop_map(HistoryOp::Suggest),
    ]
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

fn detector_palette() -> Vec<State> {
    [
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
    .collect()
}

#[derive(Clone, Debug)]
struct DetectorCase {
    min: [i32; 3],
    size: [u32; 3],
    cells: Vec<u16>,
    // 0: normal, 1: outside, 2: forced false, 3: forced true
    marks: Vec<u8>,
    stop: u8,
    shift: [i32; 3],
    sym: usize,
}

fn detector_case() -> impl Strategy<Value = DetectorCase> {
    (
        [-20i32..=4, -20i32..=4, -20i32..=4],
        [4u32..=8, 4u32..=8, 4u32..=8],
    )
        .prop_flat_map(|(min, size)| {
            let vol = (size[0] * size[1] * size[2]) as usize;
            let cell = prop_oneof![
                4 => Just(0u16),
                2 => Just(1u16),
                2 => Just(2u16),
                1 => Just(3u16),
                1 => Just(4u16),
                1 => Just(5u16),
                1 => 6u16..11,
            ];
            let mark = prop_oneof![
                6 => Just(0u8),
                1 => Just(1u8),
                1 => Just(2u8),
                1 => Just(3u8),
            ];
            (
                Just(min),
                Just(size),
                prop::collection::vec(cell, vol),
                prop::collection::vec(mark, vol),
                0u8..=100,
                [-40i32..=40, -30i32..=30, -40i32..=40],
                1usize..=7,
            )
        })
        .prop_map(|(min, size, cells, marks, stop, shift, sym)| DetectorCase {
            min,
            size,
            cells,
            marks,
            stop,
            shift,
            sym,
        })
}

proptest! {
    #![proptest_config(prop_config(1024, 10))]

    #[test]
    fn polygon_masks_match_exact_winding_oracle_and_symmetry(
        points in any_valid_polygon(),
        y0 in -18i32..=2,
        y_span in 0i32..=3,
        rot in 0usize..32,
        tx in -100i32..=100,
        tz in -100i32..=100,
        dec_raw in 0u32..4096,
    ) {
        let [lo, hi] = polygon::corners(&points).unwrap();
        let bounds = Bounds::from_corners(lo, hi, y0, y0 + y_span);
        prop_assert_eq!(polygon::validate(bounds, &points), Ok(()), "points={:?}", points);
        let mask = polygon::mask(bounds, &points).unwrap();
        let [w, _, d] = bounds.size();
        prop_assert_eq!(mask.len(), (w * d) as usize);

        for dz in 0..d {
            for dx in 0..w {
                let p = [bounds.min[0] + dx as i32, bounds.min[2] + dz as i32];
                let expected = oracle_contains(&points, p);
                let got = mask[(dz * w + dx) as usize];
                prop_assert_eq!(got, expected, "p={:?} points={:?}", p, points);
            }
        }

        // rotating and reversing the vertex list must produce the exact same mask
        let mut rotated = points.clone();
        let shift = rot % rotated.len();
        rotated.rotate_left(shift);
        prop_assert_eq!(polygon::mask(bounds, &rotated).unwrap(), mask.clone());
        rotated.reverse();
        prop_assert_eq!(polygon::mask(bounds, &rotated).unwrap(), mask.clone());

        // translation across zero and section seams must preserve the mask
        let shifted: Vec<Point> = points.iter().map(|&[x, z]| [x + tx, z + tz]).collect();
        let [slo, shi] = polygon::corners(&shifted).unwrap();
        let sbounds = Bounds::from_corners(slo, shi, y0, y0 + y_span);
        if sbounds.validate().is_ok() {
            prop_assert_eq!(polygon::mask(sbounds, &shifted).unwrap(), mask.clone());
        }

        // polygon::selection marks every layer and free decorations identically to mask
        let dec_anchor = bounds.point(dec_raw % bounds.volume());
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
            prop_assert_eq!(sel.outside(k), !mask[(k % plane) as usize], "k={}", k);
            prop_assert_eq!(sel.included(k), mask[(k % plane) as usize], "k={}", k);
        }
        let free_key = volume.decoration_key(0);
        let anchor_plane = (bounds.offset(dec_anchor) % plane) as usize;
        prop_assert_eq!(sel.outside(free_key), !mask[anchor_plane]);
        prop_assert_eq!(sel.bytes()[bounds.volume() as usize + 1], 0);
        prop_assert_eq!(Selection::decode(sel.bytes().to_vec(), &volume), Ok(sel));
    }

    #[test]
    fn polygon_rejects_self_crossing_quads_and_wrong_bounds(
        x0 in -40i32..=40,
        z0 in -40i32..=40,
        w in 2i32..=20,
        d in 2i32..=20,
    ) {
        let bowtie = [[x0, z0], [x0 + w, z0 + d], [x0 + w, z0], [x0, z0 + d]];
        let bounds = Bounds::from_corners([x0, z0], [x0 + w, z0 + d], 0, 0);
        prop_assert!(polygon::validate(bounds, &bowtie).is_err());

        let rect = [[x0, z0], [x0 + w, z0], [x0 + w, z0 + d], [x0, z0 + d]];
        let wrong = Bounds::from_corners([x0, z0], [x0 + w + 1, z0 + d], 0, 0);
        prop_assert!(polygon::validate(wrong, &rect).is_err());

        // pinched outline where a non-adjacent corner touches the base edge must fail
        let pinch = [
            [x0, z0],
            [x0 + w, z0],
            [x0 + w, z0 + d],
            [x0 + w / 2, z0],
            [x0, z0 + d],
        ];
        prop_assert!(polygon::validate(bounds, &pinch).is_err());
    }

    #[test]
    fn rectangle_is_corner_symmetric_and_agrees_with_brush_paint(
        spec in tool_volume_spec(),
        terrain_seed in prop::collection::vec(0u8..4, 1..=144),
        revealed in any::<bool>(),
        filter_idx in 0usize..4,
        a_raw in 0u32..512,
        b_raw in 0u32..512,
    ) {
        let filters = [
            "",
            "minecraft:stone_bricks",
            "minecraft:item_frame",
            "minecraft:oak_planks",
        ];
        let v = spec.build();
        let cells = v.expand();
        let mut s = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if terrain_seed[k as usize % terrain_seed.len()] == 0 {
                s.set_suggestion(k, Class::Terrain, false);
            }
        }
        let work = Work {
            volume: &v,
            cells: &cells,
            selection: &s,
            bounds: v.bounds,
            revealed,
            filter: filters[filter_idx],
        };
        let a: Position = v.bounds.point(a_raw % v.bounds.volume());
        let b: Position = v.bounds.point(b_raw % v.bounds.volume());
        let box_bounds =
            Bounds::from_corners([a[0], a[2]], [b[0], b[2]], a[1].min(b[1]), a[1].max(b[1]));
        let mut painted = Targets::new(&v);
        for key in 0..s.bytes().len() as u32 {
            if let Some(anchor) = v.anchor(key)
                && box_bounds.contains(anchor)
            {
                let _ = work.paint(&mut painted, key);
                prop_assert!(!work.paint(&mut painted, key));
            }
        }
        let ab = work.rectangle(a, b);
        let ba = work.rectangle(b, a);
        match (ab, ba) {
            (Ok(r1), Ok(r2)) => {
                prop_assert_eq!(r1.words(), r2.words());
                prop_assert_eq!(r1.words(), painted.words());
                prop_assert_eq!(r1.count(), painted.count());
            }
            (Err(_), Err(_)) => {
                prop_assert_eq!(painted.count(), 0);
            }
            _ => prop_assert!(false, "rectangle(a,b) != rectangle(b,a)"),
        }
    }
}

proptest! {
    #![proptest_config(prop_config(512, 12))]

    #[test]
    fn history_random_walks_match_snapshot_model_across_suggestion_updates(
        spec in tool_volume_spec(),
        ops in prop::collection::vec(history_op(), 1..=60),
    ) {
        let classes = [
            Class::Unassessed,
            Class::Construction,
            Class::Terrain,
            Class::Uncertain,
        ];
        let v = spec.build();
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
        prop_assume!(!editable.is_empty());

        let mut selection = Selection::new(&v);
        let mut history = History::default();
        let mut snapshots: Vec<Vec<Option<bool>>> = vec![vec![None; total]];
        let mut cursor = 0usize;

        let count_included =
            |s: &Selection| -> i32 { (0..total as u32).filter(|&k| s.included(k)).count() as i32 };

        for (step, op) in ops.into_iter().enumerate() {
            match op {
                HistoryOp::Apply { picks, action } => {
                    let mut targets = Targets::new(&v);
                    for p in picks {
                        targets.insert(editable[p % editable.len()]);
                    }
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
                        prop_assert!(edit.is_none(), "step={}", step);
                        continue;
                    }
                    let edit = edit.expect("non-empty edit expected");
                    prop_assert_eq!(edit.count(), expected_keys.len());
                    prop_assert_eq!(edit.keys().collect::<Vec<_>>(), expected_keys);
                    let before_inc = count_included(&selection);
                    let delta = edit.apply(&mut selection, true);
                    prop_assert_eq!(before_inc + delta, count_included(&selection), "step={}", step);
                    prop_assert!(Edit::new(&selection, &targets, action).is_none());
                    history.record(edit);
                    prop_assert!(!history.can_redo());
                    snapshots.truncate(cursor + 1);
                    snapshots.push(next_decisions);
                    cursor += 1;
                }
                HistoryOp::Undo => {
                    if let Some(edit) = history.step(false) {
                        let before_inc = count_included(&selection);
                        let delta = edit.apply(&mut selection, false);
                        prop_assert_eq!(before_inc + delta, count_included(&selection), "step={} undo", step);
                        cursor -= 1;
                    } else {
                        prop_assert_eq!(cursor, 0, "step={}", step);
                    }
                }
                HistoryOp::Redo => {
                    if let Some(edit) = history.step(true) {
                        let before_inc = count_included(&selection);
                        let delta = edit.apply(&mut selection, true);
                        prop_assert_eq!(before_inc + delta, count_included(&selection), "step={} redo", step);
                        cursor += 1;
                    } else {
                        prop_assert_eq!(cursor + 1, snapshots.len(), "step={}", step);
                    }
                }
                HistoryOp::Suggest(updates) => {
                    for (idx, cls, outside) in updates {
                        let k = editable[idx % editable.len()];
                        selection.set_suggestion(k, classes[cls as usize], outside);
                    }
                }
            }

            prop_assert_eq!(history.can_undo(), cursor > 0);
            prop_assert_eq!(history.can_redo(), cursor + 1 < snapshots.len());
            for (k, &expected) in snapshots[cursor].iter().enumerate() {
                prop_assert_eq!(selection.decision(k as u32), expected, "step={} k={}", step, k);
            }
            prop_assert!(Selection::decode(selection.bytes().to_vec(), &v).is_ok());
        }
    }

    #[test]
    fn wand_matches_bfs_oracle_and_is_symmetric_on_connected_components(
        spec in tool_volume_spec(),
        terrain_seed in prop::collection::vec(0u8..5, 1..=144),
        use_sub in any::<bool>(),
        sub_a in 0u32..512,
        sub_b in 0u32..512,
        revealed in any::<bool>(),
        filter_idx in 0usize..6,
        start_raw in 0u32..512,
        mode_idx in 0usize..5,
        symmetric in any::<bool>(),
        raw_dirs in [any::<bool>(); 6],
        limit in 1u32..=25,
    ) {
        let modes = [
            Match::Material,
            Match::State,
            Match::Family,
            Match::Solid,
            Match::Block,
        ];
        let filters = [
            "",
            "",
            "",
            "minecraft:stone_bricks",
            "minecraft:stone_brick_stairs",
            "minecraft:oak_planks",
        ];
        let v = spec.build();
        let cells = v.expand();
        let mut s = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if terrain_seed[k as usize % terrain_seed.len()] == 0 {
                s.set_suggestion(k, Class::Terrain, false);
            }
        }
        let pa = v.bounds.point(sub_a % v.bounds.volume());
        let pb = v.bounds.point(sub_b % v.bounds.volume());
        let sub_bounds = Bounds::from_corners(
            [pa[0], pa[2]],
            [pb[0], pb[2]],
            pa[1].min(pb[1]),
            pa[1].max(pb[1]),
        );
        let work = Work {
            volume: &v,
            cells: &cells,
            selection: &s,
            bounds: if use_sub { sub_bounds } else { v.bounds },
            revealed,
            filter: filters[filter_idx],
        };
        let start = v.bounds.offset(work.bounds.point(start_raw % work.bounds.volume()));
        let mode = modes[mode_idx];
        let directions = if symmetric {
            [raw_dirs[0], raw_dirs[0], raw_dirs[2], raw_dirs[2], raw_dirs[4], raw_dirs[4]]
        } else {
            raw_dirs
        };
        let wand = Wand {
            mode,
            directions,
            limit,
        };
        let Ok(found) = work.wand(start, wand) else {
            return Ok(());
        };
        let keys: BTreeSet<u32> = found.keys().collect();
        prop_assert_eq!(keys.len(), found.count() as usize);
        prop_assert!(keys.contains(&start));
        prop_assert!(found.count() <= limit);
        for &k in &keys {
            prop_assert!(found.contains(k));
            prop_assert!(work.bounds.contains(v.bounds.point(k)));
            prop_assert!(work.revealed || s.included(k));
        }

        let (expected, exp_trunc) = naive_wand(&work, start, wand);
        prop_assert_eq!(&keys, &expected, "mode={:?} dirs={:?}", mode, directions);
        prop_assert_eq!(found.truncated(), exp_trunc, "limit={}", limit);

        if symmetric && !found.truncated() {
            for &other in &keys {
                let again = work.wand(other, wand).unwrap();
                prop_assert_eq!(again.words(), found.words(), "start={} other={}", start, other);
                prop_assert!(!again.truncated());
            }
        }
    }
}

proptest! {
    #![proptest_config(prop_config(128, 15))]

    #[test]
    fn detector_preserves_overrides_outside_mask_translation_and_horizontal_symmetry(
        case in detector_case(),
    ) {
        let palette = detector_palette();
        let [w, h, d] = case.size;
        let bounds = Bounds {
            min: case.min,
            max: [
                case.min[0] + w as i32 - 1,
                case.min[1] + h as i32 - 1,
                case.min[2] + d as i32 - 1,
            ],
        };
        let v = build_volume_from_cells(bounds, palette.clone(), &case.cells);
        let mut previous = Selection::new(&v);
        for (k, (&slot, &mark)) in case.cells.iter().zip(&case.marks).enumerate() {
            let ku = k as u32;
            match mark {
                1 => previous.set_suggestion(ku, Class::Unassessed, true),
                2 if slot != 0 => previous.set_override(ku, Some(false)),
                3 if slot != 0 => previous.set_override(ku, Some(true)),
                _ => {}
            }
        }
        let snapshot = previous.clone();

        // progress must be monotonic within 0..=100 and end at 100
        let mut last = 0u8;
        let proposed = detect(&v, &previous, |p| -> Result<(), ()> {
            assert!(p >= last && p <= 100, "progress {last} -> {p}");
            last = p;
            Ok(())
        })
        .unwrap();
        prop_assert_eq!(last, 100);
        prop_assert_eq!(&previous, &snapshot);
        prop_assert!(Selection::decode(proposed.bytes().to_vec(), &v).is_ok());

        for (k, &slot) in case.cells.iter().enumerate() {
            let ku = k as u32;
            if previous.outside(ku) {
                prop_assert_eq!(proposed.bytes()[k], previous.bytes()[k], "outside mutated at {}", k);
            } else {
                prop_assert_eq!(proposed.decision(ku), previous.decision(ku));
                prop_assert!(!proposed.outside(ku));
                if palette[slot as usize].air() {
                    prop_assert_eq!(proposed.class(ku), Class::Unassessed);
                } else {
                    prop_assert_ne!(proposed.class(ku), Class::Unassessed);
                }
            }
        }

        // cancellation at an arbitrary percent leaves input unchanged and returns the error
        let cancelled = detect(
            &v,
            &previous,
            |p| if p >= case.stop { Err(case.stop) } else { Ok(()) },
        );
        prop_assert_eq!(cancelled, Err(case.stop));
        prop_assert_eq!(&previous, &snapshot);

        // 3D translation across zero and section boundaries must yield identical bytes
        let shifted_bounds = Bounds {
            min: std::array::from_fn(|i| bounds.min[i] + case.shift[i]),
            max: std::array::from_fn(|i| bounds.max[i] + case.shift[i]),
        };
        if shifted_bounds.validate().is_ok() {
            let sv = build_volume_from_cells(shifted_bounds, palette.clone(), &case.cells);
            let sp = detect(&sv, &previous, |_| Ok::<_, ()>(())).unwrap();
            prop_assert_eq!(sp.bytes(), proposed.bytes(), "translation changed detection");
        }

        // horizontal reflection and 90-degree rotation symmetry (D4 group)
        let (_, [tw, td]) = transform_xz([0, 0, 0], [w, h, d], case.sym);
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
                    let ([tx, ty, tz], _) = transform_xz([x, y, z], [w, h, d], case.sym);
                    let dst = ((ty * td + tz) * tw + tx) as usize;
                    tcells[dst] = case.cells[src];
                    tprev_bytes[dst] = previous.bytes()[src];
                }
            }
        }
        let tv = build_volume_from_cells(tbounds, palette, &tcells);
        let tprev = Selection::decode(tprev_bytes, &tv).unwrap();
        let tprop = detect(&tv, &tprev, |_| Ok::<_, ()>(())).unwrap();
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let src = (y * d + z) * w + x;
                    let ([tx, ty, tz], _) = transform_xz([x, y, z], [w, h, d], case.sym);
                    let dst = (ty * td + tz) * tw + tx;
                    prop_assert_eq!(
                        tprop.class(dst),
                        proposed.class(src),
                        "sym={} at [{},{},{}]",
                        case.sym,
                        x,
                        y,
                        z
                    );
                }
            }
        }
    }
}
