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
use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x3f2a_81c4_6d09_be75)
            ^ salt;
        (Self(seed), seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn usize(&mut self, upper: usize) -> usize {
        (self.next() % upper as u64) as usize
    }

    fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
        let span = lo.abs_diff(hi) as u64 + 1;
        lo.wrapping_add((self.next() % span) as i32)
    }

    fn u8(&mut self) -> u8 {
        self.next() as u8
    }

    fn bool(&mut self) -> bool {
        self.next() & 1 == 1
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
fn damaged_region_and_chunk_bytes_fail_cleanly_without_panicking() -> Result<()> {
    let (mut rng, seed) = Rng::seeded(40);
    let tmp = tempdir()?;
    write_level(tmp.path())?;
    let region_path = tmp.path().join("region/r.0.0.mca");
    let good_nbt = valid_chunk_nbt(0, 0)?;
    let good_region = single_chunk_region(0, 0, &good_nbt)?;

    // random truncations of a valid region file must fail cleanly
    for case in 0..80 {
        let len = rng.usize(good_region.len().saturating_sub(1)).max(1);
        fs::write(&region_path, &good_region[..len])?;
        let source = Source::open(tmp.path(), |_| Ok(()))?;
        let _ = source.chunk(0, 0, 0, true);
        let _ = source.tile(0, 0, 0, || Ok(()));
        // if truncated inside the header (1..8192), reading the chunk must error
        if len < 8192 {
            assert!(
                source.chunk(0, 0, 0, true).is_err(),
                "seed={seed} case={case} len={len}"
            );
        }
    }

    // random byte flips inside chunk payload or header never panic
    for _ in 0..120 {
        let mut bytes = good_region.clone();
        let flips = rng.usize(6) + 1;
        for _ in 0..flips {
            let at = rng.usize(bytes.len());
            bytes[at] ^= 1u8.wrapping_shl(rng.usize(8) as u32);
        }
        fs::write(&region_path, &bytes)?;
        if let Ok(source) = Source::open(tmp.path(), |_| Ok(())) {
            let _ = source.chunk(0, 0, 0, true);
            let _ = source.tile(0, 0, 0, || Ok(()));
        }
    }

    // completely arbitrary region buffers never panic
    for _ in 0..80 {
        let len = rng.usize(10_000) + 1;
        let bytes: Vec<u8> = (0..len).map(|_| rng.u8()).collect();
        fs::write(&region_path, &bytes)?;
        if let Ok(source) = Source::open(tmp.path(), |_| Ok(())) {
            let _ = source.chunk(0, 0, 0, true);
            let _ = source.tile(0, 0, 0, || Ok(()));
        }
    }

    // invalid compression scheme tags in a chunk header must fail
    for scheme in [0u8, 5, 17, 127, 133, 255] {
        let mut bytes = good_region.clone();
        bytes[8196] = scheme;
        fs::write(&region_path, &bytes)?;
        let source = Source::open(tmp.path(), |_| Ok(()))?;
        assert!(
            source.chunk(0, 0, 0, true).is_err(),
            "seed={seed} scheme={scheme} accepted"
        );
    }

    // structurally invalid NBT chunks must all return Err without panicking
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
            "seed={seed} invalid chunk accepted: {label}"
        );
    }
    Ok(())
}

#[test]
fn packed_palettes_and_signed_seam_crops_match_across_folder_and_zip() -> Result<()> {
    let (mut rng, seed) = Rng::seeded(41);

    // exercise 1-entry uniform, 4-bit (2..=16), 5-bit (17..=32), 6-bit (33..=64) and 7-bit (65..=128)
    for (case, &palette_len) in [1usize, 2, 16, 17, 32, 33, 65].iter().enumerate() {
        let tmp = tempdir()?;
        let dir = tmp.path().join("world");
        write_level(&dir)?;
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

        // populate 2x2 chunks across X = -1 | 0 and Z = -1 | 0, and sections Y = -1 | 0
        let mut truth: BTreeMap<[i32; 3], State> = BTreeMap::new();
        let mut region_files: BTreeMap<[i32; 2], Vec<u8>> = BTreeMap::new();

        for cx in [-1i32, 0] {
            for cz in [-1i32, 0] {
                let mut sections_nbt = Vec::new();
                for sy in [-1i8, 0] {
                    let mut indices = [0u16; 4096];
                    if palette_len == 1 {
                        // uniform section with no LongArray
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
                                    let slot = rng.usize(palette_len) as u16;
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
                let bytes = single_chunk_region(cx, cz, &fastnbt::to_bytes(&chunk_nbt)?)?;
                let rkey = [cx.div_euclid(32), cz.div_euclid(32)];
                region_files.insert(rkey, bytes);
            }
        }

        let mut zip = ZipWriter::new(fs::File::create(&zip_path)?);
        let level_bytes = fs::read(dir.join("level.dat"))?;
        zip.start_file("wrap/level.dat", SimpleFileOptions::default())?;
        zip.write_all(&level_bytes)?;
        for ([rx, rz], bytes) in &region_files {
            let rel = format!("region/r.{rx}.{rz}.mca");
            fs::write(dir.join(&rel), bytes)?;
            zip.start_file(format!("wrap/{rel}"), SimpleFileOptions::default())?;
            zip.write_all(bytes)?;
        }
        zip.finish()?;

        let zip_before = fs::read(&zip_path)?;
        let from_dir = Source::open(&dir, |_| Ok(()))?;
        let from_zip = Source::open(&zip_path, |_| Ok(()))?;

        // sample several random crops crossing X = -1|0, Y = -1|0, Z = -1|0
        for sub in 0..6 {
            let x0 = rng.range_i32(-16, -1);
            let x1 = rng.range_i32(0, 15);
            let z0 = rng.range_i32(-16, -1);
            let z1 = rng.range_i32(0, 15);
            let y0 = rng.range_i32(-16, -1);
            let y1 = rng.range_i32(0, 15);
            let bounds = Bounds::from_corners([x0, z0], [x1, z1], y0, y1);
            let va = from_dir.crop(0, bounds, |_| Ok(()))?;
            let vb = from_zip.crop(0, bounds, |_| Ok(()))?;
            assert_eq!(
                va, vb,
                "seed={seed} case={case} sub={sub} folder != zip for palette_len={palette_len}"
            );
            assert_eq!(Volume::decode(&va.encode().unwrap()).unwrap(), va);
            for k in 0..bounds.volume() {
                let p = bounds.point(k);
                let got = va.at(p).expect("point inside crop");
                let expected = &truth[&p];
                assert_eq!(
                    got, expected,
                    "seed={seed} case={case} sub={sub} palette_len={palette_len} p={p:?}"
                );
            }
        }
        // archive must remain completely untouched (read-only guarantee)
        assert_eq!(fs::read(&zip_path)?, zip_before);
        let _ = rng.bool();
    }
    Ok(())
}
