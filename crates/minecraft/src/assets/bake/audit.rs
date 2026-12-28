mod pictures;

use std::{collections::BTreeSet, env, path::Path};

use serde_json::Value;

use super::*;

fn state(id: &str) -> State {
    State {
        name: format!("minecraft:{id}"),
        properties: Default::default(),
    }
}

#[test]
fn java_tints_follow_the_block_and_stem_age() {
    for (name, expected) in [
        ("cherry_leaves", 0xffffff),
        ("oak_leaves", 0x77ab2f),
        ("potted_fern", 0x91bd59),
        ("pink_petals", 0x91bd59),
        ("water_cauldron", 0x3f76e4),
        ("attached_pumpkin_stem", 0xe0c71c),
        ("attached_melon_stem", 0xe0c71c),
    ] {
        assert_eq!(tint_rule(&state(name)), Some(rgb(expected)));
    }
    for id in ["melon_stem", "pumpkin_stem"] {
        let mut stem = state(id);
        for (age, expected) in [(0, 0x00ff00), (3, 0x60e70c), (7, 0xe0c71c)] {
            stem.properties.insert("age".into(), age.to_string());
            assert_eq!(tint_rule(&stem), Some(rgb(expected)));
        }
    }
    assert!(tint_rule(&state("mystery_leaves")).is_none());
}

fn collect<'a>(node: &'a Value, models: &mut BTreeSet<&'a str>) {
    match node {
        Value::Array(values) => {
            for v in values {
                collect(v, models)
            }
        }
        Value::Object(map) => {
            if let Some(name) = node.get("model").and_then(Value::as_str) {
                models.insert(name);
            }
            for child in map.values() {
                collect(child, models)
            }
        }
        _ => (),
    }
}

// use one concrete state per block, plus every referenced alternate model
fn representative(id: &str, definition: &Value) -> State {
    fn witness(expr: &Value, state: &mut State) {
        let Some(fields) = expr.as_object() else {
            return;
        };
        for (key, value) in fields {
            match key.as_str() {
                "OR" => witness(&value[0], state),
                "AND" => {
                    for condition in value.as_array().into_iter().flatten() {
                        witness(condition, state);
                    }
                }
                _ => {
                    if let Some(tag) = value.as_str() {
                        let v = if tag.starts_with('!') {
                            "false"
                        } else {
                            tag.split('|').next().unwrap()
                        };
                        state.properties.insert(key.clone(), v.into());
                    }
                }
            }
        }
    }

    let mut sample = state(id);
    if let Some(key) = definition["variants"]
        .as_object()
        .and_then(|v| v.keys().next())
    {
        for pair in key.split(',') {
            if let Some((name, value)) = pair.split_once('=') {
                sample.properties.insert(name.into(), value.into());
            }
        }
    } else if let Some(condition) = definition["multipart"]
        .as_array()
        .and_then(|cases| cases.iter().find_map(|c| c.get("when")))
    {
        witness(condition, &mut sample);
    }
    sample
}

// use the real local archive to follow even the weighted and multipart alternatives
#[test]
#[ignore = "uses a matching local Java client archive"]
fn audit_client_models() -> Result<()> {
    let path = env::var_os("BLUECRAFTING_JAR").context("Set BLUECRAFTING_JAR")?;
    let game = GameData::load(Path::new(&path), |_| Ok(()))?;
    let mut tint_ids = Vec::new();
    let mut count = 0usize;
    let mut model_ids = BTreeSet::new();
    let mut failures = Vec::new();
    let mut baker = Baker {
        atlas: Atlas::new(&game),
        faces: vec![],
        groups: Default::default(),
    };
    let mut boxes = Vec::new();
    for (name, bytes) in game.files() {
        let Some(id) = name
            .strip_prefix("assets/minecraft/blockstates/")
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        if count > 0 && count.is_multiple_of(32) {
            baker = Baker {
                atlas: Atlas::new(&game),
                faces: vec![],
                groups: Default::default(),
            };
        }
        count += 1;
        if id.ends_with("shulker_box") {
            boxes.push(id.to_owned());
        }
        let definition: Value = serde_json::from_slice(bytes)?;
        let sample = representative(id, &definition);
        if !sample.air() && crate::colors::known_color(id).is_none() {
            failures.push(format!("{id} has no map color"));
        }
        // wall banners share the item translation, with the wall qualifier from the state
        let base = id.replace("_wall_banner", "_banner");
        if !["block", "item", "entity"].iter().any(|key| {
            game.language
                .get(&format!("{key}.minecraft.{base}"))
                .is_some_and(|s| !s.trim().is_empty())
        }) {
            failures.push(format!("{id} has no English name"));
        }
        if let Err(why) = baker.block(&sample) {
            // a moving piston is a transient holder with deliberately empty geometry
            if id == "moving_piston" && why.to_string() == "No model faces" {
                println!("Transient moving piston has no static model");
            } else {
                failures.push(format!("{id} {:?}: {why:#}", sample.properties));
            }
        }
        let mut models = BTreeSet::new();
        collect(&definition, &mut models);
        let mut tinted = false;
        for model in models {
            let (elements, _) = match game.model(model) {
                Ok(found) => found,
                Err(why) => {
                    failures.push(format!("{id} / {model}: {why:#}"));
                    continue;
                }
            };
            tinted |= elements
                .iter()
                .flat_map(|el| el.faces.values())
                .any(|face| face.tintindex.is_some_and(|n| n >= 0));
            // a valid texture path alone misses bad face directions on alternate models
            if model_ids.insert(model.to_string()) && !elements.is_empty() {
                let part = crate::assets::Part {
                    model: model.to_string(),
                    x: 0,
                    y: 0,
                    z: 0,
                    uvlock: false,
                    elements,
                };
                if let Err(why) = baker.parts(&sample, &mut Shape::default(), vec![part]) {
                    failures.push(format!("{id} / {model}: {why:#}"));
                }
            }
        }
        if tinted {
            tint_ids.push(id);
            if tint_rule(&state(id)).is_none() {
                failures.push(format!("No explicit tint decision for {id}"));
            }
        }
    }
    println!(
        "{} block IDs, {} with tint indices {tint_ids:?}",
        count,
        tint_ids.len()
    );
    failures.sort();
    failures.dedup();
    println!(
        "Java {} ({}), {count} definitions, {} referenced models, {} failures",
        game.version(),
        game.version().data(),
        model_ids.len(),
        failures.len()
    );
    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    if game.version() == blueprint::JavaVersion::V1_21 {
        assert_eq!((count, tint_ids.len()), (1062, 29));
    }
    assert_eq!(boxes.len(), 17);
    let icons = game.inventory(&boxes)?;
    for (id, s) in boxes.iter().zip(&icons.states) {
        let faces = &icons.faces[s.start as usize..s.end as usize];
        assert!(!s.missing, "{id}");
        assert_eq!(faces.len(), 12);
        // side height and vertical texture span must cover the overlapping skirt
        assert!(
            faces[0][2][1] > 0.49 && faces[0][4][1].abs() == 8.,
            "short base in {id}"
        );
        assert!(
            faces[6][0][1] < 0.26 && faces[6][2][1] > 0.74,
            "incorrect lid in {id}"
        );
    }
    println!("All 17 shulker box pictures have upright overlapping bases and lids");
    for id in ["clock", "compass", "recovery_compass"] {
        framed_picture(&game, id)?;
    }
    println!("Framed clocks and both compass pictures resolved");
    Ok(())
}

fn framed_picture(game: &GameData, id: &str) -> Result<()> {
    let frame = blueprint::Decoration {
        id: "frame".into(),
        kind: "minecraft:item_frame".into(),
        position: [0.5, 0.5, 0.03125],
        anchor: [0; 3],
        rotation: [0.; 2],
        details: [(
            "Item".into(),
            serde_json::json!({"id":format!("minecraft:{id}")}).to_string(),
        )]
        .into(),
    };
    let scene = Volume {
        bounds: blueprint::Bounds::from_corners([0, 0], [0, 0], 0, 0),
        palette: vec![state("air")],
        decorations: vec![frame],
        sections: vec![vec![0]],
    };
    let baked = game.bake(&scene, || Ok(()))?;
    assert_eq!(baked.extras.len(), 1);
    let picture = &baked.extras[0].shape;
    assert!(!picture.missing, "missing framed {id}");
    // five frame cuboids plus a two-sided picture
    assert_eq!(picture.end - picture.start, 32, "{id}");
    Ok(())
}

#[test]
fn rotations_apply_in_xyz_order_and_preserve_legacy_precedence() -> Result<()> {
    for (fields, before, expected) in [
        (serde_json::json!({"x":90,"y":90,"z":90}), Vec3::Y, Vec3::Y),
        (serde_json::json!({"x":90,"z":90}), Vec3::Y, Vec3::Z),
        (
            serde_json::json!({"axis":"z","angle":90,"y":90}),
            Vec3::X,
            Vec3::Y,
        ),
        (
            serde_json::json!({"axis":"x","angle":45,"rescale":true}),
            Vec3::Y,
            Vec3::Y + Vec3::Z,
        ),
    ] {
        let mut fields = fields;
        fields["origin"] = serde_json::json!([8, 8, 8]);
        let rotation: Rotation = serde_json::from_value(fields)?;
        assert!((element_axes(&rotation)? * before - expected).length() < 0.00001);
    }
    Ok(())
}

fn render_fixture(release: &str, textures: &[&str]) -> Result<GameData> {
    let mut image = Vec::new();
    let mut png = png::Encoder::new(&mut image, 64, 64);
    png.set_color(png::ColorType::Rgba);
    png.write_header()?.write_image_data(&[240; 64 * 64 * 4])?;
    Ok(GameData {
        version: blueprint::JavaVersion::from_id(release).unwrap(),
        files: textures
            .iter()
            .map(|name| {
                (
                    format!("assets/minecraft/textures/{name}.png"),
                    image.clone(),
                )
            })
            .collect(),
        language: Default::default(),
    })
}

#[test]
fn copper_chests_and_poses_follow_the_release_and_oxidation_stage() -> Result<()> {
    for (release, texture) in [
        ("1.21.9", "entity/copper_golem/exposed_copper_golem"),
        ("26.4.1", "entity/copper_golem/copper_golem_exposed"),
    ] {
        let game = render_fixture(
            release,
            &[
                texture,
                "entity/chest/copper_weathered_left",
                "entity/chest/copper_oxidized_right",
            ],
        )?;
        let mut bake = Baker {
            atlas: Atlas::new(&game),
            faces: vec![],
            groups: Default::default(),
        };
        let mut poses = BTreeSet::new();
        let mut statue = state("waxed_exposed_copper_golem_statue");
        for pose in ["standing", "sitting", "running", "star"] {
            statue
                .properties
                .insert("copper_golem_pose".into(), pose.into());
            let shape = bake.block(&statue)?;
            let faces = &bake.faces[shape.start as usize..shape.end as usize];
            assert_eq!(faces.len(), 54);
            assert!(
                poses.insert(
                    faces
                        .iter()
                        .flat_map(|face| face[0][..3].iter().map(|n| n.to_bits()))
                        .collect::<Vec<_>>()
                )
            );
        }
        for (block, side) in [
            ("waxed_weathered_copper_chest", "left"),
            ("oxidized_copper_chest", "right"),
        ] {
            let mut chest = state(block);
            chest.properties.insert("type".into(), side.into());
            let model = bake.block(&chest)?;
            assert_eq!(model.end - model.start, 18);
        }
    }
    Ok(())
}

#[test]
fn turtle_shells_use_the_armor_texture_for_the_release() -> Result<()> {
    for (release, texture) in [
        ("1.21.1", "models/armor/turtle_layer_1"),
        ("1.21.2", "entity/equipment/humanoid/turtle_scute"),
    ] {
        let game = render_fixture(release, &[texture])?;
        let mut baker = Baker {
            atlas: Atlas::new(&game),
            faces: vec![],
            groups: Default::default(),
        };
        assert!(
            baker
                .armor(&serde_json::json!({"id":"minecraft:turtle_helmet"}), 1)
                .is_some()
        );
    }
    Ok(())
}

#[test]
fn framed_clock_uses_the_idle_item_model() -> Result<()> {
    let mut game = render_fixture(
        "1.21.4",
        &["block/item_frame", "block/birch_planks", "item/dial"],
    )?;
    game.files.insert(
        "assets/minecraft/items/clock.json".into(),
        br#"{"model":{"type":"minecraft:range_dispatch","entries":[{"threshold":0,"model":{"type":"minecraft:model","model":"minecraft:item/clock_00"}}]}}"#.to_vec(),
    );
    game.files.insert(
        "assets/minecraft/models/item/clock_00.json".into(),
        br#"{"textures":{"layer0":"minecraft:item/dial"}}"#.to_vec(),
    );
    framed_picture(&game, "clock")
}

#[test]
fn bottom_culls_the_underside_of_scaffolding_rails() -> Result<()> {
    let mut game = render_fixture("1.21", &["block/rail"])?;
    game.files.insert(
        "assets/minecraft/blockstates/scaffolding.json".into(),
        br#"{"variants":{"bottom=true":{"model":"block/rail"}}}"#.to_vec(),
    );
    game.files.insert(
        "assets/minecraft/models/block/rail.json".into(),
        br#"{"elements":[{"from":[0,0,0],"to":[16,2,2],"faces":{"down":{"texture":"block/rail","cullface":"bottom"}}}]}"#.to_vec(),
    );
    let mut baker = Baker {
        atlas: Atlas::new(&game),
        faces: vec![],
        groups: Default::default(),
    };
    let mut rail = state("scaffolding");
    rail.properties.insert("bottom".into(), "true".into());
    let shape = baker.block(&rail)?;
    assert_eq!(shape.end - shape.start, 1);
    assert_eq!(shape.opaque, 0);
    assert_eq!(baker.faces[0][5][3] as u8 & 7, 3);
    Ok(())
}

#[test]
fn modern_beds_and_signs_use_block_models_without_old_entity_skins() -> Result<()> {
    let mut game = render_fixture("26.2", &["block/oak_planks"])?;
    let names = ["red_bed", "oak_sign", "oak_hanging_sign"];
    for name in names {
        game.files.insert(
            format!("assets/minecraft/blockstates/{name}.json"),
            br#"{"variants":{"":{"model":"block/board"}}}"#.to_vec(),
        );
    }
    game.files.insert("assets/minecraft/models/block/board.json".into(),
        br##"{"textures":{"a":{"sprite":"block/oak_planks"}},"elements":[{"from":[0,0,0],"to":[16,8,16],"faces":{"south":{"texture":"#a"}}}]}"##.to_vec());
    game.files.insert(
        "assets/minecraft/items/oak_planks.json".into(),
        br#"{"model":{"type":"minecraft:model","model":"minecraft:block/board"}}"#.to_vec(),
    );
    let icons = game.inventory(&[
        "red_bed".into(),
        "oak_sign".into(),
        "oak_hanging_sign".into(),
        "oak_planks".into(),
    ])?;
    assert_eq!(
        icons
            .states
            .iter()
            .map(|model| model.end - model.start)
            .collect::<Vec<_>>(),
        [2, 1, 1, 1]
    );
    assert!(icons.states.iter().all(|model| !model.missing));
    Ok(())
}
