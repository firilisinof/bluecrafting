use std::{fs::File, io::Write, path::Path};

use blueprint::JavaVersion;
use minecraft::assets::{GameData, cache_file};
use serde_json::{Value, json};
use zip::{ZipWriter, write::SimpleFileOptions};

// the archive's file name is deliberately independent of the embedded identity
fn archive(path: &Path, manifest: Value) {
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    for (name, data) in [
        ("version.json", manifest),
        ("assets/minecraft/blockstates/test.json", json!({})),
        ("assets/minecraft/models/block/test.json", json!({})),
        ("assets/minecraft/items/test.json", json!({})),
        ("assets/minecraft/textures/block/test.png", json!(null)),
        ("data/minecraft/recipe/test.json", json!({})),
        (
            "data/minecraft/datapacks/winter_drop/data/minecraft/recipe/pale_oak_planks.json",
            json!({"origin":"winter"}),
        ),
        (
            "data/minecraft/datapacks/winter_drop/data/minecraft/tags/item/pale_oak_logs.json",
            json!({}),
        ),
        (
            "data/minecraft/datapacks/winter_drop/data/minecraft/recipe/test.json",
            json!({"origin":"ignore"}),
        ),
        (
            "data/minecraft/datapacks/winter_drop/data/minecraft/recipe/pale_oak_wood.json",
            json!({"origin":"ignore"}),
        ),
        (
            "data/minecraft/recipe/pale_oak_wood.json",
            json!({"origin":"base"}),
        ),
        ("extra.class", json!(null)),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        write!(zip, "{data}").unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn matching_clients_keep_separate_data_only_caches() {
    let dir = tempfile::tempdir().unwrap();
    let jar = dir.path().join("archive.jar");
    for version in JavaVersion::RELEASES {
        let path = dir.path().join(cache_file(version));
        assert!(!path.exists());
        archive(
            &jar,
            json!({"id":version.id(),"world_version":version.data(),"stable":true}),
        );
        let game = GameData::load_for(&jar, version, |_| Ok(())).unwrap();
        assert_eq!(game.version(), version);
        game.write_cache(File::create(path).unwrap(), |_| Ok(()))
            .unwrap();
    }
    for version in JavaVersion::RELEASES {
        let path = dir.path().join(cache_file(version));
        let game = GameData::load(&path, |_| Ok(())).unwrap();
        assert_eq!(game.version(), version);
        assert!(game.has_item("test"));
        let winter = matches!(version.data(), 4080 | 4082);
        for path in [
            "data/minecraft/recipe/pale_oak_planks.json",
            "data/minecraft/tags/item/pale_oak_logs.json",
        ] {
            assert_eq!(game.json::<Value>(path).is_ok(), winter);
        }
        assert_eq!(
            game.json::<Value>("data/minecraft/recipe/test.json")
                .unwrap(),
            json!({})
        );
        assert_eq!(
            game.json::<Value>("data/minecraft/recipe/pale_oak_wood.json")
                .unwrap(),
            json!({"origin":"base"})
        );
        assert!(!game.files().any(|(name, _)| name.contains("/datapacks/")));
        assert!(!game.files().any(|(name, _)| name.ends_with(".class")));
        for other in JavaVersion::RELEASES {
            if version != other {
                let err = GameData::load_for(&path, other, |_| Ok(()))
                    .err()
                    .unwrap()
                    .to_string();
                assert!(err.contains(version.id()) && err.contains(&format!("{other}.jar")));
            }
        }
    }
}

#[test]
fn a_matching_name_cannot_override_a_conflicting_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let jar = dir.path().join("1.21.jar");
    for manifest in [
        json!({"id":"1.21","world_version":3955}),
        json!({"id":"1.21","world_version":3953,"stable":false}),
        json!({"id":"1.21","world_version":3953,"stable":"yes"}),
        json!({"id":"1.21"}),
        json!({"id":"snapshot","world_version":3953}),
        json!({"id":"1.20","world_version":3463}),
    ] {
        archive(&jar, manifest);
        assert!(GameData::load_for(&jar, JavaVersion::V1_21, |_| Ok(())).is_err());
        assert!(GameData::load(&jar, |_| Ok(())).is_err());
    }
}
