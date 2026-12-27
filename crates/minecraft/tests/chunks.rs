use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
};

use anyhow::Result;
use fastanvil::{CompressionScheme, Region};
use fastnbt::{IntArray, LongArray, nbt};
use flate2::{Compression, write::GzEncoder};
use minecraft::Source;
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn level(root: &Path) -> Result<()> {
    fs::create_dir_all(root.join("region"))?;
    fs::create_dir_all(root.join("entities"))?;
    let data =
        nbt!({"Data":{"DataVersion":3953,"SpawnX":0,"SpawnY":-1,"SpawnZ":0,"LevelName":"Seam"}});
    let mut gzip = GzEncoder::new(vec![], Compression::fast());
    gzip.write_all(&fastnbt::to_bytes(&data)?)?;
    fs::write(root.join("level.dat"), gzip.finish()?)?;
    Ok(())
}

fn chunk(x: i32, version: i32, status: &str) -> Result<Vec<u8>> {
    let mut words = vec![0i64; 256];
    words[240] = 1 << if x == -1 { 60 } else { 0 };
    let raw = nbt!({
        "DataVersion":version,"xPos":x,"zPos":0,"Status":status,
        "sections":[
            {"Y":-2i8,"block_states":{"palette":[{"Name":"minecraft:stone"}]}},
            {"Y":-1i8,"block_states":{
                "palette":[{"Name":"minecraft:air"},{"Name":"minecraft:stone_brick_stairs",
                  "Properties":{"shape":"straight","half":"top","facing":if x<0 {"east"} else {"west"},"waterlogged":"true"}}],
                "data":LongArray::new(words)
            }}
        ],
        "block_entities":[
            {"id":"minecraft:sign","x":x,"y":0,"z":0,
                "front_text":{"color":"red","messages":[r#"{"text":"Harbor","clickEvent":{"action":"run_command","value":"forbidden"}}"#]}},
            {"id":"minecraft:banner","x":x,"y":1,"z":0,"patterns":[{"color":"blue","pattern":"minecraft:rhombus"}]},
            {"id":"minecraft:chest","Items":[{"id":"forbidden"}]},
            {"id":"minecraft:command_block","Command":"forbidden"}
        ]
    });
    Ok(fastnbt::to_bytes(&raw)?)
}

fn region(x: i32, payload: &[u8]) -> Result<Vec<u8>> {
    let mut region = Region::create(Cursor::new(vec![]))?;
    region.write_chunk(x.rem_euclid(32) as usize, 0, payload)?;
    Ok(region.into_inner()?.into_inner())
}

fn entities() -> Result<Vec<u8>> {
    let raw = nbt!({"DataVersion":3953,"Position":IntArray::new(vec![0,0]),"Entities":[
        {"id":"minecraft:item_frame","UUID":IntArray::new(vec![1,2,3,4]),"Pos":[0.5f64,0.5,0.125],"Rotation":[180f32,0f32],
         "TileX":0,"TileY":0,"TileZ":0,"Facing":2i8,"ItemRotation":3i8,
         "Item":{"id":"minecraft:diamond","count":1,"components":{"minecraft:container":[{"id":"forbidden"}]}}},
        {"id":"minecraft:painting","UUID":IntArray::new(vec![1,2,3,5]),"Pos":[2.0f64,2.,0.9],"Rotation":[0f32,0f32],"variant":"minecraft:kebab"},
        {"id":"minecraft:armor_stand","UUID":IntArray::new(vec![1,2,3,6]),"Pos":[3.5f64,0.,0.5],"Rotation":[90f32,0f32],
         "Pose":{"Head":[15f32,20f32,0f32]},"ArmorItems":[{"id":"minecraft:iron_boots"}]},
        {"id":"minecraft:creeper","CustomName":"forbidden"}
    ]});
    region(0, &fastnbt::to_bytes(&raw)?)
}

#[test]
fn signed_chunks_and_only_visual_details_survive_both_containers() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path().join("save");
    level(&dir)?;
    let zip_path = tmp.path().join("nested.zip");
    let mut zip = ZipWriter::new(fs::File::create(&zip_path)?);
    for (name, data) in [
        ("level.dat", fs::read(dir.join("level.dat"))?),
        (
            "region/r.-1.0.mca",
            region(-1, &chunk(-1, 3953, "minecraft:full")?)?,
        ),
        (
            "region/r.0.0.mca",
            region(0, &chunk(0, 3953, "minecraft:full")?)?,
        ),
        ("entities/r.0.0.mca", entities()?),
    ] {
        fs::write(dir.join(name), &data)?;
        zip.start_file(format!("wrapper/save/{name}"), SimpleFileOptions::default())?;
        zip.write_all(&data)?;
    }
    zip.finish()?;
    let a = Source::open(&dir, |_| Ok(()))?;
    let b = Source::open(&zip_path, |_| Ok(()))?;
    for (x, facing) in [(-1, "east"), (0, "west")] {
        let c = a.chunk(0, x, 0, true)?.unwrap();
        assert_eq!(c, b.chunk(0, x, 0, true)?.unwrap());
        assert_eq!(c.at([x, -32, 0]).unwrap().id(), "stone");
        let stair = c.at([x, -1, 0]).unwrap();
        assert_eq!(
            (
                stair.property("facing"),
                stair.property("half"),
                stair.property("waterlogged")
            ),
            (facing, "top", "true")
        );
        assert!(c.at([x, -1, 1]).unwrap().air());
        let visual = serde_json::to_string(&c.decorations)?;
        assert!(!visual.contains("forbidden"));
        assert!(visual.contains("Harbor") && visual.contains("rhombus"));
        if x == 0 {
            assert_eq!(c.decorations.len(), 5);
            assert!(
                visual.contains("diamond")
                    && visual.contains("kebab")
                    && visual.contains("iron_boots")
            );
            assert_eq!(c.decorations[2].anchor, [0, 0, 0]);
        } else {
            assert_eq!(c.decorations.len(), 2);
        }
    }
    for (tx, offset) in [(-1, 63), (0, 0)] {
        let tile = a.tile(0, tx, 0, || Ok(()))?;
        let height = |x: usize| {
            let i = blueprint::TILE_AREA * 4 + x * 2;
            i16::from_le_bytes([tile[i], tile[i + 1]])
        };
        assert_eq!(height(offset), -1);
        assert_eq!(height(offset ^ 1), -17);
        assert_eq!(height(32), blueprint::UNGENERATED);
        assert_eq!(tile[offset * 4 + 3], 255);
        assert_eq!(tile[32 * 4 + 3], 0);
    }
    assert!(a.chunk(0, 1, 0, true)?.is_none());
    Ok(())
}

#[test]
fn absent_incomplete_and_corrupt_are_distinct() -> Result<()> {
    let tmp = tempdir()?;
    level(tmp.path())?;
    let path = tmp.path().join("region/r.0.0.mca");
    let check = || Source::open(tmp.path(), |_| Ok(()))?.chunk(0, 0, 0, true);
    assert!(check()?.is_none());
    fs::write(&path, region(0, &chunk(0, 3953, "minecraft:features")?)?)?;
    assert!(check()?.is_none());
    fs::write(&path, region(0, &chunk(0, 3955, "minecraft:full")?)?)?;
    assert!(format!("{:#}", check().unwrap_err()).contains("3955"));
    let good = region(0, &chunk(0, 3953, "minecraft:full")?)?;
    for (at, bad) in [(8196, 99), (8192, 127), (0, 60)] {
        let mut bytes = good.clone();
        bytes[at] = bad;
        fs::write(&path, &bytes)?;
        let error = format!("{:#}", check().unwrap_err());
        assert!(error.contains("chunk 0, 0 in r.0.0.mca"));
    }
    fs::write(&path, &good[..8195])?;
    assert!(check().is_err());
    Ok(())
}

#[test]
fn supports_all_vanilla_compression_types_and_external_streams() -> Result<()> {
    let tmp = tempdir()?;
    level(tmp.path())?;
    let path = tmp.path().join("region/r.0.0.mca");
    let sidecar = tmp.path().join("region/c.0.0.mcc");
    let check = || Source::open(tmp.path(), |_| Ok(()))?.chunk(0, 0, 0, true);
    let data = chunk(0, 3953, "minecraft:full")?;
    let mut gz = GzEncoder::new(vec![], Compression::fast());
    gz.write_all(&data)?;
    let mut lz4 = vec![];
    lz4_java_wrc::Lz4BlockOutput::new(&mut lz4).write_all(&data)?;
    for (scheme, payload) in [
        (CompressionScheme::Gzip, gz.finish()?),
        (CompressionScheme::Lz4, lz4),
        (CompressionScheme::Uncompressed, data),
    ] {
        let mut r = Region::create(Cursor::new(vec![]))?;
        r.write_compressed_chunk(0, 0, scheme, &payload)?;
        let mut bytes = r.into_inner()?.into_inner();
        fs::write(&path, &bytes)?;
        assert!(check()?.is_some());
        bytes[8192..8196].copy_from_slice(&1u32.to_be_bytes());
        bytes[8196] |= 128;
        fs::write(&path, &bytes)?;
        assert!(format!("{:#}", check().unwrap_err()).contains("c.0.0.mcc"));
        fs::write(&sidecar, &payload)?;
        assert!(check()?.is_some());
        fs::remove_file(&sidecar)?;
    }
    Ok(())
}

#[test]
fn crop_keeps_interior_states_and_details_separate_from_edits() -> Result<()> {
    use blueprint::{Bounds, Selection, Volume};
    let temp = tempdir()?;
    let dir = temp.path();
    level(dir)?;
    for x in [-1, 0] {
        fs::write(
            dir.join(format!("region/r.{x}.0.mca")),
            region(x, &chunk(x, 3953, "full")?)?,
        )?;
    }
    fs::write(dir.join("entities/r.0.0.mca"), entities()?)?;
    let source = Source::open(dir, |_| Ok(()))?;
    let bounds = Bounds::from_corners([2, 0], [-2, 2], -32, 2);
    let mut progress = vec![];
    let volume = source.crop(0, bounds, |p| {
        progress.push(p);
        Ok(())
    })?;
    progress.dedup();
    assert_eq!(progress, vec![0, 49, 99, 100]);
    assert_eq!(volume.sections.len(), 6);
    assert_eq!(
        volume
            .sections
            .iter()
            .filter(|section| section.len() == 1)
            .count(),
        4
    );
    assert_eq!(volume.decorations.len(), 6);
    let cells = volume.expand();
    assert_eq!(cells.len(), 5 * 3 * 35);
    let mut selection = Selection::new(&volume);
    for (i, &id) in cells.iter().enumerate() {
        let key = i as u32;
        let p = bounds.point(key);
        assert_eq!(bounds.key(p), Some(key));
        let state = volume.at(p).unwrap();
        assert_eq!(&volume.palette[id as usize], state);
        assert!(selection.included(key));
        match p {
            [_, -32..=-17, _] => assert_eq!(state.id(), "stone"),
            [x @ (-1 | 0), -1, 0] => {
                selection.set_override(key, Some(false));
                assert!(!selection.included(key));
                assert_eq!(
                    volume.at(p).unwrap().property("facing"),
                    if x == -1 { "east" } else { "west" }
                );
                assert_eq!(state.property("half"), "top");
                assert_eq!(state.property("waterlogged"), "true");
            }
            _ => assert!(state.air()),
        }
    }
    assert!(volume.at([3, 0, 0]).is_none());
    assert!(volume.at([0, -33, 0]).is_none());
    let bytes = volume.encode().unwrap();
    assert_eq!(Volume::decode(&bytes).unwrap(), volume);
    for n in [0, 3, bytes.len() / 2, bytes.len() - 1] {
        assert!(Volume::decode(&bytes[..n]).is_err());
    }
    let mut bad = bytes;
    bad.reverse();
    assert!(Volume::decode(&bad).is_err());
    let gap = Bounds::from_corners([-2, 0], [16, 0], -1, -1);
    assert!(
        source
            .crop(0, gap, |_| Ok(()))
            .unwrap_err()
            .to_string()
            .contains("Chunk 1, 0")
    );
    let stopped = source
        .crop(0, bounds, |n| {
            anyhow::ensure!(n < 40, "cancel");
            Ok(())
        })
        .unwrap_err();
    assert_eq!(stopped.to_string(), "cancel");
    let one = source.crop(
        0,
        Bounds::from_corners([-1, 0], [-1, 0], -1, -1),
        |_| Ok(()),
    )?;
    assert_eq!(one.sections, vec![vec![1]]);
    assert_eq!(one.at([-1, -1, 0]).unwrap().property("facing"), "east");
    assert!(one.decorations.is_empty());
    Ok(())
}

#[test]
fn painting_keeps_its_anchor_when_the_center_crosses_a_seam() -> Result<()> {
    use blueprint::Bounds;
    let temp = tempdir()?;
    let dir = temp.path();
    level(dir)?;
    for x in [-1, 0] {
        fs::write(
            dir.join(format!("region/r.{x}.0.mca")),
            region(x, &chunk(x, 3953, "full")?)?,
        )?;
    }
    let raw = nbt!({"DataVersion":3953,"Position":IntArray::new(vec![0,0]),"Entities":[
        {"id":"minecraft:painting","UUID":IntArray::new(vec![1,2,3,7]),"Pos":[0.0f64,3.5,0.03125],"Rotation":[0f32,0f32],"TileX":-1,"TileY":3,"TileZ":0,"variant":"minecraft:pool","facing":0i8},
        {"id":"minecraft:painting","UUID":IntArray::new(vec![1,2,3,7]),"Pos":[0.0f64,5.5,0.03125],"Rotation":[0f32,0f32],"TileX":-1,"TileY":5,"TileZ":0,"variant":"minecraft:pool","facing":0i8}
    ]});
    fs::write(
        dir.join("entities/r.0.0.mca"),
        region(0, &fastnbt::to_bytes(&raw)?)?,
    )?;
    fs::write(dir.join("entities/r.-1.-1.mca"), [0; 32])?;
    let source = Source::open(dir, |_| Ok(()))?;
    let capture = |min, max| {
        source.crop(
            0,
            Bounds::from_corners([min, 0], [max, 1], 2, 5),
            |_| Ok(()),
        )
    };
    let narrow = capture(-2, -1)?;
    let wide = capture(-2, 1)?;
    assert_eq!(narrow.decorations, wide.decorations);
    assert_eq!(narrow.decorations.len(), 2);
    assert_eq!(narrow.decorations[0].anchor, [-1, 3, 0]);
    assert_ne!(narrow.decorations[0].id, narrow.decorations[1].id);
    assert!(capture(0, 1)?.decorations.is_empty());
    Ok(())
}

#[test]
fn empty_entity_regions_are_optional_but_empty_terrain_is_never_air() -> Result<()> {
    use blueprint::Bounds;
    let temp = tempdir()?;
    let dir = temp.path();
    level(dir)?;
    let terrain = dir.join("region/r.0.0.mca");
    let entities = dir.join("entities/r.0.0.mca");
    let read = || {
        Source::open(dir, |_| Ok(()))?
            .crop(0, Bounds::from_corners([0, 0], [1, 1], -1, 0), |_| Ok(()))
    };
    fs::write(&terrain, region(0, &chunk(0, 3953, "full")?)?)?;
    fs::write(&entities, [])?;
    let crop = read()?;
    assert_eq!(crop.at([0, -1, 0]).unwrap().id(), "stone_brick_stairs");
    assert_eq!(crop.decorations.len(), 1);
    assert!(crop.decorations[0].attached());
    for bytes in [1, 8191] {
        fs::write(&entities, vec![0; bytes])?;
        assert!(format!("{:#}", read().unwrap_err()).contains("truncated region header"));
    }
    fs::write(&entities, [])?;
    fs::write(&terrain, [])?;
    assert!(format!("{:#}", read().unwrap_err()).contains("ungenerated"));
    assert!(
        Source::open(dir, |_| Ok(()))?
            .chunk(0, 0, 0, false)?
            .is_none()
    );
    for bytes in [1, 8191] {
        fs::write(&terrain, vec![0; bytes])?;
        assert!(format!("{:#}", read().unwrap_err()).contains("truncated region header"));
    }
    Ok(())
}
