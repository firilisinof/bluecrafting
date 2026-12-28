use std::collections::{BTreeMap, BTreeSet};

use blueprint::{
    Bounds, Class, Decoration, Detail, LIQUID, Models, Selection, Shape, State, TILE, TRANSLUCENT,
    Volume, WORLD_LIMIT,
};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use renderer::{Camera, Cut, Grid, Lower, MapView, parse_location};

const CHUNK: [u32; 3] = [64, 32, 64];

fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x9b31_e84a_205c_f713)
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

#[derive(Clone, Debug)]
struct MeshVolumeSpec {
    min: [i32; 3],
    size: [i32; 3],
    cell_pattern: Vec<u16>,
    decoration_anchors: Vec<u32>,
}

impl MeshVolumeSpec {
    fn build(&self) -> Volume {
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
        let mut cursor = 0usize;
        let sections = (0..bounds.sections().volume())
            .map(|slot| {
                let b = bounds.section(slot);
                (0..b.volume())
                    .map(|_| {
                        let v = self.cell_pattern[cursor % self.cell_pattern.len()];
                        cursor += 1;
                        v
                    })
                    .collect()
            })
            .collect();
        let vol = bounds.volume();
        let decorations = self
            .decoration_anchors
            .iter()
            .enumerate()
            .map(|(i, &raw)| {
                let anchor = bounds.point(raw % vol);
                Decoration {
                    id: format!("dec{i}"),
                    kind: "minecraft:item_frame".into(),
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

fn mesh_volume_spec() -> impl Strategy<Value = MeshVolumeSpec> {
    let shape = prop::sample::select(vec![
        [6, 5, 6],
        [66, 3, 3],
        [3, 34, 3],
        [3, 3, 66],
        [65, 33, 2],
    ]);
    let cell = prop_oneof![
        1 => Just(0u16),
        2 => 0u16..5,
    ];
    (
        [-20i32..=5, -20i32..=5, -20i32..=5],
        shape,
        prop::collection::vec(cell, 1..=96),
        prop::collection::vec(0u32..8192, 0..=3),
    )
        .prop_map(
            |(min, size, cell_pattern, decoration_anchors)| MeshVolumeSpec {
                min,
                size,
                cell_pattern,
                decoration_anchors,
            },
        )
}

proptest! {
    #![proptest_config(prop_config(512, 30))]

    #[test]
    fn camera_rows_agree_with_project_and_preserve_pivots_and_depth(
        extent in [1u32..=220, 1u32..=220, 1u32..=220],
        vw in 320.0f32..=2560.0,
        vh in 240.0f32..=1600.0,
        pan in [-400.0f32..=400.0, -400.0f32..=400.0],
        orbit1 in [-500.0f32..=500.0, -200.0f32..=200.0],
        zoom_u in [0.0f32..=1.0, 0.0f32..=1.0],
        factor in 0.2f32..=6.0,
        sample_u in [0.0f32..=1.0, 0.0f32..=1.0, 0.0f32..=1.0],
        orbit2 in [-120.0f32..=120.0, -80.0f32..=80.0],
        orbit3 in [-120.0f32..=120.0, -80.0f32..=80.0],
        pivot_raw in any::<u32>(),
        zfactor in 0.5f32..=2.0,
    ) {
        let viewport = [vw, vh];
        let mut cam = Camera::new(extent, viewport);
        cam.pan(pan);
        cam.orbit(orbit1, None);
        cam.zoom_at([zoom_u[0] * viewport[0], zoom_u[1] * viewport[1]], factor);

        prop_assert!((0.0..std::f32::consts::TAU).contains(&cam.yaw));
        prop_assert!((-1.568..=1.568).contains(&cam.pitch));
        prop_assert!((0.06..=4096.0).contains(&cam.zoom));

        let rows = cam.rows();
        let half_ext = [rows[3][0], rows[3][1], rows[3][2]];
        let p = [
            sample_u[0] * extent[0] as f32,
            sample_u[1] * extent[1] as f32,
            sample_u[2] * extent[2] as f32,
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
            prop_assert!((from_rows[axis] - direct[axis]).abs() < 0.05);
        }
        prop_assert!(depth > 0.0 && depth < 1.0, "depth={} clipped", depth);

        let center = extent.map(|v| v as f32 * 0.5);
        let center_before = cam.project(center);
        cam.orbit(orbit2, None);
        let center_after = cam.project(center);
        for axis in 0..2 {
            prop_assert!((center_before[axis] - center_after[axis]).abs() < 0.01);
        }

        let volume = extent[0] * extent[1] * extent[2];
        let pivot = pivot_raw % volume;
        let pivot_before = cam.center_of(pivot);
        cam.orbit(orbit3, Some(pivot));
        let pivot_after = cam.center_of(pivot);
        for axis in 0..2 {
            prop_assert!((pivot_before[axis] - pivot_after[axis]).abs() < 0.05);
        }

        let before = cam.project(p);
        if (0.06..=4096.0).contains(&(cam.zoom * zfactor)) {
            cam.zoom_at(before, zfactor);
            let after = cam.project(p);
            for axis in 0..2 {
                prop_assert!((before[axis] - after[axis]).abs() < 0.05);
            }
        }
    }

    #[test]
    fn map_view_coordinate_inverses_zoom_anchor_and_visible_budget(
        spawn in [-50_000i32..=50_000, -50_000i32..=50_000],
        w in 200.0f64..=3840.0,
        h in 200.0f64..=2160.0,
        pan in [-2000.0f64..=2000.0, -2000.0f64..=2000.0],
        px_u in [0.0f64..=1.0, 0.0f64..=1.0],
        factor in 0.05f64..=8.0,
        loc_x in -WORLD_LIMIT..=WORLD_LIMIT,
        loc_z in -WORLD_LIMIT..=WORLD_LIMIT,
        unicode_minus in any::<bool>(),
    ) {
        let mut view = MapView::new(spawn);
        view.resize(w, h);
        view.pan(pan);

        let px = [px_u[0] * view.size[0], px_u[1] * view.size[1]];
        let world = view.world(px);
        let back = view.pixel(world);
        for i in 0..2 {
            prop_assert!((px[i] - back[i]).abs() < 1e-6);
        }

        view.zoom(px, factor);
        let w_after = view.world(px);
        let edge = f64::from(WORLD_LIMIT) - 100.0;
        if view.center.iter().all(|c| c.abs() < edge) {
            for i in 0..2 {
                prop_assert!((world[i] - w_after[i]).abs() < 1e-5);
            }
        }

        let tiles = view.visible();
        prop_assert!(!tiles.is_empty() && tiles.len() <= 1024);
        let unique: BTreeSet<_> = tiles.iter().copied().collect();
        prop_assert_eq!(unique.len(), tiles.len());
        let center_tile = view.center.map(|v| (v / f64::from(TILE)).floor() as i32);
        prop_assert!(unique.contains(&center_tile));
        let dist = |k: [i32; 2]| {
            let d0 = (f64::from(k[0]) + 0.5) * f64::from(TILE) - view.center[0];
            let d1 = (f64::from(k[1]) + 0.5) * f64::from(TILE) - view.center[1];
            (d0 * d0 + d1 * d1) as u64
        };
        for pair in tiles.windows(2) {
            prop_assert!(dist(pair[0]) <= dist(pair[1]));
        }

        let text = format!(" {loc_x} , {loc_z} ").replace('-', if unicode_minus { "−" } else { "-" });
        prop_assert_eq!(parse_location(&text), Some([loc_x, loc_z]));
        prop_assert_eq!(parse_location(&format!("{}, 0", WORLD_LIMIT + 1)), None);
    }
}

proptest! {
    #![proptest_config(prop_config(64, 32))]

    #[test]
    fn grid_touched_rebuilds_match_full_rebuild_across_chunk_seams(
        spec in mesh_volume_spec(),
        uncertain_seed in prop::collection::vec(0u8..5, 1..=64),
        reveal in any::<bool>(),
        edits in prop::collection::vec((0u32..8192, 0u8..3), 1..=12),
        layer_picks in [0u32..128, 0u32..128, 0u32..128],
        lower_idx in 0usize..3,
    ) {
        let v = spec.build();
        let models = cube_models(&v);
        let mut selection = Selection::new(&v);
        for k in 0..v.bounds.volume() {
            if uncertain_seed[k as usize % uncertain_seed.len()] == 0 {
                selection.set_suggestion(k, Class::Uncertain, false);
            }
        }
        let mut grid = Grid::new(&v, models, selection);
        grid.reveal = reveal;

        let starts = grid.batches();
        let mut cached: BTreeMap<[u32; 3], _> = starts
            .iter()
            .map(|&s| (s, grid.build(s).unwrap()))
            .collect();

        for (&start, batch) in &cached {
            let expected_h = (batch.end[1] - start[1]) as usize;
            prop_assert_eq!(batch.layers.len(), expected_h + 1);
            prop_assert_eq!(batch.translucent_layers.len(), expected_h + 1);
            prop_assert_eq!(batch.layers[0], 0);
            prop_assert_eq!(*batch.layers.last().unwrap() as usize, batch.faces.len());
            prop_assert_eq!(batch.translucent_layers[0], 0);
            prop_assert_eq!(
                *batch.translucent_layers.last().unwrap() as usize,
                batch.translucent.len()
            );
            for dy in 0..expected_h {
                let y = start[1] + dy as u32;
                let lo = batch.layers[dy] as usize;
                let hi = batch.layers[dy + 1] as usize;
                prop_assert!(lo <= hi);
                for &[key, _] in &batch.faces[lo..hi] {
                    let ay = v.anchor(key).unwrap()[1].abs_diff(v.bounds.min[1]);
                    prop_assert_eq!(ay, y);
                }
                let tlo = batch.translucent_layers[dy] as usize;
                let thi = batch.translucent_layers[dy + 1] as usize;
                prop_assert!(tlo <= thi);
                for &[key, _] in &batch.translucent[tlo..thi] {
                    let ay = v.anchor(key).unwrap()[1].abs_diff(v.bounds.min[1]);
                    prop_assert_eq!(ay, y);
                }
            }
        }

        let mut changed = Vec::new();
        for axis in 0..3 {
            let seam = CHUNK[axis];
            if spec.size[axis] as u32 > seam {
                for offset in [seam - 1, seam] {
                    let mut p = v.bounds.min;
                    p[axis] += offset as i32;
                    let k = v.bounds.offset(p);
                    if grid.cells[k as usize] != 0 {
                        changed.push((k, 0u8));
                    }
                }
            }
        }
        let total = grid.selection.bytes().len() as u32;
        for (raw_k, act) in edits {
            let k = raw_k % total;
            if (k as usize) < grid.cells.len() && grid.cells[k as usize] == 0 {
                continue;
            }
            changed.push((k, act));
        }
        for &(k, act) in &changed {
            let next = match act {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            };
            grid.selection.set_override(k, next);
        }
        let dirty = grid.touched(&v, changed.iter().map(|&(k, _)| k));
        for &start in &dirty {
            cached.insert(start, grid.build(start).unwrap());
        }
        for &start in &starts {
            let fresh = grid.build(start).unwrap();
            let inc = &cached[&start];
            prop_assert_eq!(&inc.faces, &fresh.faces);
            prop_assert_eq!(&inc.translucent, &fresh.translucent);
            prop_assert_eq!(&inc.layers, &fresh.layers);
            prop_assert_eq!(&inc.translucent_layers, &fresh.translucent_layers);
        }

        let dims = v.bounds.size();
        for axis in 0..3 {
            let layer = layer_picks[axis] % dims[axis];
            let lower = if axis == 1 {
                [Lower::Visible, Lower::Dimmed, Lower::Hidden][lower_idx]
            } else {
                Lower::Hidden
            };
            let cut = Cut { axis, layer, lower };
            let batches = grid.slice(cut).unwrap();
            for batch in batches {
                for &[key, _] in batch.faces.iter().chain(&batch.translucent) {
                    let p = v.anchor(key).unwrap();
                    prop_assert_eq!(p[axis].abs_diff(v.bounds.min[axis]), layer);
                }
            }
            if axis != 1 {
                let bad_lower = Cut {
                    axis,
                    layer,
                    lower: Lower::Visible,
                };
                prop_assert!(grid.slice(bad_lower).is_err());
            }
            let out_of_bounds = Cut {
                axis,
                layer: dims[axis],
                lower,
            };
            prop_assert!(grid.slice(out_of_bounds).is_err());
        }
    }

    #[test]
    fn touched_rebuilds_neighbor_chunk_when_only_a_seam_cell_changes(
        axis in 0usize..3,
        extra in 1i32..=2,
        min in [-20i32..=4, -20i32..=4, -20i32..=4],
        other_coords in [0u32..3, 0u32..3, 0u32..3],
        side in 0usize..2,
    ) {
        let mut size = [3i32; 3];
        size[axis] = CHUNK[axis] as i32 + extra;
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

        let offset = if side == 0 { CHUNK[axis] - 1 } else { CHUNK[axis] };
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
        prop_assert_eq!(starts.len(), 2);
        let mut cached: BTreeMap<[u32; 3], _> = starts
            .iter()
            .map(|&s| (s, grid.build(s).unwrap()))
            .collect();

        let mut local = other_coords;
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
        prop_assert_eq!(&dirty, &expected, "axis={} extra={} offset={}", axis, extra, offset);
        for &start in &dirty {
            cached.insert(start, grid.build(start).unwrap());
        }
        for &start in &starts {
            let fresh = grid.build(start).unwrap();
            prop_assert_eq!(&cached[&start].faces, &fresh.faces);
        }
    }
}
