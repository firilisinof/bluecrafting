use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
};

use anyhow::Result;
use fastnbt::nbt;
use flate2::{Compression, write::GzEncoder};
use minecraft::{RegionKind, Source};
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn level(version: i32) -> Vec<u8> {
    let nbt = nbt!({"Data":{"LevelName":"Harbor World","SpawnX":-1,"SpawnY":-5,"SpawnZ":20,"DataVersion":version}});
    let mut gzip = GzEncoder::new(vec![], Compression::fast());
    gzip.write_all(&fastnbt::to_bytes(&nbt).unwrap()).unwrap();
    gzip.finish().unwrap()
}

fn zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name, data) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    fs::write(path, zip.finish().unwrap().into_inner()).unwrap();
}

fn open(path: &Path) -> Result<Source> {
    Source::open(path, |_| Ok(()))
}

#[test]
fn nested_world_is_read_only_in_both_containers() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path().join("folder");
    let archive = tmp.path().join("download.zip");
    let level = level(3953);
    let entries = [
        ("wrapper/save/level.dat", level.as_slice()),
        ("wrapper/save/region/r.-1.0.mca", &b"test"[..]),
    ];
    for (path, bytes) in entries {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    zip(&archive, &entries);
    let before = fs::read(&archive)?;
    let folder = open(&dir)?;
    let compressed = open(&archive)?;
    assert_eq!(folder.worlds(), compressed.worlds());
    let info = &folder.worlds()[0];
    assert_eq!(
        (&*info.name, info.spawn, info.version.data()),
        ("Harbor World", [-1, -5, 20], 3953)
    );
    for source in [folder, compressed] {
        assert_eq!(
            source
                .region_bytes(0, RegionKind::Terrain, -1, 0, false)?
                .unwrap(),
            b"test"
        );
        assert!(
            source
                .region_bytes(0, RegionKind::Entities, -1, 0, false)?
                .is_none()
        );
    }
    for (path, bytes) in entries {
        assert_eq!(fs::read(dir.join(path))?, bytes);
    }
    assert_eq!(before, fs::read(archive)?);
    Ok(())
}

#[test]
fn choices_include_only_saves_with_metadata_and_overworld_regions() -> Result<()> {
    let tmp = tempdir()?;
    for (name, version) in [("A", 3953), ("B", 3953), ("Next", 5000)] {
        let path = tmp.path().join(name);
        fs::create_dir_all(path.join("region"))?;
        fs::write(path.join("level.dat"), level(version))?;
    }
    let source = open(tmp.path())?;
    assert_eq!(
        source
            .worlds()
            .iter()
            .map(|w| w.root.as_str())
            .collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert!(source.warnings[0].contains("5000"));
    assert!(
        Source::open(tmp.path(), |n| {
            anyhow::ensure!(n < 70, "cancel");
            Ok(())
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn rejects_broken_archives_links_and_invalid_versions() -> Result<()> {
    let tmp = tempdir()?;
    assert!(
        open(tmp.path())
            .err()
            .unwrap()
            .to_string()
            .contains("level.dat")
    );
    let file = tmp.path().join("world.zip");
    zip(
        &file,
        &[("level.dat", &level(3839)), ("region/r.0.0.mca", b"")],
    );
    assert!(
        open(&file)
            .err()
            .unwrap()
            .to_string()
            .contains("1.20.6 (3839)")
    );
    zip(
        &file,
        &[
            ("../outside", b"bad"),
            ("level.dat", &level(3953)),
            ("region/r.0.0.mca", b""),
        ],
    );
    assert!(
        open(&file)
            .err()
            .unwrap()
            .to_string()
            .contains("Unsafe ZIP")
    );
    fs::OpenOptions::new()
        .write(true)
        .open(&file)?
        .set_len(64)?;
    assert!(open(&file).err().unwrap().to_string().contains("ZIP"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&file, tmp.path().join("alias"))?;
        assert!(open(tmp.path()).err().unwrap().to_string().contains("link"));
    }
    Ok(())
}
