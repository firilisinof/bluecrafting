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

// use the real local archive to follow even the weighted and multipart alternatives
#[test]
#[ignore = "uses the user-selected Java 1.21 archive"]
fn audit_client_models() -> Result<()> {
    let path = env::var_os("BLUECRAFTING_JAR").context("Set BLUECRAFTING_JAR")?;
    let game = GameData::load(Path::new(&path), |_| Ok(()))?;
    let mut tint_ids = Vec::new();
    let mut count = 0;
    let mut boxes = Vec::new();
    for (name, bytes) in game.files() {
        let Some(id) = name
            .strip_prefix("assets/minecraft/blockstates/")
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        count += 1;
        if id.ends_with("shulker_box") {
            boxes.push(id.to_owned());
        }
        let definition: Value = serde_json::from_slice(bytes)?;
        let mut models = BTreeSet::new();
        collect(&definition, &mut models);
        let mut tinted = false;
        for model in models {
            let (elements, _) = game.model(model)?;
            tinted |= elements
                .iter()
                .flat_map(|el| el.faces.values())
                .any(|face| face.tintindex.is_some_and(|n| n >= 0));
        }
        if tinted {
            tint_ids.push(id);
            ensure!(
                tint_rule(&state(id)).is_some(),
                "No explicit tint decision for {id}"
            );
        }
    }
    println!(
        "{} block IDs, {} with tint indices {tint_ids:?}",
        count,
        tint_ids.len()
    );
    assert_eq!((count, tint_ids.len(), boxes.len()), (1062, 29, 17));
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
    Ok(())
}
