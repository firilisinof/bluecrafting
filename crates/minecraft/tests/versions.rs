// saved by an independent writer, including a stale dimension next to the correct one
use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
};

use anyhow::Result;
use blueprint::{Bounds, ChunkIssue, JavaVersion, TILE_AREA, UNREADABLE};
use fastanvil::Region;
use fastnbt::{IntArray, Value, nbt};
use flate2::{Compression, write::GzEncoder};
use minecraft::Source;
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn level(version: i32, name: &str) -> Result<Vec<u8>> {
    let release = nbt!({"Id":version,"Name":name,"Snapshot":0i8});
    let data = if version < 4554 {
        nbt!({"Version":release,"DataVersion":version,"LevelName":"Pier","SpawnX":3,"SpawnY":-2,"SpawnZ":4})
    } else {
        nbt!({"Version":release,"DataVersion":version,"LevelName":"Pier","spawn":{"dimension":"minecraft:overworld","pos":IntArray::new(vec![3,-2,4]),"pitch":0f32,"yaw":0f32}})
    };
    let mut gzip = GzEncoder::new(vec![], Compression::fast());
    gzip.write_all(&fastnbt::to_bytes(&nbt!({"Data":data}))?)?;
    Ok(gzip.finish()?)
}

fn region(chunks: &[(usize, Value)]) -> Result<Vec<u8>> {
    let mut region = Region::create(Cursor::new(vec![]))?;
    for (x, payload) in chunks {
        region.write_chunk(*x, 0, &fastnbt::to_bytes(payload)?)?;
    }
    Ok(region.into_inner()?.into_inner())
}

fn terrain(x: i32, version: i32) -> Value {
    let name = if version < 4554 {
        "minecraft:chain"
    } else {
        "minecraft:iron_chain"
    };
    let state = if version < 5023 {
        nbt!({"Name":name,"Properties":{"axis":"z","waterlogged":"true"}})
    } else {
        nbt!({"id":name,"properties":{"axis":"z","waterlogged":"true"}})
    };
    let text = if version < 4325 {
        nbt!([r#"{"text":"Lighthouse","clickEvent":{"action":"run_command","value":"forbidden"}}"#])
    } else {
        nbt!([{"text":"Lighthouse","click_event":{"action":"run_command","command":"forbidden"}},{"":"123"}])
    };
    let sherds = if version < 5023 {
        nbt!([
            "minecraft:brick",
            "minecraft:archer_pottery_sherd",
            "minecraft:brick",
            "minecraft:heart_pottery_sherd"
        ])
    } else {
        nbt!({"front":{"id":"minecraft:heart_pottery_sherd","count":1},"left":{"id":"minecraft:archer_pottery_sherd","count":1}})
    };
    let status = if version >= 5136 { "status" } else { "Status" };
    nbt!({"DataVersion":version,"xPos":x,"zPos":0,(status):"minecraft:full",
        "sections":[{"Y":-1i8,"block_states":{"palette":[state]}}],
        "block_entities":[
            {"id":"minecraft:sign","x":1,"y":0,"z":1,"front_text":{"messages":text}},
            {"id":"minecraft:decorated_pot","x":1,"y":0,"z":2,"sherds":sherds,"item":{"id":"forbidden"}}
        ]
    })
}

fn entities(version: i32) -> Value {
    let gear = if version < 4325 {
        nbt!({"ArmorItems":[{},{},{},{"id":"minecraft:iron_helmet"}],"HandItems":[{"id":"minecraft:diamond"},{}]})
    } else {
        nbt!({"equipment":{"head":{"id":"minecraft:iron_helmet"},"mainhand":{"id":"minecraft:diamond","components":{"minecraft:container":[{"id":"forbidden"}]}}}})
    };
    let pos = if version < 4325 {
        nbt!({"TileX":4,"TileY":1,"TileZ":3})
    } else {
        nbt!({"block_pos":IntArray::new(vec![4,1,3])})
    };
    let Value::Compound(mut stand) = gear else {
        unreachable!()
    };
    let Value::Compound(mut painting) = pos else {
        unreachable!()
    };
    for (i, (map, id)) in [
        (&mut stand, "minecraft:armor_stand"),
        (&mut painting, "minecraft:painting"),
    ]
    .into_iter()
    .enumerate()
    {
        map.insert("id".into(), Value::String(id.into()));
        map.insert("Pos".into(), nbt!([5.0f64, 1.5, 3.125]));
        map.insert("Rotation".into(), nbt!([0f32, 0f32]));
        map.insert(
            "UUID".into(),
            Value::IntArray(IntArray::new(vec![1, 2, 3, i as i32])),
        );
    }
    nbt!({"DataVersion":version,"Position":IntArray::new(vec![0,0]),"Entities":[stand,painting]})
}

fn both(
    root: &Path,
    version: i32,
    name: &str,
    blocks: Vec<u8>,
    entities: Vec<u8>,
) -> Result<[Source; 2]> {
    let base = if version >= 4786 {
        "dimensions/minecraft/overworld/"
    } else {
        ""
    };
    let stale = if version >= 4786 {
        ""
    } else {
        "dimensions/minecraft/overworld/"
    };
    let archive = root.join("world.zip");
    let dir = root.join("folder");
    let mut zip = ZipWriter::new(fs::File::create(&archive)?);
    for (file, bytes) in [
        ("level.dat".to_owned(), level(version, name)?),
        (format!("{base}region/r.0.0.mca"), blocks),
        (format!("{base}entities/r.0.0.mca"), entities),
        (format!("{stale}region/r.0.0.mca"), vec![0; 40]),
        (
            "dimensions/minecraft/the_nether/region/r.0.0.mca".to_owned(),
            vec![0; 32],
        ),
    ] {
        let path = format!("container/harbor/{file}");
        let dest = dir.join(&path);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(dest, &bytes)?;
        zip.start_file(path, SimpleFileOptions::default())?;
        zip.write_all(&bytes)?;
    }
    zip.finish()?;
    Ok([
        Source::open(&dir, |_| Ok(()))?,
        Source::open(&archive, |_| Ok(()))?,
    ])
}

#[test]
fn every_release_has_a_map_and_an_identical_offline_crop_in_both_containers() -> Result<()> {
    let cases = [
        3953, 3955, 4080, 4082, 4189, 4325, 4435, 4438, 4440, 4554, 4556, 4671, 4786, 4788, 4790,
        4903, 5023, 5136, 5141,
    ];
    assert_eq!(cases, JavaVersion::RELEASES.map(JavaVersion::data));
    for data in cases {
        let version = JavaVersion::try_from(data).unwrap();
        assert_eq!(JavaVersion::from_id(version.id()), Some(version));
        let tmp = tempdir()?;
        let sources = both(
            tmp.path(),
            data,
            version.id(),
            region(&[(0, terrain(0, data))])?,
            region(&[(0, entities(data))])?,
        )?;
        let mut first = None;
        for src in sources {
            let info = &src.worlds()[0];
            assert_eq!(info.version, version);
            assert_eq!(info.spawn, [3, -2, 4]);
            assert_eq!(src.terrain_regions(0)?, [[0, 0]]);
            let map = src.tile(0, 0, 0, || Ok(()))?;
            assert_eq!(map.len(), 6 * TILE_AREA);
            assert_eq!(
                &map[4 * TILE_AREA..4 * TILE_AREA + 2],
                &(-1i16).to_le_bytes()
            );
            let volume = src.crop(0, Bounds::from_corners([1, 1], [6, 4], -2, 2), |_| Ok(()))?;
            let state = volume.at([2, -1, 3]).unwrap();
            assert_eq!(state.id(), if data < 4554 { "chain" } else { "iron_chain" });
            assert_eq!(state.property("axis"), "z");
            assert_eq!(volume.decorations.len(), 4);
            let d = &volume.decorations;
            let visual = serde_json::to_string(d)?;
            assert!(!visual.contains("forbidden"));
            assert!(d[0].details["front_text"].contains("Lighthouse"));
            if data >= 4325 {
                assert!(d[0].details["front_text"].contains("\"123\""));
            }
            let faces: Vec<String> = serde_json::from_str(&d[1].details["sherds"])?;
            assert_eq!(
                faces,
                [
                    "minecraft:brick",
                    "minecraft:archer_pottery_sherd",
                    "minecraft:brick",
                    "minecraft:heart_pottery_sherd"
                ]
            );
            assert!(d[2].details["ArmorItems"].contains("iron_helmet"));
            assert!(d[2].details["HandItems"].contains("diamond"));
            assert_eq!(d[3].anchor, [4, 1, 3]);
            if let Some(prior) = first {
                assert_eq!(volume, prior);
            }
            first = Some(volume);
        }
    }
    Ok(())
}

#[test]
fn incompatible_regions_do_not_erase_readable_neighbors() -> Result<()> {
    let tmp = tempdir()?;
    for src in both(
        tmp.path(),
        5141,
        "26.4.1",
        region(&[
            (0, terrain(0, 3953)),
            (1, nbt!({"DataVersion":3839})),
            (2, terrain(2, 5142)),
            (3, terrain(3, 5141)),
        ])?,
        region(&[(0, entities(3953)), (3, entities(3954))])?,
    )? {
        let tile = src.tile(0, 0, 0, || Ok(()))?;
        let errors = ChunkIssue::from_tile(&tile).unwrap();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].reason.contains("1.20.6 (3839)"));
        assert_eq!(errors[1].chunk, [2, 0]);
        assert!(errors[1].reason.contains("5142"));
        for (x, y) in [
            (0, -1),
            (15, -1),
            (16, UNREADABLE),
            (47, UNREADABLE),
            (48, -1),
        ] {
            let at = TILE_AREA * 4 + x * 2;
            assert_eq!(tile[at..at + 2], y.to_le_bytes());
        }
        let crop = |x, end| src.crop(0, Bounds::from_corners([x, 1], [end, 8], -2, 0), |_| Ok(()));
        assert_eq!(crop(1, 15)?.at([2, -1, 2]).unwrap().id(), "iron_chain");
        let reason = format!("{:#}", crop(15, 16).unwrap_err());
        assert!(reason.contains("1.20.6") && reason.contains("optimize a copy"));
        assert!(format!("{:#}", crop(49, 50).unwrap_err()).contains("3954"));
    }
    Ok(())
}

#[test]
fn unsupported_worlds_are_identified_before_parsing_their_spawn_or_regions() -> Result<()> {
    let tmp = tempdir()?;
    for (version, name) in [
        (3839, "1.20.6"),
        (3954, "1.21-preview"),
        (5142, "26.5-test"),
        (5141, "26.4.1-rc"),
    ] {
        fs::write(tmp.path().join("level.dat"), level(version, name)?)?;
        let problem = Source::open(tmp.path(), |_| Ok(()))
            .err()
            .unwrap()
            .to_string();
        assert!(
            problem.contains(&format!("{name} ({version})")),
            "{problem}"
        );
    }
    Ok(())
}

#[test]
fn default_and_explicit_states_in_a_dimension_folder() -> Result<()> {
    let tmp = tempdir()?;
    let mut words = vec![0i64; 256];
    words[0] = 0x321;
    let chunk = nbt!({"DataVersion":5023,"xPos":0,"zPos":0,"Status":"minecraft:full","sections":[
        {"Y":-1i8,"block_states":{"palette":["minecraft:stone"]}},
        {"Y":0i8,"block_states":{"palette":[
            {"":"minecraft:air"},
            {"id":"minecraft:poplar_stairs","properties":{"facing":"south","half":"bottom","shape":"straight","waterlogged":"false"}},
            {"":"minecraft:poplar_stairs"},
            {"":"minecraft:oak_log"}
        ],"data":fastnbt::LongArray::new(words)}},
        {"Y":1i8,"block_states":{"palette":["minecraft:jukebox"]}}
    ]});
    for src in both(tmp.path(), 5023, "26.3", region(&[(0, chunk)])?, vec![])? {
        let crop = src.crop(0, Bounds::from_corners([0, 0], [3, 1], -1, 16), |_| Ok(()))?;
        assert_eq!(crop.at([0, -1, 0]).unwrap().id(), "stone");
        let stair = crop.at([0, 0, 0]).unwrap();
        assert_eq!(stair.id(), "poplar_stairs");
        assert_eq!(stair.property("facing"), "south");
        let default = crop.at([1, 0, 0]).unwrap();
        assert_eq!(default.property("facing"), "north");
        assert_eq!(default.property("shape"), "straight");
        assert_eq!(default.properties.len(), 4);
        assert_eq!(crop.at([2, 0, 0]).unwrap().property("axis"), "y");
        assert!(crop.at([3, 0, 0]).unwrap().air());
        let jukebox = crop.at([0, 16, 0]).unwrap();
        assert_eq!(jukebox.property("has_record"), "false");
        assert!(!jukebox.properties.contains_key("playlist_mode"));
    }
    Ok(())
}
