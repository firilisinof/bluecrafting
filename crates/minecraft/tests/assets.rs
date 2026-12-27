use std::{fs::File, io::Write, path::Path};

use anyhow::Result;
use blueprint::State;
use minecraft::assets::GameData;
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn fixture(file: &Path, extra: &str) -> Result<()> {
    let mut zip = ZipWriter::new(File::create(file)?);
    for (name, data) in [
        ("version.json", r#"{"id":"1.21","world_version":3953}"#),
        (
            "assets/minecraft/blockstates/panel.json",
            r#"{"multipart":[
            {"apply":{"model":"block/side"}},
            {"when":{"AND":[{"OR":[{"facing":"west|east"},{"up":"true"}]},{"powered":"!false"}]},
                "apply":[{"model":"minecraft:block/side","y":90,"uvlock":true},{"model":"block/alternate"}]}
        ]}"#,
        ),
        (
            "assets/minecraft/blockstates/steps.json",
            r#"{"variants":{"facing=north,half=top":{"model":"block/side","x":180},"facing=west":{"model":"block/side","y":270}}}"#,
        ),
        (
            "assets/minecraft/models/block/side.json",
            r##"{"parent":"block/base","textures":{"wall":"#color","color":"minecraft:block/red"}} "##,
        ),
        (
            "assets/minecraft/models/block/base.json",
            r##"{"textures":{"wall":"block/blue"},"elements":[{"from":[0,0,0],"to":[16,8,16],"faces":{"south":{"texture":"#wall","cullface":"south"}}}]} "##,
        ),
        (
            "assets/minecraft/blockstates/cycle.json",
            r#"{"variants":{"":{"model":"block/cycle"}}}"#,
        ),
        (
            "assets/minecraft/models/block/cycle.json",
            r#"{"parent":"minecraft:block/cycle"}"#,
        ),
        ("assets/minecraft/textures/block/red.png", "test"),
        ("data/minecraft/recipe/test.json", "{}"),
        ("example/ignored.class", "never load"),
        (extra, "never load"),
    ] {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(data.as_bytes())?;
    }
    zip.finish()?;
    Ok(())
}

#[test]
fn variant_multipart_inheritance_and_cache_round_trip() -> Result<()> {
    let temp = tempdir()?;
    let file = temp.path().join("input.jar");
    fixture(&file, "ignored.txt")?;
    let data = GameData::load(&file, |_| Ok(()))?;
    assert_eq!(data.files().count(), 9);
    assert!(!data.files().any(|(name, _)| name.contains("ignored")));
    let cache = temp.path().join("cache.pack");
    data.write_cache(File::create(&cache)?, |_| Ok(()))?;
    std::fs::remove_file(file)?;
    let data = GameData::load(&cache, |_| Ok(()))?;
    let mut state = State {
        name: "minecraft:panel".into(),
        properties: Default::default(),
    };
    assert_eq!(data.resolve(&state)?.len(), 1);
    state.properties.insert("facing".into(), "west".into());
    state.properties.insert("powered".into(), "true".into());
    let models = data.resolve(&state)?;
    assert_eq!(models.len(), 2);
    assert!(models[1].uvlock);
    assert_eq!(models[1].y, 90);
    assert_eq!(models[0].elements[0].faces["south"].texture, "block/red");
    state.name = "minecraft:steps".into();
    assert_eq!(data.resolve(&state)?[0].y, 270);
    state.properties.insert("facing".into(), "north".into());
    assert!(data.resolve(&state).is_err());
    state.properties.insert("half".into(), "top".into());
    assert_eq!(data.resolve(&state)?[0].x, 180);
    state.name = "minecraft:cycle".into();
    assert!(
        data.resolve(&state)
            .unwrap_err()
            .to_string()
            .contains("Circular")
    );
    state.name = "custom:panel".into();
    assert!(data.resolve(&state).is_err());
    Ok(())
}

#[test]
fn unsafe_entries_and_cancelled_loads_do_not_produce_game_data() -> Result<()> {
    let temp = tempdir()?;
    let file = temp.path().join("input.jar");
    fixture(&file, "../x")?;
    assert!(
        GameData::load(&file, |_| Ok(()))
            .err()
            .unwrap()
            .to_string()
            .contains("Unsafe")
    );
    fixture(&file, "x")?;
    assert!(
        GameData::load(&file, |n| {
            anyhow::ensure!(n < 20, "cancel");
            Ok(())
        })
        .is_err()
    );
    Ok(())
}
