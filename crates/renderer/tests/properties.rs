use std::collections::{BTreeMap, BTreeSet};

use blueprint::{
    Bounds, Class, Decoration, Detail, LIQUID, Models, Selection, Shape, State, TILE, TRANSLUCENT,
    Volume, WORLD_LIMIT,
};
use renderer::{Camera, Cut, Grid, Lower, MapView, parse_location};

const CHUNK: [u32; 3] = [64, 32, 64];

struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x9b31_e84a_205c_f713)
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

    fn f32(&mut self, lo: f32, hi: f32) -> f32 {
        let unit = ((self.next() >> 40) as f32) / ((1u32 << 24) as f32);
        lo + unit * (hi - lo)
    }

    fn f64(&mut self, lo: f64, hi: f64) -> f64 {
        let unit = ((self.next() >> 11) as f64) / ((1u64 << 53) as f64);
        lo + unit * (hi - lo)
    }

    fn bool(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

#[test]
fn camera_rows_agree_with_project_and_preserve_pivots_and_depth() {
    let (mut rng, seed) = Rng::seeded(30);
    for case in 0..250 {
        let extent = [
            rng.range_i32(1, 220) as u32,
            rng.range_i32(1, 220) as u32,
            rng.range_i32(1, 220) as u32,
        ];
        let viewport = [rng.f32(320., 2560.), rng.f32(240., 1600.)];
        let mut cam = Camera::new(extent, viewport);
        cam.pan([rng.f32(-400., 400.), rng.f32(-400., 400.)]);
        cam.orbit([rng.f32(-500., 500.), rng.f32(-200., 200.)], None);
        let zoom_pt = [rng.f32(0., viewport[0]), rng.f32(0., viewport[1])];
        let factor = rng.f32(0.2, 6.0);
        cam.zoom_at(zoom_pt, factor);

        assert!(
            (0.0..std::f32::consts::TAU).contains(&cam.yaw),
            "seed={seed} case={case} yaw={}",
            cam.yaw
        );
        assert!(
            (-1.568..=1.568).contains(&cam.pitch),
            "seed={seed} case={case} pitch={}",
            cam.pitch
        );
        assert!((0.06..=4096.0).contains(&cam.zoom));

        // rows() used by WGSL must match Camera::project() and keep every cell inside depth (0, 1)
        let rows = cam.rows();
        let half_ext = [rows[3][0], rows[3][1], rows[3][2]];
        for _ in 0..8 {
            let p = [
                rng.f32(0., extent[0] as f32),
                rng.f32(0., extent[1] as f32),
                rng.f32(0., extent[2] as f32),
            ];
            let q = [p[0] - half_ext[0], p[1] - half_ext[1], p[2] - half_ext[2]];
            let dot = |row: [f32; 4]| row[0] * q[0] + row[1] * q[1] + row[2] * q[2] + row[3];
            let ndc_x = dot(rows[0]);
            let ndc_y = dot(rows[1]);
            let depth = dot(rows[2]);
            let from_rows = [
                (ndc_x + 1.) * 0.5 * viewport[0],
                (1. - ndc_y) * 0.5 * viewport[1],
            ];
            let direct = cam.project(p);
            for axis in 0..2 {
                assert!(
                    (from_rows[axis] - direct[axis]).abs() < 0.05,
                    "seed={seed} case={case} rows={from_rows:?} direct={direct:?}"
                );
            }
            assert!(
                depth > 0.0 && depth < 1.0,
                "seed={seed} case={case} depth={depth} clipped p={p:?}"
            );
        }

        // orbiting with no pivot keeps the build center fixed
        let center = extent.map(|v| v as f32 * 0.5);
        let center_before = cam.project(center);
        cam.orbit([rng.f32(-120., 120.), rng.f32(-80., 80.)], None);
        let center_after = cam.project(center);
        for axis in 0..2 {
            assert!(
                (center_before[axis] - center_after[axis]).abs() < 0.01,
                "seed={seed} case={case} center moved {center_before:?} -> {center_after:?}"
            );
        }

        // orbiting with a cell pivot keeps that cell's projected center fixed
        let volume = extent[0] * extent[1] * extent[2];
        let pivot = rng.usize(volume as usize) as u32;
        let pivot_before = cam.center_of(pivot);
        cam.orbit([rng.f32(-120., 120.), rng.f32(-80., 80.)], Some(pivot));
        let pivot_after = cam.center_of(pivot);
        for axis in 0..2 {
            assert!(
                (pivot_before[axis] - pivot_after[axis]).abs() < 0.05,
                "seed={seed} case={case} pivot moved {pivot_before:?} -> {pivot_after:?}"
            );
        }

        // zooming at a projected point keeps that point stationary when zoom is unclamped
        let sample_pt = [
            rng.f32(0., extent[0] as f32),
            rng.f32(0., extent[1] as f32),
            rng.f32(0., extent[2] as f32),
        ];
        let before = cam.project(sample_pt);
        let zfactor = rng.f32(0.5, 2.0);
        if (0.06..=4096.0).contains(&(cam.zoom * zfactor)) {
            cam.zoom_at(before, zfactor);
            let after = cam.project(sample_pt);
            for axis in 0..2 {
                assert!(
                    (before[axis] - after[axis]).abs() < 0.05,
                    "seed={seed} case={case} zoom moved {before:?} -> {after:?}"
                );
            }
        }
    }
}

#[test]
fn map_view_coordinate_inverses_zoom_anchor_and_visible_budget() {
    let (mut rng, seed) = Rng::seeded(31);
    for case in 0..300 {
        let spawn = [
            rng.range_i32(-50_000, 50_000),
            rng.range_i32(-50_000, 50_000),
        ];
        let mut view = MapView::new(spawn);
        view.resize(rng.f64(200., 3840.), rng.f64(200., 2160.));
        view.pan([rng.f64(-2000., 2000.), rng.f64(-2000., 2000.)]);

        // pixel <-> world round-trip
        let px = [rng.f64(0., view.size[0]), rng.f64(0., view.size[1])];
        let w = view.world(px);
        let back = view.pixel(w);
        for i in 0..2 {
            assert!(
                (px[i] - back[i]).abs() < 1e-6,
                "seed={seed} case={case} px={px:?} back={back:?}"
            );
        }

        // zooming anchors the world point under the cursor when away from the world border
        let factor = rng.f64(0.05, 8.0);
        view.zoom(px, factor);
        let w_after = view.world(px);
        let edge = f64::from(WORLD_LIMIT) - 100.0;
        if view.center.iter().all(|c| c.abs() < edge) {
            for i in 0..2 {
                assert!(
                    (w[i] - w_after[i]).abs() < 1e-5,
                    "seed={seed} case={case} w={w:?} w_after={w_after:?}"
                );
            }
        }

        // visible tiles always fit in the 1024-slot atlas, have no duplicates, and are distance-sorted
        let tiles = view.visible();
        assert!(
            !tiles.is_empty() && tiles.len() <= 1024,
            "seed={seed} case={case} tiles={}",
            tiles.len()
        );
        let unique: BTreeSet<_> = tiles.iter().copied().collect();
        assert_eq!(unique.len(), tiles.len(), "seed={seed} case={case}");
        let center_tile = view.center.map(|v| (v / f64::from(TILE)).floor() as i32);
        assert!(
            unique.contains(&center_tile),
            "seed={seed} case={case} center tile {center_tile:?} missing"
        );
        let dist = |k: [i32; 2]| {
            let d0 = (f64::from(k[0]) + 0.5) * f64::from(TILE) - view.center[0];
            let d1 = (f64::from(k[1]) + 0.5) * f64::from(TILE) - view.center[1];
            (d0 * d0 + d1 * d1) as u64
        };
        for pair in tiles.windows(2) {
            assert!(
                dist(pair[0]) <= dist(pair[1]),
                "seed={seed} case={case} unsorted {pair:?}"
            );
        }

        // parse_location round-trips valid signed coordinates and unicode minus
        let x = rng.range_i32(-WORLD_LIMIT, WORLD_LIMIT);
        let z = rng.range_i32(-WORLD_LIMIT, WORLD_LIMIT);
        let text = format!(" {x} , {z} ").replace('-', if rng.bool() { "−" } else { "-" });
        assert_eq!(parse_location(&text), Some([x, z]));
        assert_eq!(parse_location(&format!("{}, 0", WORLD_LIMIT + 1)), None);
    }
}

fn cube_models(volume: &Volume) -> Models {
    // 0: air, 1: opaque stone, 2: translucent glass (join=1), 3: water level 0, 4: water level 3
    let mut faces = Vec::new();
    let mut push_six = |flags: u8| {
        let start = faces.len() as u32;
        for side in 1..=6u8 {
            let mut f = [[0.; 4]; 6];
            f[5][3] = f32::from(side | flags);
            faces.push(f);
        }
        (start, faces.len() as u32)
    };
    let (s_start, s_end) = push_six(0);
    let (g_start, g_end) = push_six(TRANSLUCENT);
    let (w_start, w_end) = push_six(LIQUID | TRANSLUCENT);
    let (d_start, d_end) = push_six(0);

    let states = vec![
        Shape::default(),
        Shape {
            start: s_start,
            end: s_end,
            opaque: 63,
            ..Default::default()
        },
        Shape {
            start: g_start,
            end: g_end,
            join: 1,
            ..Default::default()
        },
        Shape {
            start: w_start,
            end: w_end,
            liquid: 1,
            level: 0,
            ..Default::default()
        },
        Shape {
            start: w_start,
            end: w_end,
            liquid: 1,
            level: 3,
            ..Default::default()
        },
    ];
    let extras = volume
        .decorations
        .iter()
        .enumerate()
        .map(|(i, d)| Detail {
            shape: Shape {
                start: d_start,
                end: d_end,
                ..Default::default()
            },
            key: volume.decoration_key(i),
            anchor: volume.bounds.offset(d.anchor),
        })
        .collect();
    Models {
        faces,
        states,
        extras,
        ..Default::default()
    }
}

fn make_mesh_volume(rng: &mut Rng, size: [i32; 3]) -> Volume {
    let min = [
        rng.range_i32(-20, 5),
        rng.range_i32(-20, 5),
        rng.range_i32(-20, 5),
    ];
    let bounds = Bounds {
        min,
        max: [
            min[0] + size[0] - 1,
            min[1] + size[1] - 1,
            min[2] + size[2] - 1,
        ],
    }
    .validate()
    .unwrap();
    let palette = ["air", "stone", "glass", "water", "water"]
        .into_iter()
        .enumerate()
        .map(|(i, id)| State {
            name: format!("minecraft:{id}"),
            properties: if i == 4 {
                BTreeMap::from([("level".into(), "3".into())])
            } else {
                BTreeMap::new()
            },
        })
        .collect::<Vec<_>>();
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|_| {
                    if rng.usize(3) == 0 {
                        0
                    } else {
                        rng.usize(palette.len()) as u16
                    }
                })
                .collect()
        })
        .collect();
    let mut decorations = Vec::new();
    for i in 0..rng.usize(4) {
        let anchor = bounds.point(rng.usize(bounds.volume() as usize) as u32);
        decorations.push(Decoration {
            id: format!("dec{i}"),
            kind: "minecraft:item_frame".into(),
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
fn grid_touched_rebuilds_match_full_rebuild_across_chunk_seams() {
    let (mut rng, seed) = Rng::seeded(32);
    // include crops that cross CHUNK = [64, 32, 64] seams on each axis
    let shapes = [[6, 5, 6], [66, 3, 3], [3, 34, 3], [3, 3, 66], [65, 33, 2]];
    for (case, &size) in shapes.iter().cycle().take(25).enumerate() {
        let v = make_mesh_volume(&mut rng, size);
        let models = cube_models(&v);
        let mut selection = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if rng.usize(5) == 0 {
                selection.set_suggestion(k, Class::Uncertain, false);
            }
        }
        let mut grid = Grid::new(&v, models, selection);
        grid.reveal = rng.bool();

        let starts = grid.batches();
        let mut cached: BTreeMap<[u32; 3], _> = starts
            .iter()
            .map(|&s| (s, grid.build(s).unwrap()))
            .collect();

        // check layer-range invariants on every batch
        let [w, _, d] = v.bounds.size();
        for (&start, batch) in &cached {
            let expected_h = (batch.end[1] - start[1]) as usize;
            assert_eq!(
                batch.layers.len(),
                expected_h + 1,
                "seed={seed} case={case}"
            );
            assert_eq!(batch.translucent_layers.len(), expected_h + 1);
            assert_eq!(batch.layers[0], 0);
            assert_eq!(*batch.layers.last().unwrap() as usize, batch.faces.len());
            assert_eq!(batch.translucent_layers[0], 0);
            assert_eq!(
                *batch.translucent_layers.last().unwrap() as usize,
                batch.translucent.len()
            );
            for dy in 0..expected_h {
                let y = start[1] + dy as u32;
                let lo = batch.layers[dy] as usize;
                let hi = batch.layers[dy + 1] as usize;
                assert!(lo <= hi);
                for &[key, _] in &batch.faces[lo..hi] {
                    let ay = v.anchor(key).unwrap()[1].abs_diff(v.bounds.min[1]);
                    assert_eq!(ay, y, "seed={seed} case={case} opaque face in wrong layer");
                }
                let tlo = batch.translucent_layers[dy] as usize;
                let thi = batch.translucent_layers[dy + 1] as usize;
                assert!(tlo <= thi);
                for &[key, _] in &batch.translucent[tlo..thi] {
                    let ay = v.anchor(key).unwrap()[1].abs_diff(v.bounds.min[1]);
                    assert_eq!(
                        ay, y,
                        "seed={seed} case={case} translucent face in wrong layer"
                    );
                }
            }
        }

        // mutate a mix of seam-adjacent and random keys, then rebuild ONLY touched() batches
        let mut changed = Vec::new();
        for axis in 0..3 {
            let seam = CHUNK[axis];
            if size[axis] as u32 > seam {
                for offset in [seam - 1, seam] {
                    let mut p = v.bounds.min;
                    p[axis] += offset as i32;
                    let k = v.bounds.offset(p);
                    if grid.cells[k as usize] != 0 {
                        changed.push(k);
                    }
                }
            }
        }
        for _ in 0..12 {
            let k = rng.usize(grid.selection.bytes().len()) as u32;
            if (k as usize) < grid.cells.len() && grid.cells[k as usize] == 0 {
                continue;
            }
            changed.push(k);
        }
        for &k in &changed {
            let next = match rng.usize(3) {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            };
            grid.selection.set_override(k, next);
        }
        let dirty = grid.touched(&v, changed.iter().copied());
        for &start in &dirty {
            cached.insert(start, grid.build(start).unwrap());
        }
        for &start in &starts {
            let fresh = grid.build(start).unwrap();
            let inc = &cached[&start];
            assert_eq!(
                inc.faces, fresh.faces,
                "seed={seed} case={case} stale opaque batch at {start:?}"
            );
            assert_eq!(
                inc.translucent, fresh.translucent,
                "seed={seed} case={case} stale translucent batch at {start:?}"
            );
            assert_eq!(inc.layers, fresh.layers);
            assert_eq!(inc.translucent_layers, fresh.translucent_layers);
        }

        // every valid cross-section emits only faces lying on the cut plane
        let dims = v.bounds.size();
        for axis in 0..3 {
            let layer = rng.usize(dims[axis] as usize) as u32;
            let lower = if axis == 1 {
                [Lower::Visible, Lower::Dimmed, Lower::Hidden][rng.usize(3)]
            } else {
                Lower::Hidden
            };
            let cut = Cut { axis, layer, lower };
            let batches = grid.slice(cut).unwrap();
            for batch in batches {
                for &[key, _] in batch.faces.iter().chain(&batch.translucent) {
                    let p = v.anchor(key).unwrap();
                    assert_eq!(
                        p[axis].abs_diff(v.bounds.min[axis]),
                        layer,
                        "seed={seed} case={case} cut={cut:?} key={key} p={p:?}"
                    );
                }
            }
            if axis != 1 {
                assert!(
                    grid.slice(Cut {
                        axis,
                        layer,
                        lower: Lower::Visible
                    })
                    .is_err()
                );
            }
            assert!(
                grid.slice(Cut {
                    axis,
                    layer: dims[axis],
                    lower
                })
                .is_err()
            );
        }
        let _ = (w, d);
    }
}

#[test]
fn touched_rebuilds_neighbor_chunk_when_only_a_seam_cell_changes() {
    let (mut rng, seed) = Rng::seeded(33);
    for axis in 0..3 {
        // cover both a one-cell-wide and wider neighbor chunk across each seam
        for extra in [1i32, 2] {
            let mut size = [3i32; 3];
            size[axis] = CHUNK[axis] as i32 + extra;
            let min = [
                rng.range_i32(-20, 4),
                rng.range_i32(-20, 4),
                rng.range_i32(-20, 4),
            ];
            let bounds = Bounds {
                min,
                max: [
                    min[0] + size[0] - 1,
                    min[1] + size[1] - 1,
                    min[2] + size[2] - 1,
                ],
            }
            .validate()
            .unwrap();
            let palette = ["air", "stone"]
                .map(|id| State {
                    name: format!("minecraft:{id}"),
                    properties: BTreeMap::new(),
                })
                .to_vec();
            let volume = Volume {
                bounds,
                palette,
                decorations: vec![],
                sections: vec![vec![1]; bounds.sections().volume() as usize],
            };
            volume.validate().unwrap();
            let models = cube_models(&volume);

            // edit a single seam cell at a time: first the last cell of chunk 0, then the first of chunk 1
            for offset in [CHUNK[axis] - 1, CHUNK[axis]] {
                let mut grid = Grid::new(
                    &volume,
                    Models {
                        faces: models.faces.clone(),
                        states: models.states.clone(),
                        extras: vec![],
                        names: BTreeMap::new(),
                        pixels: vec![],
                    },
                    Selection::new(&volume),
                );
                let starts = grid.batches();
                assert_eq!(starts.len(), 2, "seed={seed} axis={axis} extra={extra}");
                let mut cached: BTreeMap<[u32; 3], _> = starts
                    .iter()
                    .map(|&s| (s, grid.build(s).unwrap()))
                    .collect();

                let mut local = [
                    rng.usize(size[0] as usize) as u32,
                    rng.usize(size[1] as usize) as u32,
                    rng.usize(size[2] as usize) as u32,
                ];
                local[axis] = offset;
                let point = [
                    bounds.min[0] + local[0] as i32,
                    bounds.min[1] + local[1] as i32,
                    bounds.min[2] + local[2] as i32,
                ];
                let key = bounds.offset(point);
                grid.selection.set_override(key, Some(false));

                let dirty = grid.touched(&volume, std::iter::once(key));
                let expected: BTreeSet<[u32; 3]> = starts.iter().copied().collect();
                assert_eq!(
                    dirty, expected,
                    "seed={seed} axis={axis} extra={extra} offset={offset} missed adjacent chunk"
                );
                for &start in &dirty {
                    cached.insert(start, grid.build(start).unwrap());
                }
                for &start in &starts {
                    let fresh = grid.build(start).unwrap();
                    assert_eq!(
                        cached[&start].faces, fresh.faces,
                        "seed={seed} axis={axis} extra={extra} offset={offset} stale faces at {start:?}"
                    );
                }
            }
        }
    }
}
