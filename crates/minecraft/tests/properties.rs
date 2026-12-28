use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{Cursor, Write},
    path::Path,
};

use anyhow::Result;
use blueprint::{Bounds, State, Volume};
use fastanvil::{CompressionScheme, Region};
use fastnbt::{LongArray, Value, nbt};
use flate2::{Compression, write::GzEncoder};
use minecraft::Source;
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x3f2a_81c4_6d09_be75)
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

fn write_level(root: &Path) -> Result<()> {
    fs::create_dir_all(root.join("region"))?;
    let data =
        nbt!({"Data":{"DataVersion":3953,"SpawnX":0,"SpawnY":0,"SpawnZ":0,"LevelName":"Prop"}});
    let mut gz = GzEncoder::new(vec![], Compression::fast());
    gz.write_all(&fastnbt::to_bytes(&data)?)?;
    fs::write(root.join("level.dat"), gz.finish()?)?;
    Ok(())
}

// independent 1.16+ non-spanning palette bit-packer
fn pack_indices(indices: &[u16; 4096], palette_len: usize) -> LongArray {
    let bits = (usize::BITS - (palette_len - 1).leading_zeros()).max(4) as usize;
    let per_word = 64 / bits;
    let word_count = 4096usize.div_ceil(per_word);
    let mut words = vec![0i64; word_count];
    for (i, &val) in indices.iter().enumerate() {
        let word = i / per_word;
        let shift = (i % per_word) * bits;
        words[word] |= (val as i64) << shift;
    }
    LongArray::new(words)
}

fn valid_chunk_nbt(x: i32, z: i32) -> Result<Vec<u8>> {
    let raw = nbt!({
        "DataVersion": 3953,
        "xPos": x,
        "zPos": z,
        "Status": "minecraft:full",
        "sections": [
            {"Y": 0i8, "block_states": {"palette": [{"Name": "minecraft:stone"}]}}
        ]
    });
    Ok(fastnbt::to_bytes(&raw)?)
}

fn single_chunk_region(cx: i32, cz: i32, payload: &[u8]) -> Result<Vec<u8>> {
    let mut region = Region::create(Cursor::new(vec![]))?;
    region.write_chunk(
        cx.rem_euclid(32) as usize,
        cz.rem_euclid(32) as usize,
        payload,
    )?;
    Ok(region.into_inner()?.into_inner())
}

#[test]
fn invalid_compression_schemes_and_malformed_nbt_chunks_fail_cleanly() -> Result<()> {
    let tmp = tempdir()?;
    write_level(tmp.path())?;
    let region_path = tmp.path().join("region/r.0.0.mca");
    let good_nbt = valid_chunk_nbt(0, 0)?;
    let good_region = single_chunk_region(0, 0, &good_nbt)?;

    for scheme in [0u8, 5, 17, 127, 133, 255] {
        let mut bytes = good_region.clone();
        bytes[8196] = scheme;
        fs::write(&region_path, &bytes)?;
        let source = Source::open(tmp.path(), |_| Ok(()))?;
        assert!(
            source.chunk(0, 0, 0, true).is_err(),
            "scheme={scheme} accepted"
        );
    }

    let mut bad_indices = [0u16; 4096];
    bad_indices[1337] = 2;
    let invalid_chunks: Vec<(&str, Vec<u8>)> = vec![
        (
            "misplaced coordinates",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 1, "zPos": 0, "Status": "minecraft:full",
                "sections": [{"Y": 0i8, "block_states": {"palette": [{"Name": "minecraft:stone"}]}}]
            }))?,
        ),
        (
            "duplicate section Y",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": [
                    {"Y": 0i8, "block_states": {"palette": [{"Name": "minecraft:stone"}]}},
                    {"Y": 0i8, "block_states": {"palette": [{"Name": "minecraft:dirt"}]}}
                ]
            }))?,
        ),
        (
            "empty palette",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": [{"Y": 0i8, "block_states": {"palette": []}}]
            }))?,
        ),
        (
            "missing data for multi-entry palette",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": [{"Y": 0i8, "block_states": {"palette": [
                    {"Name": "minecraft:air"}, {"Name": "minecraft:stone"}
                ]}}]
            }))?,
        ),
        (
            "wrong packed LongArray length",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": [{"Y": 0i8, "block_states": {
                    "palette": [{"Name": "minecraft:air"}, {"Name": "minecraft:stone"}],
                    "data": LongArray::new(vec![0i64; 10])
                }}]
            }))?,
        ),
        (
            "out-of-range palette index",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": [{"Y": 0i8, "block_states": {
                    "palette": [{"Name": "minecraft:air"}, {"Name": "minecraft:stone"}],
                    "data": pack_indices(&bad_indices, 2)
                }}]
            }))?,
        ),
        (
            "missing terrain sections",
            fastnbt::to_bytes(&nbt!({
                "DataVersion": 3953, "xPos": 0, "zPos": 0, "Status": "minecraft:full",
                "sections": []
            }))?,
        ),
        ("deeply nested NBT", [10u8, 0, 0].repeat(80)),
        (
            "truncated NBT compound",
            good_nbt[..good_nbt.len() / 2].to_vec(),
        ),
        ("non-compound root", vec![8, 0, 0, 0, 1, b'a']),
    ];

    for (label, payload) in invalid_chunks {
        let mut reg = Region::create(Cursor::new(vec![]))?;
        reg.write_compressed_chunk(0, 0, CompressionScheme::Uncompressed, &payload)?;
        fs::write(&region_path, reg.into_inner()?.into_inner())?;
        let source = Source::open(tmp.path(), |_| Ok(()))?;
        assert!(
            source.chunk(0, 0, 0, true).is_err(),
            "invalid chunk accepted: {label}"
        );
    }
    Ok(())
}

#[derive(Clone, Debug)]
enum RegionDamage {
    Truncate(usize),
    FlipBits(Vec<(usize, u8)>),
    Arbitrary(Vec<u8>),
}

fn region_damage() -> impl Strategy<Value = RegionDamage> {
    prop_oneof![
        (1usize..12_288).prop_map(RegionDamage::Truncate),
        prop::collection::vec((0usize..12_288, 0u8..8), 1..=6).prop_map(RegionDamage::FlipBits),
        prop::collection::vec(any::<u8>(), 1..=2048).prop_map(RegionDamage::Arbitrary),
    ]
}

proptest! {
    #![proptest_config(prop_config(128, 40))]

    #[test]
    fn damaged_region_and_chunk_bytes_fail_cleanly_without_panicking(damage in region_damage()) {
        let tmp = tempdir().unwrap();
        write_level(tmp.path()).unwrap();
        let region_path = tmp.path().join("region/r.0.0.mca");
        let good_nbt = valid_chunk_nbt(0, 0).unwrap();
        let good_region = single_chunk_region(0, 0, &good_nbt).unwrap();

        match damage {
            RegionDamage::Truncate(raw) => {
                let len = (raw % good_region.len().saturating_sub(1)).max(1);
                fs::write(&region_path, &good_region[..len]).unwrap();
                let source = Source::open(tmp.path(), |_| Ok(())).unwrap();
                let res = source.chunk(0, 0, 0, true);
                let _ = source.tile(0, 0, 0, || Ok(()));
                if len < 8192 {
                    prop_assert!(res.is_err(), "truncated header len={} accepted", len);
                }
            }
            RegionDamage::FlipBits(flips) => {
                let mut bytes = good_region;
                for (pos, bit) in flips {
                    let at = pos % bytes.len();
                    bytes[at] ^= 1u8 << bit;
                }
                fs::write(&region_path, &bytes).unwrap();
                if let Ok(source) = Source::open(tmp.path(), |_| Ok(())) {
                    let _ = source.chunk(0, 0, 0, true);
                    let _ = source.tile(0, 0, 0, || Ok(()));
                }
            }
            RegionDamage::Arbitrary(bytes) => {
                fs::write(&region_path, &bytes).unwrap();
                if let Ok(source) = Source::open(tmp.path(), |_| Ok(())) {
                    let _ = source.chunk(0, 0, 0, true);
                    let _ = source.tile(0, 0, 0, || Ok(()));
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(prop_config(21, 41))]

    #[test]
    fn packed_palettes_and_signed_seam_crops_match_across_folder_and_zip(
        palette_len in prop::sample::select(vec![1usize, 2, 16, 17, 32, 33, 65]),
        slot_pattern in prop::collection::vec(0u16..128, 32..=128),
        crops in prop::collection::vec(
            (-16i32..=-1, 0i32..=15, -16i32..=-1, 0i32..=15, -16i32..=-1, 0i32..=15),
            1..=4,
        ),
    ) {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("world");
        write_level(&dir).unwrap();
        let zip_path = tmp.path().join("world.zip");

        let states: Vec<State> = (0..palette_len)
            .map(|i| {
                if i == 0 {
                    State {
                        name: "minecraft:air".into(),
                        properties: BTreeMap::new(),
                    }
                } else {
                    State {
                        name: format!("minecraft:block_{}", i % 11),
                        properties: BTreeMap::from([("variant".into(), i.to_string())]),
                    }
                }
            })
            .collect();

        let mut truth: BTreeMap<[i32; 3], State> = BTreeMap::new();
        let mut region_files: BTreeMap<[i32; 2], Vec<u8>> = BTreeMap::new();
        let mut cursor = 0usize;

        for cx in [-1i32, 0] {
            for cz in [-1i32, 0] {
                let mut sections_nbt = Vec::new();
                for sy in [-1i8, 0] {
                    let mut indices = [0u16; 4096];
                    if palette_len == 1 {
                        for ly in 0..16 {
                            for lz in 0..16 {
                                for lx in 0..16 {
                                    truth.insert(
                                        [cx * 16 + lx, i32::from(sy) * 16 + ly, cz * 16 + lz],
                                        states[0].clone(),
                                    );
                                }
                            }
                        }
                    } else {
                        for ly in 0..16 {
                            for lz in 0..16 {
                                for lx in 0..16 {
                                    let idx = (ly * 256 + lz * 16 + lx) as usize;
                                    let slot = slot_pattern[cursor % slot_pattern.len()] % palette_len as u16;
                                    cursor += 1;
                                    indices[idx] = slot;
                                    truth.insert(
                                        [cx * 16 + lx, i32::from(sy) * 16 + ly, cz * 16 + lz],
                                        states[slot as usize].clone(),
                                    );
                                }
                            }
                        }
                    }
                    let pal_nbt: Vec<Value> = states
                        .iter()
                        .map(|s| {
                            if s.properties.is_empty() {
                                nbt!({"Name": s.name.as_str()})
                            } else {
                                let props: HashMap<String, Value> = s
                                    .properties
                                    .iter()
                                    .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                                    .collect();
                                nbt!({"Name": s.name.as_str(), "Properties": Value::Compound(props)})
                            }
                        })
                        .collect();
                    let block_states = if palette_len == 1 {
                        nbt!({"palette": Value::List(pal_nbt)})
                    } else {
                        nbt!({
                            "palette": Value::List(pal_nbt),
                            "data": pack_indices(&indices, palette_len)
                        })
                    };
                    sections_nbt.push(nbt!({"Y": sy, "block_states": block_states}));
                }
                let chunk_nbt = nbt!({
                    "DataVersion": 3953,
                    "xPos": cx,
                    "zPos": cz,
                    "Status": "minecraft:full",
                    "sections": Value::List(sections_nbt)
                });
                let bytes = single_chunk_region(cx, cz, &fastnbt::to_bytes(&chunk_nbt).unwrap()).unwrap();
                let rkey = [cx.div_euclid(32), cz.div_euclid(32)];
                region_files.insert(rkey, bytes);
            }
        }

        let mut zip = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let level_bytes = fs::read(dir.join("level.dat")).unwrap();
        zip.start_file("wrap/level.dat", SimpleFileOptions::default()).unwrap();
        zip.write_all(&level_bytes).unwrap();
        for ([rx, rz], bytes) in &region_files {
            let rel = format!("region/r.{rx}.{rz}.mca");
            fs::write(dir.join(&rel), bytes).unwrap();
            zip.start_file(format!("wrap/{rel}"), SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();

        let zip_before = fs::read(&zip_path).unwrap();
        let from_dir = Source::open(&dir, |_| Ok(())).unwrap();
        let from_zip = Source::open(&zip_path, |_| Ok(())).unwrap();

        for (x0, x1, y0, y1, z0, z1) in crops {
            let bounds = Bounds::from_corners([x0, z0], [x1, z1], y0, y1);
            let va = from_dir.crop(0, bounds, |_| Ok(())).unwrap();
            let vb = from_zip.crop(0, bounds, |_| Ok(())).unwrap();
            prop_assert_eq!(&va, &vb);
            prop_assert_eq!(&Volume::decode(&va.encode().unwrap()).unwrap(), &va);
            for k in 0..bounds.volume() {
                let p = bounds.point(k);
                let got = va.at(p).expect("point inside crop");
                prop_assert_eq!(got, &truth[&p], "p={:?}", p);
            }
        }
        prop_assert_eq!(fs::read(&zip_path).unwrap(), zip_before);
    }
}
