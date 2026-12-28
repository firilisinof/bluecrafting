use std::{
    collections::BTreeMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    fs::File,
    io::Write,
    path::Path,
};

use anyhow::Result;
use blueprint::{ATLAS_WIDTH, Bounds, Decoration, Models, State, Template, Volume};
use minecraft::assets::GameData;
use serde_json::json;
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

struct Canvas {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

impl Canvas {
    fn solid(w: u32, h: u32, color: [u8; 4]) -> Self {
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..(w * h) {
            rgba.extend_from_slice(&color);
        }
        Self { w, h, rgba }
    }

    fn fill(&mut self, x0: u32, y0: u32, rw: u32, rh: u32, color: [u8; 4]) {
        for y in y0..(y0 + rh).min(self.h) {
            for x in x0..(x0 + rw).min(self.w) {
                let i = ((y * self.w + x) * 4) as usize;
                self.rgba[i..i + 4].copy_from_slice(&color);
            }
        }
    }

    fn encode(self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.w, self.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&self.rgba).unwrap();
        writer.finish().unwrap();
        out
    }
}

fn state(id: &str, props: &[(&str, &str)]) -> State {
    State {
        name: format!("minecraft:{id}"),
        properties: props
            .iter()
            .map(|&(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
    }
}

// distinct marker colors placed inside expected Java UV rectangles
const MARK_BED_HEAD_TOP: [u8; 4] = [221, 31, 41, 255];
const MARK_BED_FOOT_TOP: [u8; 4] = [31, 211, 41, 255];
const BED_SIDES: [(u32, u32, [u8; 4]); 4] = [
    (0, 6, [29, 68, 210, 255]),
    (22, 6, [225, 175, 30, 255]),
    (0, 28, [85, 180, 195, 255]),
    (22, 28, [195, 55, 144, 255]),
];
const MARK_SIGN_FRONT: [u8; 4] = [201, 111, 51, 255];
const MARK_HANG_CHAIN: [u8; 4] = [181, 151, 31, 255];
const MARK_BANNER_CLOTH: [u8; 4] = [211, 61, 191, 255];
const MARK_SKULL_FRONT: [u8; 4] = [231, 221, 171, 255];
const MARK_PIGLIN_SNOUT: [u8; 4] = [221, 131, 111, 255];
const MARK_DRAGON_SKULL: [u8; 4] = [91, 41, 131, 255];
const MARK_SHULKER_LID: [u8; 4] = [141, 51, 231, 255];
const MARK_POT_SIDE: [u8; 4] = [165, 85, 45, 255];
const MARK_CONDUIT_FRONT: [u8; 4] = [41, 211, 221, 255];
const MARK_BELL_BODY: [u8; 4] = [241, 201, 31, 255];
const MARK_BOOK_COVER: [u8; 4] = [191, 41, 71, 255];
const MARK_CHEST_LID: [u8; 4] = [171, 121, 51, 255];
const MARK_GOLEM_HEAD: [u8; 4] = [191, 101, 61, 255];

fn build_synthetic_jar(path: &Path, release: &str, version: i32) -> Result<()> {
    let mut zip = ZipWriter::new(File::create(path)?);
    let mut put = |name: &str, data: &[u8]| -> Result<()> {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(data)?;
        Ok(())
    };

    put(
        "version.json",
        serde_json::to_vec(&json!({"id": release, "world_version": version}))?.as_slice(),
    )?;
    put(
        "assets/minecraft/lang/en_us.json",
        serde_json::to_vec(&json!({
            "block.minecraft.red_bed": "Red Bed",
            "block.minecraft.oak_sign": "Oak Sign",
            "block.minecraft.bell": "Bell",
            "block.minecraft.lectern": "Lectern"
        }))?
        .as_slice(),
    )?;

    let cube = serde_json::to_vec(&json!({
        "textures": {"all": "block/stone"},
        "elements": [{
            "from": [0, 0, 0],
            "to": [16, 16, 16],
            "faces": {
                "north": {"texture": "#all"},
                "south": {"texture": "#all"},
                "east": {"texture": "#all"},
                "west": {"texture": "#all"},
                "down": {"texture": "#all"},
                "up": {"texture": "#all"}
            }
        }]
    }))?;
    put("assets/minecraft/models/block/base_cube.json", &cube)?;
    let bs =
        serde_json::to_vec(&json!({"variants": {"": {"model": "minecraft:block/base_cube"}}}))?;
    for id in ["bell", "enchanting_table", "lectern", "red_bed", "oak_sign"] {
        put(&format!("assets/minecraft/blockstates/{id}.json"), &bs)?;
    }

    put(
        "data/minecraft/painting_variant/kebab.json",
        serde_json::to_vec(&json!({"asset_id": "minecraft:kebab", "width": 1, "height": 1}))?
            .as_slice(),
    )?;
    put("data/minecraft/recipe/test.json", b"{}")?;

    let tex16 = Canvas::solid(16, 16, [120, 120, 120, 255]).encode();
    let tex64 = Canvas::solid(64, 64, [110, 110, 110, 255]).encode();
    let tex64x32 = Canvas::solid(64, 32, [110, 110, 110, 255]).encode();
    let tex32 = Canvas::solid(32, 32, [110, 110, 110, 255]).encode();
    let tex128 = Canvas::solid(128, 128, [240, 240, 240, 255]).encode();

    for name in [
        "block/stone",
        "block/item_frame",
        "block/glow_item_frame",
        "block/birch_planks",
        "item/barrier",
        "item/structure_void",
        "item/light_15",
        "item/diamond",
        "entity/end_portal",
        "entity/decorated_pot/arms_up_pottery_pattern",
        "painting/kebab",
        "painting/back",
    ] {
        put(&format!("assets/minecraft/textures/{name}.png"), &tex16)?;
    }
    for name in [
        "entity/banner_base",
        "entity/banner/stripe_top",
        "entity/shulker/shulker",
        "entity/player/wide/steve",
        "entity/zombie/zombie",
        "entity/chest/normal_left",
        "entity/chest/normal_right",
        "entity/chest/ender",
        "entity/chest/trapped",
        "entity/chest/copper",
        "entity/chest/copper_exposed",
        "entity/copper_golem/exposed_copper_golem",
        "entity/copper_golem/copper_golem_exposed",
    ] {
        put(&format!("assets/minecraft/textures/{name}.png"), &tex64)?;
    }
    for name in ["entity/skeleton/wither_skeleton", "entity/creeper/creeper"] {
        put(&format!("assets/minecraft/textures/{name}.png"), &tex64x32)?;
    }
    put(
        "assets/minecraft/textures/entity/decorated_pot/decorated_pot_base.png",
        &tex32,
    )?;
    put("assets/minecraft/textures/font/ascii.png", &tex128)?;

    // marker-painted entity skins verifying exact UV rectangles
    let mut bed = Canvas::solid(64, 64, [80, 80, 80, 255]);
    bed.fill(6, 6, 16, 16, MARK_BED_HEAD_TOP);
    bed.fill(6, 28, 16, 16, MARK_BED_FOOT_TOP);
    for (x, y, color) in BED_SIDES {
        bed.fill(x, y, 6, 16, color);
    }
    put(
        "assets/minecraft/textures/entity/bed/red.png",
        &bed.encode(),
    )?;

    let mut sign = Canvas::solid(64, 32, [80, 80, 80, 255]);
    sign.fill(2, 2, 24, 12, MARK_SIGN_FRONT);
    put(
        "assets/minecraft/textures/entity/signs/oak.png",
        &sign.encode(),
    )?;

    let mut hsign = Canvas::solid(64, 32, [80, 80, 80, 255]);
    hsign.fill(13, 6, 14, 6, MARK_HANG_CHAIN);
    put(
        "assets/minecraft/textures/entity/signs/hanging/oak.png",
        &hsign.encode(),
    )?;

    let mut banner = Canvas::solid(64, 64, [80, 80, 80, 255]);
    banner.fill(1, 1, 20, 40, MARK_BANNER_CLOTH);
    put(
        "assets/minecraft/textures/entity/banner/base.png",
        &banner.encode(),
    )?;

    let mut skull = Canvas::solid(64, 32, [80, 80, 80, 255]);
    skull.fill(8, 8, 8, 8, MARK_SKULL_FRONT);
    put(
        "assets/minecraft/textures/entity/skeleton/skeleton.png",
        &skull.encode(),
    )?;

    let mut piglin = Canvas::solid(64, 64, [80, 80, 80, 255]);
    piglin.fill(32, 2, 4, 4, MARK_PIGLIN_SNOUT);
    put(
        "assets/minecraft/textures/entity/piglin/piglin.png",
        &piglin.encode(),
    )?;

    let mut dragon = Canvas::solid(256, 256, [80, 80, 80, 255]);
    dragon.fill(128, 46, 16, 16, MARK_DRAGON_SKULL);
    put(
        "assets/minecraft/textures/entity/enderdragon/dragon.png",
        &dragon.encode(),
    )?;

    let mut shulker = Canvas::solid(64, 64, [80, 80, 80, 255]);
    shulker.fill(16, 0, 16, 16, MARK_SHULKER_LID);
    put(
        "assets/minecraft/textures/entity/shulker/shulker_purple.png",
        &shulker.encode(),
    )?;

    let mut pot = Canvas::solid(16, 16, [80, 80, 80, 255]);
    pot.fill(1, 0, 14, 16, MARK_POT_SIDE);
    put(
        "assets/minecraft/textures/entity/decorated_pot/decorated_pot_side.png",
        &pot.encode(),
    )?;

    let mut conduit = Canvas::solid(32, 16, [80, 80, 80, 255]);
    conduit.fill(6, 6, 6, 6, MARK_CONDUIT_FRONT);
    put(
        "assets/minecraft/textures/entity/conduit/base.png",
        &conduit.encode(),
    )?;

    let mut bell = Canvas::solid(32, 32, [80, 80, 80, 255]);
    bell.fill(6, 6, 6, 7, MARK_BELL_BODY);
    put(
        "assets/minecraft/textures/entity/bell/bell_body.png",
        &bell.encode(),
    )?;

    let mut book = Canvas::solid(64, 32, [80, 80, 80, 255]);
    book.fill(0, 0, 6, 10, MARK_BOOK_COVER);
    put(
        "assets/minecraft/textures/entity/enchanting_table_book.png",
        &book.encode(),
    )?;

    let mut chest = Canvas::solid(64, 64, [80, 80, 80, 255]);
    chest.fill(14, 0, 14, 14, MARK_CHEST_LID);
    put(
        "assets/minecraft/textures/entity/chest/normal.png",
        &chest.encode(),
    )?;

    let mut golem = Canvas::solid(64, 64, [80, 80, 80, 255]);
    golem.fill(10, 10, 8, 5, MARK_GOLEM_HEAD);
    put(
        "assets/minecraft/textures/entity/copper_golem/copper_golem.png",
        &golem.encode(),
    )?;

    zip.finish()?;
    Ok(())
}

fn volume_of(palette: Vec<State>, decorations: Vec<Decoration>) -> Volume {
    let n = palette.len().max(1) as i32;
    let bounds = Bounds {
        min: [0, 0, 0],
        max: [n - 1, 0, 0],
    };
    let cells: Vec<u16> = (0..n as u16).collect();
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
        decorations,
        sections,
    };
    v.validate().unwrap();
    v
}

fn corners(f: &Template) -> [[f32; 3]; 4] {
    let p = [f[0][0], f[0][1], f[0][2]];
    let u = [f[1][0], f[1][1], f[1][2]];
    let v = [f[2][0], f[2][1], f[2][2]];
    [
        p,
        [p[0] + u[0], p[1] + u[1], p[2] + u[2]],
        [p[0] + v[0], p[1] + v[1], p[2] + v[2]],
        [p[0] + u[0] + v[0], p[1] + u[1] + v[1], p[2] + u[2] + v[2]],
    ]
}

fn bbox_px(faces: &[Template]) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for f in faces {
        for c in corners(f) {
            for a in 0..3 {
                lo[a] = lo[a].min(c[a] * 16.);
                hi[a] = hi[a].max(c[a] * 16.);
            }
        }
    }
    (lo, hi)
}

fn assert_bbox(faces: &[Template], exp_lo: [f32; 3], exp_hi: [f32; 3], label: &str) {
    let (lo, hi) = bbox_px(faces);
    for a in 0..3 {
        assert!(
            (lo[a] - exp_lo[a]).abs() < 0.08 && (hi[a] - exp_hi[a]).abs() < 0.08,
            "{label} axis {a}: got [{:.2}, {:.2}], expected [{:.2}, {:.2}]",
            lo[a],
            hi[a],
            exp_lo[a],
            exp_hi[a]
        );
    }
}

fn state_faces(models: &Models, idx: usize) -> &[Template] {
    let s = &models.states[idx];
    assert!(!s.missing, "palette index {idx} baked as missing");
    &models.faces[s.start as usize..s.end as usize]
}

fn rotate_y_center(p: [f32; 3], angle: f32) -> [f32; 3] {
    let dx = p[0] - 0.5;
    let dz = p[2] - 0.5;
    let (s, c) = angle.sin_cos();
    [0.5 + dx * c + dz * s, p[1], 0.5 - dx * s + dz * c]
}

fn assert_rotated_around_y(base: &[Template], rotated: &[Template], angle: f32, label: &str) {
    assert_eq!(base.len(), rotated.len(), "{label}: face count mismatch");
    for (i, (a, b)) in base.iter().zip(rotated).enumerate() {
        let ca = corners(a).map(|p| rotate_y_center(p, angle));
        let cb = corners(b);
        for (k, (pa, pb)) in ca.iter().zip(&cb).enumerate() {
            for axis in 0..3 {
                assert!(
                    (pa[axis] - pb[axis]).abs() < 1e-3,
                    "{label} face {i} corner {k} axis {axis}: expected {:.4}, got {:.4}",
                    pa[axis],
                    pb[axis]
                );
            }
        }
    }
}

fn sample_face_center_rgba(models: &Models, f: &Template) -> [u8; 4] {
    let u = f[3][0] + 0.5 * f[3][2] + 0.5 * f[4][0];
    let v = f[3][1] + 0.5 * f[3][3] + 0.5 * f[4][1];
    let x = (u.floor() as usize).min(ATLAS_WIDTH - 1);
    let y = v.floor() as usize;
    let idx = (y * ATLAS_WIDTH + x) * 4;
    [
        models.pixels[idx],
        models.pixels[idx + 1],
        models.pixels[idx + 2],
        models.pixels[idx + 3],
    ]
}

fn assert_has_marker_pixel(
    models: &Models,
    faces: &[Template],
    expected_rgba: [u8; 4],
    expected_uv_size: [f32; 2],
    label: &str,
) {
    let found = faces.iter().any(|f| {
        let rgba = sample_face_center_rgba(models, f);
        let uw = (f[3][2].hypot(f[3][3]) - expected_uv_size[0]).abs() < 0.05;
        let vh = (f[4][0].hypot(f[4][1]) - expected_uv_size[1]).abs() < 0.05;
        rgba == expected_rgba && uw && vh
    });
    assert!(
        found,
        "{label}: no face sampled marker {expected_rgba:?} with UV size {expected_uv_size:?}"
    );
}

fn push_state(palette: &mut Vec<State>, s: State) -> usize {
    let i = palette.len();
    palette.push(s);
    i
}

fn push_facings(palette: &mut Vec<State>, id: &str, extra: &[(&str, &str)]) -> [usize; 4] {
    ["south", "north", "east", "west"].map(|dir| {
        let mut props = extra.to_vec();
        props.push(("facing", dir));
        push_state(palette, state(id, &props))
    })
}

fn push_rotations(palette: &mut Vec<State>, id: &str, extra: &[(&str, &str)]) -> [usize; 3] {
    ["0", "2", "5"].map(|rot| {
        let mut props = extra.to_vec();
        props.push(("rotation", rot));
        push_state(palette, state(id, &props))
    })
}

#[test]
fn special_models_match_java_bounds_rotations_and_texture_rects() -> Result<()> {
    let temp = tempdir()?;
    let jar = temp.path().join("1.21.jar");
    build_synthetic_jar(&jar, "1.21", 3953)?;
    let data = GameData::load(&jar, |_| Ok(()))?;

    let mut palette = vec![state("air", &[])];
    let bed_head = push_facings(&mut palette, "red_bed", &[("part", "head")]);
    let bed_foot = push_facings(&mut palette, "red_bed", &[("part", "foot")]);
    let sign_stand = push_rotations(&mut palette, "oak_sign", &[]);
    let sign_wall = push_facings(&mut palette, "oak_wall_sign", &[]);
    let hsign_att = push_rotations(&mut palette, "oak_hanging_sign", &[("attached", "true")]);
    let hsign_loose = push_rotations(&mut palette, "oak_hanging_sign", &[("attached", "false")]);
    let hsign_wall = push_facings(&mut palette, "oak_wall_hanging_sign", &[]);
    let banner_stand = push_rotations(&mut palette, "blue_banner", &[]);
    let banner_wall = push_facings(&mut palette, "blue_wall_banner", &[]);
    let skull_floor = push_rotations(&mut palette, "skeleton_skull", &[]);
    let skull_wall = push_facings(&mut palette, "skeleton_wall_skull", &[]);
    let wither = push_state(
        &mut palette,
        state("wither_skeleton_skull", &[("rotation", "0")]),
    );
    let zombie = push_state(&mut palette, state("zombie_head", &[("rotation", "0")]));
    let creeper = push_state(&mut palette, state("creeper_head", &[("rotation", "0")]));
    let player = push_state(&mut palette, state("player_head", &[("rotation", "0")]));
    let piglin = push_rotations(&mut palette, "piglin_head", &[]);
    let dragon = push_rotations(&mut palette, "dragon_head", &[]);
    let dragon_wall = push_facings(&mut palette, "dragon_wall_head", &[]);

    // all 6 shulker facings
    let shulker_plain = push_state(&mut palette, state("shulker_box", &[("facing", "up")]));
    let shulker_6 = ["up", "down", "north", "south", "east", "west"]
        .map(|f| push_state(&mut palette, state("purple_shulker_box", &[("facing", f)])));

    let pot = push_facings(&mut palette, "decorated_pot", &[]);
    let conduit = push_state(&mut palette, state("conduit", &[]));
    let barrier = push_state(&mut palette, state("barrier", &[]));
    let structure_void = push_state(&mut palette, state("structure_void", &[]));
    let light = push_state(&mut palette, state("light", &[]));
    let end_portal = push_state(&mut palette, state("end_portal", &[]));
    let end_gateway = push_state(&mut palette, state("end_gateway", &[]));
    let bell = push_facings(&mut palette, "bell", &[]);
    let enchanting = push_state(&mut palette, state("enchanting_table", &[]));
    let lectern_empty = push_state(
        &mut palette,
        state("lectern", &[("facing", "south"), ("has_book", "false")]),
    );
    let lectern_book = push_facings(&mut palette, "lectern", &[("has_book", "true")]);
    let chest_single = push_facings(&mut palette, "chest", &[("type", "single")]);
    let chest_left = push_state(
        &mut palette,
        state("chest", &[("facing", "south"), ("type", "left")]),
    );
    let chest_right = push_state(
        &mut palette,
        state("chest", &[("facing", "south"), ("type", "right")]),
    );
    let chest_ender = push_state(&mut palette, state("ender_chest", &[("facing", "south")]));
    let chest_trapped = push_state(&mut palette, state("trapped_chest", &[("facing", "south")]));
    let chest_copper = push_state(
        &mut palette,
        state("waxed_exposed_copper_chest", &[("facing", "south")]),
    );
    let golem_stand = push_facings(
        &mut palette,
        "copper_golem_statue",
        &[("copper_golem_pose", "standing")],
    );
    let golem_sit = push_state(
        &mut palette,
        state(
            "copper_golem_statue",
            &[("facing", "south"), ("copper_golem_pose", "sitting")],
        ),
    );
    let golem_run = push_state(
        &mut palette,
        state(
            "copper_golem_statue",
            &[("facing", "south"), ("copper_golem_pose", "running")],
        ),
    );
    let golem_star = push_state(
        &mut palette,
        state(
            "copper_golem_statue",
            &[("facing", "south"), ("copper_golem_pose", "star")],
        ),
    );
    let golem_exposed = push_state(
        &mut palette,
        state("waxed_exposed_copper_golem_statue", &[("facing", "south")]),
    );

    let vol = volume_of(palette, vec![]);
    let models = data.bake(&vol, || Ok(()))?;

    // helper to verify south/north/east/west rotations around block center
    let check_4_facings_from = |ids: [usize; 4], skip: usize, name: &str| {
        let base = &state_faces(&models, ids[0])[skip..];
        assert_rotated_around_y(
            base,
            &state_faces(&models, ids[1])[skip..],
            PI,
            &format!("{name} north"),
        );
        assert_rotated_around_y(
            base,
            &state_faces(&models, ids[2])[skip..],
            FRAC_PI_2,
            &format!("{name} east"),
        );
        assert_rotated_around_y(
            base,
            &state_faces(&models, ids[3])[skip..],
            -FRAC_PI_2,
            &format!("{name} west"),
        );
    };
    let check_4_facings = |ids: [usize; 4], name: &str| check_4_facings_from(ids, 0, name);
    let check_rotations = |ids: [usize; 3], name: &str| {
        let base = state_faces(&models, ids[0]);
        assert_rotated_around_y(
            base,
            state_faces(&models, ids[1]),
            -2. * TAU / 16.,
            &format!("{name} rot=2"),
        );
        assert_rotated_around_y(
            base,
            state_faces(&models, ids[2]),
            -5. * TAU / 16.,
            &format!("{name} rot=5"),
        );
    };

    // 1. beds: mattress [0,3,0]..[16,9,16], head legs at Z [13,16], foot legs at Z [0,3]
    let bh = state_faces(&models, bed_head[0]);
    let bf = state_faces(&models, bed_foot[0]);
    assert_eq!(bh.len(), 18);
    assert_eq!(bf.len(), 18);
    assert_bbox(bh, [0., 0., 0.], [16., 9., 16.], "bed head");
    assert_bbox(bf, [0., 0., 0.], [16., 9., 16.], "bed foot");
    let head_legs: Vec<_> = bh
        .iter()
        .copied()
        .filter(|f| bbox_px(&[*f]).0[1] < 2.9)
        .collect();
    let foot_legs: Vec<_> = bf
        .iter()
        .copied()
        .filter(|f| bbox_px(&[*f]).0[1] < 2.9)
        .collect();
    assert_bbox(&head_legs, [0., 0., 13.], [16., 3., 16.], "bed head legs");
    assert_bbox(&foot_legs, [0., 0., 0.], [16., 3., 3.], "bed foot legs");
    assert_has_marker_pixel(&models, bh, MARK_BED_HEAD_TOP, [16., 16.], "bed head UV");
    assert_has_marker_pixel(&models, bf, MARK_BED_FOOT_TOP, [16., 16.], "bed foot UV");
    // on a south-facing bed, the left strip of the skin covers the east edge
    for (x, row, color) in BED_SIDES {
        let half = if row == 6 { bh } else { bf };
        let edge = if x == 0 { 16. } else { 0. };
        let side = half
            .iter()
            .find(|f| {
                let (lo, hi) = bbox_px(std::slice::from_ref(f));
                lo == [edge, 3., 0.] && hi == [edge, 9., 16.]
            })
            .expect("missing mattress side");
        assert_has_marker_pixel(
            &models,
            std::slice::from_ref(side),
            color,
            [6., 16.],
            &format!("bed side UV at {x},{row}"),
        );
    }
    check_4_facings(bed_head, "bed_head");
    check_4_facings(bed_foot, "bed_foot");

    // 2. signs: standing, wall, hanging (attached & loose), wall hanging
    let ss = state_faces(&models, sign_stand[0]);
    assert_eq!(ss.len(), 12);
    assert_bbox(ss, [0., 0., 7.3], [16., 17.5, 8.7], "standing sign");
    assert_has_marker_pixel(&models, ss, MARK_SIGN_FRONT, [24., 12.], "standing sign UV");
    check_rotations(sign_stand, "oak_sign");

    let sw = state_faces(&models, sign_wall[0]);
    assert_eq!(sw.len(), 6);
    assert_bbox(sw, [0., 3.5, 0.33], [16., 11.5, 1.67], "wall sign");
    assert_has_marker_pixel(&models, sw, MARK_SIGN_FRONT, [24., 12.], "wall sign UV");
    check_4_facings(sign_wall, "oak_wall_sign");

    let ha = state_faces(&models, hsign_att[0]);
    assert_eq!(ha.len(), 8);
    // attached chain plate must span Y=10..16 so top reaches 16 px
    assert_bbox(ha, [1., 0., 7.], [15., 16., 9.], "hanging sign attached");
    assert_has_marker_pixel(
        &models,
        ha,
        MARK_HANG_CHAIN,
        [14., 6.],
        "hanging sign chain UV",
    );
    check_rotations(hsign_att, "oak_hanging_sign_attached");

    let hl = state_faces(&models, hsign_loose[0]);
    assert_eq!(hl.len(), 14);
    assert_bbox(hl, [1., 0., 6.94], [15., 16., 9.06], "hanging sign loose");
    check_rotations(hsign_loose, "oak_hanging_sign_loose");

    let hw = state_faces(&models, hsign_wall[0]);
    assert_eq!(hw.len(), 20);
    assert_bbox(hw, [0., 0., 6.], [16., 16., 10.], "wall hanging sign");
    check_4_facings(hsign_wall, "oak_wall_hanging_sign");

    // 3. banners: standing cloth sits high at Y [1.33, 28.0], pole + bar up to 28.8
    let bs = state_faces(&models, banner_stand[0]);
    assert_eq!(bs.len(), 18);
    assert_bbox(bs, [1.3, 0., 7.32], [14.7, 28.8, 9.0], "standing banner");
    assert_bbox(
        &bs[12..18],
        [1.33, 1.33, 8.6],
        [14.67, 28.0, 9.0],
        "standing banner cloth",
    );
    assert_has_marker_pixel(
        &models,
        bs,
        MARK_BANNER_CLOTH,
        [20., 40.],
        "standing banner UV",
    );
    check_rotations(banner_stand, "blue_banner");

    let bw = state_faces(&models, banner_wall[0]);
    assert_eq!(bw.len(), 12);
    assert_bbox(bw, [1.3, -13.67, 1.4], [14.7, 13.8, 3.0], "wall banner");
    check_4_facings(banner_wall, "blue_wall_banner");

    // 4. skulls and heads (all 7 types + wall variants)
    let sk = state_faces(&models, skull_floor[0]);
    assert_eq!(sk.len(), 6);
    assert_bbox(sk, [4., 0., 4.], [12., 8., 12.], "skeleton skull");
    assert_has_marker_pixel(&models, sk, MARK_SKULL_FRONT, [8., 8.], "skeleton skull UV");
    check_rotations(skull_floor, "skeleton_skull");

    let skw = state_faces(&models, skull_wall[0]);
    assert_eq!(skw.len(), 6);
    assert_bbox(skw, [4., 4., 0.], [12., 12., 8.], "skeleton wall skull");
    check_4_facings(skull_wall, "skeleton_wall_skull");

    for idx in [wither, zombie, creeper, player] {
        let f = state_faces(&models, idx);
        assert_eq!(f.len(), 6);
        assert_bbox(f, [4., 0., 4.], [12., 8., 12.], "standard head");
    }

    let pg = state_faces(&models, piglin[0]);
    assert_eq!(pg.len(), 36);
    // head [-5,5] plus ears at +/-4.5 tilted 0.52 rad outward by 5 px -> [0.58, 15.42]
    assert_bbox(pg, [0.58, 0., 4.], [15.42, 8., 13.], "piglin head");
    assert_has_marker_pixel(&models, pg, MARK_PIGLIN_SNOUT, [4., 4.], "piglin snout UV");
    check_rotations(piglin, "piglin_head");

    let dr = state_faces(&models, dragon[0]);
    assert_eq!(dr.len(), 42);
    assert_bbox(dr, [2., -2.03, 3.5], [14., 15., 26.], "dragon head");
    assert_has_marker_pixel(
        &models,
        dr,
        MARK_DRAGON_SKULL,
        [16., 16.],
        "dragon skull UV",
    );
    check_rotations(dragon, "dragon_head");

    let drw = state_faces(&models, dragon_wall[0]);
    assert_eq!(drw.len(), 42);
    assert_bbox(drw, [2., -0.03, 0.], [14., 17., 22.5], "dragon wall head");
    check_4_facings(dragon_wall, "dragon_wall_head");

    // 5. shulker boxes across all 6 facings: lid (faces 6..12) sits toward the facing direction
    assert_eq!(state_faces(&models, shulker_plain).len(), 12);
    let expected_lid_dir: [(&str, usize, f32); 6] = [
        ("up", 1, 1.0),
        ("down", 1, -1.0),
        ("north", 2, -1.0),
        ("south", 2, 1.0),
        ("east", 0, 1.0),
        ("west", 0, -1.0),
    ];
    for (i, &(name, axis, sign)) in expected_lid_dir.iter().enumerate() {
        let faces = state_faces(&models, shulker_6[i]);
        assert_eq!(faces.len(), 12);
        assert_bbox(
            faces,
            [-0.01, -0.01, -0.01],
            [16.01, 16.01, 16.01],
            &format!("shulker {name}"),
        );
        // the 12-pixel lid overlaps the eight-pixel base by four pixels
        let mut lo = [-0.01; 3];
        let mut hi = [16.01; 3];
        (lo[axis], hi[axis]) = if sign > 0. { (4., 16.) } else { (0., 12.) };
        assert_bbox(&faces[6..12], lo, hi, &format!("shulker {name} lid"));
        assert_has_marker_pixel(
            &models,
            faces,
            MARK_SHULKER_LID,
            [16., 16.],
            &format!("shulker {name} UV"),
        );
    }

    // 6. decorated pot, conduit, technical markers, end portal/gateway
    let pf = state_faces(&models, pot[0]);
    assert_eq!(pf.len(), 16);
    assert_bbox(pf, [1., 0., 1.], [15., 20., 15.], "decorated pot");
    assert_has_marker_pixel(&models, pf, MARK_POT_SIDE, [14., 16.], "decorated pot UV");
    check_4_facings(pot, "decorated_pot");

    let cf = state_faces(&models, conduit);
    assert_eq!(cf.len(), 6);
    assert_bbox(cf, [5., 5., 5.], [11., 11., 11.], "conduit");
    assert_has_marker_pixel(&models, cf, MARK_CONDUIT_FRONT, [6., 6.], "conduit UV");

    for (idx, name) in [
        (barrier, "barrier"),
        (structure_void, "structure_void"),
        (light, "light"),
    ] {
        let f = state_faces(&models, idx);
        assert_eq!(f.len(), 4);
        assert_bbox(f, [2., 2., 2.], [14., 14., 14.], name);
    }

    assert_bbox(
        state_faces(&models, end_portal),
        [0., 0., 0.],
        [16., 12., 16.],
        "end_portal",
    );
    assert_bbox(
        state_faces(&models, end_gateway),
        [0., 0., 0.],
        [16., 16., 16.],
        "end_gateway",
    );

    // 7. block-model add-ons: bell, enchanting table, lectern
    let bell_f = state_faces(&models, bell[0]);
    assert_eq!(bell_f.len(), 6 + 12);
    assert_bbox(&bell_f[6..], [4., 4., 4.], [12., 13., 12.], "bell body");
    assert_has_marker_pixel(
        &models,
        &bell_f[6..],
        MARK_BELL_BODY,
        [6., 7.],
        "bell body UV",
    );
    check_4_facings_from(bell, 6, "bell");

    let ench_f = state_faces(&models, enchanting);
    assert_eq!(ench_f.len(), 6 + 24);
    assert_bbox(
        &ench_f[6..],
        [2.04, 12.89, 3.83],
        [13.96, 19.79, 12.61],
        "enchanting book",
    );
    assert_has_marker_pixel(
        &models,
        &ench_f[6..],
        MARK_BOOK_COVER,
        [6., 10.],
        "enchanting book UV",
    );

    assert_eq!(state_faces(&models, lectern_empty).len(), 6);
    let lb = state_faces(&models, lectern_book[0]);
    assert_eq!(lb.len(), 6 + 24);
    assert_bbox(
        &lb[6..],
        [2.04, 14.11, 4.97],
        [13.96, 19.40, 14.66],
        "lectern book",
    );
    assert_has_marker_pixel(
        &models,
        &lb[6..],
        MARK_BOOK_COVER,
        [6., 10.],
        "lectern book UV",
    );
    check_4_facings_from(lectern_book, 6, "lectern");

    // 8. chests (single, double left/right, ender, trapped, copper)
    let cs = state_faces(&models, chest_single[0]);
    assert_eq!(cs.len(), 18);
    assert_bbox(cs, [1., 0., 1.], [15., 14., 16.], "single chest");
    assert_has_marker_pixel(&models, cs, MARK_CHEST_LID, [14., 14.], "single chest UV");
    check_4_facings(chest_single, "chest");
    assert_bbox(
        state_faces(&models, chest_left),
        [0., 0., 1.],
        [15., 14., 16.],
        "left double chest",
    );
    assert_bbox(
        state_faces(&models, chest_right),
        [1., 0., 1.],
        [16., 14., 16.],
        "right double chest",
    );
    for (idx, name) in [
        (chest_ender, "ender_chest"),
        (chest_trapped, "trapped_chest"),
        (chest_copper, "copper_chest"),
    ] {
        let f = state_faces(&models, idx);
        assert_eq!(f.len(), 18);
        assert_bbox(f, [1., 0., 1.], [15., 14., 16.], name);
    }

    // 9. copper golem statues across poses and facings
    let gs = state_faces(&models, golem_stand[0]);
    assert_eq!(gs.len(), 54);
    assert_bbox(gs, [1., 0., 3.], [15., 24., 14.], "golem standing");
    assert_has_marker_pixel(&models, gs, MARK_GOLEM_HEAD, [8., 5.], "golem head UV");
    check_4_facings(golem_stand, "copper_golem_statue");
    assert_bbox(
        state_faces(&models, golem_sit),
        [1., 0., 3.],
        [15., 20., 15.02],
        "golem sitting",
    );
    assert_eq!(state_faces(&models, golem_run).len(), 54);
    assert_eq!(state_faces(&models, golem_star).len(), 54);
    assert_eq!(state_faces(&models, golem_exposed).len(), 54);

    // 10. version >= 4903 falls through to ordinary block models for beds and signs,
    // and version >= 4786 uses copper_golem_<stage> skin naming
    let jar_modern = temp.path().join("26.4.jar");
    build_synthetic_jar(&jar_modern, "26.4.1", 5141)?;
    let modern = GameData::load(&jar_modern, |_| Ok(()))?;
    let modern_vol = volume_of(
        vec![
            state("air", &[]),
            state("red_bed", &[("part", "head")]),
            state("oak_sign", &[]),
            state("exposed_copper_golem_statue", &[("facing", "south")]),
        ],
        vec![],
    );
    let modern_models = modern.bake(&modern_vol, || Ok(()))?;
    assert_eq!(state_faces(&modern_models, 1).len(), 6);
    assert_eq!(state_faces(&modern_models, 2).len(), 6);
    assert_eq!(state_faces(&modern_models, 3).len(), 54);
    Ok(())
}

#[test]
fn decorations_place_sign_glyphs_inside_boards_and_bake_sherds_banners_frames_and_paintings()
-> Result<()> {
    let temp = tempdir()?;
    let jar = temp.path().join("1.21.jar");
    build_synthetic_jar(&jar, "1.21", 3953)?;
    let data = GameData::load(&jar, |_| Ok(()))?;

    let palette = vec![
        state("air", &[]),
        state("decorated_pot", &[("facing", "north")]),
        state("blue_banner", &[("rotation", "0")]),
        state("oak_sign", &[("rotation", "0")]),
        state("oak_wall_sign", &[("facing", "south")]),
        state(
            "oak_hanging_sign",
            &[("rotation", "0"), ("attached", "true")],
        ),
    ];
    let sign_details = |front: &str, back: &str| {
        BTreeMap::from([
            (
                "front_text".into(),
                json!({
                    "color": "white",
                    "has_glowing_text": true,
                    "messages": [
                        front,
                        {"text": "A ", "extra": [{"translate": "B"}]}
                    ]
                })
                .to_string(),
            ),
            (
                "back_text".into(),
                json!({"color": "black", "messages": [back]}).to_string(),
            ),
        ])
    };

    let decorations = vec![
        Decoration {
            id: "pot".into(),
            kind: "minecraft:decorated_pot".into(),
            anchor: [1, 0, 0],
            position: [1.5, 0.0, 0.5],
            rotation: [0., 0.],
            details: BTreeMap::from([(
                "sherds".into(),
                json!([
                    "minecraft:arms_up_pottery_sherd",
                    "minecraft:brick",
                    "minecraft:missing_pottery_sherd",
                    "minecraft:arms_up_pottery_sherd"
                ])
                .to_string(),
            )]),
        },
        Decoration {
            id: "banner".into(),
            kind: "minecraft:banner".into(),
            anchor: [2, 0, 0],
            position: [2.5, 0.0, 0.5],
            rotation: [0., 0.],
            details: BTreeMap::from([(
                "patterns".into(),
                json!([
                    {"pattern": "minecraft:stripe_top", "color": "yellow"},
                    {"pattern": "minecraft:unknown", "color": "red"}
                ])
                .to_string(),
            )]),
        },
        Decoration {
            id: "sign_standing".into(),
            kind: "minecraft:sign".into(),
            anchor: [3, 0, 0],
            position: [3.5, 0.0, 0.5],
            rotation: [0., 0.],
            details: sign_details("Hi!", "X"),
        },
        Decoration {
            id: "sign_wall".into(),
            kind: "minecraft:sign".into(),
            anchor: [4, 0, 0],
            position: [4.5, 0.0, 0.5],
            rotation: [0., 0.],
            details: sign_details("Hi!", "X"),
        },
        Decoration {
            id: "sign_hanging".into(),
            kind: "minecraft:sign".into(),
            anchor: [5, 0, 0],
            position: [5.5, 0.0, 0.5],
            rotation: [0., 0.],
            details: sign_details("Hi!", "X"),
        },
        Decoration {
            id: "frame".into(),
            kind: "minecraft:item_frame".into(),
            anchor: [0, 0, 0],
            position: [0.5, 0.5, 0.5],
            rotation: [0., 0.],
            details: BTreeMap::from([
                ("Facing".into(), "3".into()),
                ("ItemRotation".into(), "2".into()),
                (
                    "Item".into(),
                    json!({"id": "minecraft:diamond"}).to_string(),
                ),
            ]),
        },
        Decoration {
            id: "glow_frame".into(),
            kind: "minecraft:glow_item_frame".into(),
            anchor: [0, 0, 0],
            position: [0.5, 0.5, 0.5],
            rotation: [90., 0.],
            details: BTreeMap::from([
                ("Invisible".into(), "1".into()),
                (
                    "Item".into(),
                    json!({"id": "minecraft:diamond"}).to_string(),
                ),
            ]),
        },
        Decoration {
            id: "painting".into(),
            kind: "minecraft:painting".into(),
            anchor: [0, 0, 0],
            position: [0.5, 0.5, 0.5],
            rotation: [0., 0.],
            details: BTreeMap::from([
                ("facing".into(), "2".into()),
                ("variant".into(), json!("minecraft:kebab").to_string()),
            ]),
        },
        Decoration {
            id: "missing_painting".into(),
            kind: "minecraft:painting".into(),
            anchor: [0, 0, 0],
            position: [0.5, 0.5, 0.5],
            rotation: [0., 0.],
            details: BTreeMap::from([(
                "variant".into(),
                json!("minecraft:does_not_exist").to_string(),
            )]),
        },
    ];

    let vol = volume_of(palette, decorations);
    let models = data.bake(&vol, || Ok(()))?;
    assert_eq!(models.extras.len(), 9);

    let extra_faces = |i: usize| {
        let s = &models.extras[i].shape;
        &models.faces[s.start as usize..s.end as usize]
    };

    // pot: 2 matching sherd panels, banner: 2 panels (front + back)
    assert_eq!(extra_faces(0).len(), 2);
    assert_eq!(extra_faces(1).len(), 2);

    // sign glyphs must lie strictly inside each board's X/Y bounds and in front of its Z surface
    let sign_checks = [
        (
            2,
            [0.0f32, 9.5],
            [16.0f32, 17.5],
            8.0 + 2.0 / 3.0,
            8.0 - 2.0 / 3.0,
            "standing sign",
        ),
        (
            3,
            [0.0, 3.5],
            [16.0, 11.5],
            1.0 + 2.0 / 3.0,
            1.0 - 2.0 / 3.0,
            "wall sign",
        ),
        (4, [1.0, 0.0], [15.0, 10.0], 9.0, 7.0, "hanging sign"),
    ];
    for (extra_idx, [bx0, by0], [bx1, by1], front_z, back_z, label) in sign_checks {
        let glyphs = extra_faces(extra_idx);
        assert_eq!(glyphs.len(), 6, "{label}");
        // first 5 glyphs are front_text ("Hi!" + "A" + "B"), 6th is back_text ("X")
        for (gi, g) in glyphs.iter().enumerate() {
            let (glo, ghi) = bbox_px(&[*g]);
            assert!(
                glo[0] >= bx0 && ghi[0] <= bx1 && glo[1] >= by0 && ghi[1] <= by1,
                "{label} glyph {gi} outside board [{bx0}..{bx1}, {by0}..{by1}]: got [{:.2}..{:.2}, {:.2}..{:.2}]",
                glo[0],
                ghi[0],
                glo[1],
                ghi[1]
            );
            if gi < 5 {
                assert!(
                    glo[2] > front_z,
                    "{label} front glyph {gi} z={:.2} not in front of board z={:.2}",
                    glo[2],
                    front_z
                );
            } else {
                assert!(
                    ghi[2] < back_z,
                    "{label} back glyph {gi} z={:.2} not behind board z={:.2}",
                    ghi[2],
                    back_z
                );
            }
        }
    }

    // item frames and paintings
    assert_eq!(extra_faces(5).len(), 32);
    assert_eq!(extra_faces(6).len(), 2);
    assert_eq!(extra_faces(7).len(), 7);
    assert!(!models.extras[7].shape.missing);
    assert!(models.extras[8].shape.missing);
    assert!(!extra_faces(8).is_empty());
    Ok(())
}
