use std::{collections::BTreeMap, fs::File};

use super::*;
use blueprint::{Bounds, Decoration};
use serde_json::json;

fn local_ids<'a>(game: &'a GameData, prefix: &str) -> Vec<&'a str> {
    game.files()
        .filter_map(|(name, _)| name.strip_prefix(prefix)?.strip_suffix(".json"))
        .collect()
}

fn visible_faces(game: &GameData, block: &str, kind: &str, details: Value) -> Result<u32> {
    Ok(geometry(game, block, kind, details)?.len() as u32)
}

fn geometry(game: &GameData, block: &str, kind: &str, details: Value) -> Result<Vec<Template>> {
    let d = Decoration {
        id: "test".into(),
        kind: format!("minecraft:{kind}"),
        position: [0.5; 3],
        anchor: [0; 3],
        rotation: [0.; 2],
        details: details
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.to_string()))
            .collect(),
    };
    let volume = Volume {
        bounds: Bounds::from_corners([0, 0], [0, 0], 0, 0),
        palette: vec![state(block)],
        sections: vec![vec![0]],
        decorations: vec![d],
    };
    let mut baker = Baker {
        atlas: Atlas::new(game),
        faces: vec![],
        groups: Default::default(),
    };
    let details = baker.details(&volume, || Ok(()))?;
    let shape = &details.first().context("No decoration geometry")?.shape;
    ensure!(!shape.missing, "Missing decoration picture");
    Ok(baker.faces)
}

#[test]
fn worn_skulls_and_blocks_enclose_the_stand_post() -> Result<()> {
    let mut game = render_fixture(
        "1.21",
        &[
            "entity/armorstand/wood",
            "block/oak_planks",
            "entity/skeleton/skeleton",
        ],
    )?;
    game.files.insert(
        "assets/minecraft/blockstates/oak_planks.json".into(),
        br#"{"variants":{"":{"model":"block/oak_planks"}}}"#.to_vec(),
    );
    game.files.insert(
        "assets/minecraft/models/block/oak_planks.json".into(),
        br##"{"textures":{"a":"block/oak_planks"},"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"south":{"texture":"#a"},"north":{"texture":"#a"}}}]}"##.to_vec(),
    );
    for (name, radius, bottom) in [("skeleton_skull", 4.75, 0.), ("oak_planks", 5., -1.)] {
        for small in [false, true] {
            let item = json!({"id": format!("minecraft:{name}")});
            let worn = json!({"Invisible":true,"Small":small,"ArmorItems":[{},{},{},item],
                "Pose":{"Head":[0,90,0]}});
            let faces = geometry(&game, "air", "armor_stand", worn)?;
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for face in faces {
                let [p, u, v] = [0, 1, 2].map(|i| Vec3::from_slice(&face[i]));
                for corner in [p, p + u, p + v, p + u + v] {
                    let local = (corner - 0.5) * if small { 32. } else { 16. };
                    min = min.min(local);
                    max = max.max(local);
                }
            }
            assert!(
                min.abs_diff_eq(Vec3::new(-radius, 24. + bottom, -radius), 0.001),
                "{name} {min:?}"
            );
            assert!(
                max.abs_diff_eq(Vec3::new(radius, 24. + bottom + radius * 2., radius), 0.001),
                "{name} {max:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn leather_icons_and_held_items_only_tint_the_base_layer() -> Result<()> {
    let game = render_fixture(
        "26.4.1",
        &[
            "entity/armorstand/armorstand",
            "block/oak_planks",
            "item/leather_chestplate",
            "item/leather_chestplate_overlay",
        ],
    )?;
    let icon = game.inventory(&["leather_chestplate".into()])?;
    assert!(!icon.states[0].missing);
    let tint = |face: &Template| Vec3::from_slice(&face[5]);
    assert_eq!(icon.faces.len(), 2);
    assert_eq!(tint(&icon.faces[0]), rgb(0xa06540));
    assert_eq!(tint(&icon.faces[1]), Vec3::ONE);
    for (components, expected) in [
        (json!({}), rgb(0xa06540)),
        (json!({"minecraft:dyed_color":255}), Vec3::Z),
    ] {
        let held = json!({"Invisible":true,"HandItems":[{"id":"minecraft:leather_chestplate","components":components},{}]});
        let faces = geometry(&game, "air", "armor_stand", held)?;
        assert_eq!(faces.len(), 4);
        assert!(faces[..2].iter().all(|face| tint(face) == expected));
        assert!(faces[2..].iter().all(|face| tint(face) == Vec3::ONE));
    }
    Ok(())
}

#[test]
fn shields_and_leather_overlays_have_geometry_on_both_layouts() -> Result<()> {
    for (release, shield, stand, leather, overlay) in [
        (
            "1.21",
            "entity/shield_base_nopattern",
            "entity/armorstand/wood",
            "models/armor/leather_layer_2",
            "models/armor/leather_layer_2_overlay",
        ),
        (
            "26.4.1",
            "entity/shield/shield_base_nopattern",
            "entity/armorstand/armorstand",
            "entity/equipment/humanoid_leggings/leather",
            "entity/equipment/humanoid_leggings/leather_overlay",
        ),
    ] {
        let game = render_fixture(
            release,
            &[shield, stand, "block/oak_planks", leather, overlay],
        )?;
        let icon = game.inventory(&["shield".into()])?;
        assert!(!icon.states[0].missing);
        let held = json!({"Invisible":true,"HandItems":[{"id":"minecraft:shield"},{}]});
        assert_eq!(visible_faces(&game, "air", "armor_stand", held)?, 12);
        let worn =
            json!({"Invisible":true,"ArmorItems":[{},{"id":"minecraft:leather_leggings"},{},{}]});
        assert_eq!(visible_faces(&game, "air", "armor_stand", worn)?, 24);
    }
    Ok(())
}

#[test]
#[ignore = "uses a matching local Java client archive"]
fn audit_client_pictures() -> Result<()> {
    let path = env::var_os("BLUECRAFTING_JAR").context("Set BLUECRAFTING_JAR")?;
    let game = GameData::load(Path::new(&path), |_| Ok(()))?;
    let ids: Vec<String> = if game.version().data() >= 4189 {
        local_ids(&game, "assets/minecraft/items/")
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        // the earlier folder also holds override models for clocks, trims and other items
        local_ids(&game, "assets/minecraft/models/item/")
            .into_iter()
            .filter(|id| {
                ["item", "block"].iter().any(|kind| {
                    game.language
                        .contains_key(&format!("{kind}.minecraft.{id}"))
                })
            })
            .map(str::to_owned)
            .collect()
    };
    ensure!(ids.iter().any(|id| id == "air"), "Missing item registry");
    let mut failures = BTreeMap::<&str, Vec<&str>>::new();
    let mut armor_count = 0;
    let mut sherd_count = 0;
    for group in ids.chunks(32) {
        let models = game.inventory(group)?;
        for (id, icon) in group.iter().zip(&models.states) {
            if id == "air" {
                continue;
            }
            if icon.missing || icon.start == icon.end {
                failures.entry("inventory").or_default().push(id);
            }
            // an invisible stand must still draw its carried item or worn armor
            let stack = json!({"id":format!("minecraft:{id}")});
            let held = json!({"Invisible":true,"HandItems":[stack,{}]});
            if visible_faces(&game, "air", "armor_stand", held).is_err() {
                failures.entry("held").or_default().push(id);
            }
            if id.ends_with("_pottery_sherd") {
                let sides = json!({"sherds":[format!("minecraft:{id}"),"minecraft:brick","minecraft:brick","minecraft:brick"]});
                if visible_faces(&game, "decorated_pot", "decorated_pot", sides).ok() != Some(1) {
                    failures.entry("sherd").or_default().push(id);
                }
                sherd_count += 1;
            }
            for (slot, (suffix, faces)) in [
                ("_boots", 12),
                ("_leggings", 12),
                ("_chestplate", 18),
                ("_helmet", 6),
            ]
            .into_iter()
            .enumerate()
            {
                if id.ends_with(suffix) {
                    let faces = if id.starts_with("leather_") {
                        faces * 2
                    } else {
                        faces
                    };
                    let mut worn = json!({"Invisible":true,"ArmorItems":[{},{},{},{}]});
                    worn["ArmorItems"][slot] = stack.clone();
                    if visible_faces(&game, "air", "armor_stand", worn).ok() != Some(faces) {
                        failures.entry("worn").or_default().push(id);
                    }
                    armor_count += 1;
                }
            }
        }
    }
    let paintings = local_ids(&game, "data/minecraft/painting_variant/");
    for id in &paintings {
        if visible_faces(
            &game,
            "air",
            "painting",
            json!({"variant":format!("minecraft:{id}")}),
        )
        .ok()
            != Some(7)
        {
            failures.entry("painting").or_default().push(id);
        }
    }
    // enumerate pattern definitions independently from the texture files being tested
    let mut zip = zip::ZipArchive::new(File::open(path)?)?;
    let mut patterns = Vec::new();
    for index in 0..zip.len() {
        let file = zip.by_index(index)?;
        if let Some(id) = file
            .name()?
            .strip_prefix("data/minecraft/banner_pattern/")
            .and_then(|s| s.strip_suffix(".json"))
        {
            patterns.push(id.to_string());
        }
    }
    for id in &patterns {
        let layers = json!({"patterns":[{"pattern":format!("minecraft:{id}"),"color":"blue"}]});
        if visible_faces(&game, "white_banner", "banner", layers).ok() != Some(2) {
            failures.entry("banner").or_default().push(id);
        }
    }
    ensure!(
        sherd_count >= 23 && armor_count >= 25 && paintings.len() >= 50 && patterns.len() >= 43,
        "Incomplete decoration registry"
    );
    println!(
        "Java {}. {} inventory and held pictures plus air, {armor_count} armor pieces, {sherd_count} sherds, {} paintings, {} banner patterns",
        game.version(),
        ids.len() - 1,
        paintings.len(),
        patterns.len()
    );
    ensure!(failures.is_empty(), "Missing pictures: {failures:?}");
    Ok(())
}
