use std::{
    collections::VecDeque,
    io::Cursor,
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result, bail, ensure};
use fastanvil::Region;
use flate2::read::{GzDecoder, ZlibDecoder};

use crate::{RegionKind, Source, nbt::limited};

const MAX_CHUNK: u64 = 16 << 20;
const CACHE_BYTES: usize = 96 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    world: usize,
    kind: RegionKind,
    x: i32,
    z: i32,
}

#[derive(Clone)]
struct RegionBytes(Arc<Vec<u8>>);

impl AsRef<[u8]> for RegionBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

struct Indexed {
    key: Key,
    raw: Arc<Vec<u8>>,
    reader: Region<Cursor<RegionBytes>>,
}

#[derive(Default)]
pub(crate) struct Cache(Mutex<VecDeque<Arc<Indexed>>>);

impl Source {
    pub fn invalidate_regions(&self, world: usize) -> Result<()> {
        self.cache
            .0
            .lock()
            .map_err(|_| anyhow::anyhow!("Region cache unavailable"))?
            .retain(|region| region.key.world != world);
        Ok(())
    }

    fn region(&self, key: Key) -> Result<Option<Arc<Indexed>>> {
        let mut cache = self
            .cache
            .0
            .lock()
            .map_err(|_| anyhow::anyhow!("Region cache unavailable"))?;
        if let Some(i) = cache.iter().position(|r| r.key == key) {
            let item = cache.remove(i).unwrap();
            cache.push_back(item.clone());
            return Ok(Some(item));
        }
        let Some(bytes) = self.region_bytes(key.world, key.kind, key.x, key.z, false)? else {
            return Ok(None);
        };
        // empty region placeholders have no entries, a partial header is corrupt
        if bytes.is_empty() {
            return Ok(None);
        }
        ensure!(
            bytes.len() >= 8192,
            "truncated region header ({} bytes, expected at least 8192)",
            bytes.len()
        );
        let raw = Arc::new(bytes);
        let reader = Region::from_stream(Cursor::new(RegionBytes(raw.clone())))?;
        let item = Arc::new(Indexed { key, raw, reader });
        let mut size = cache.iter().map(|r| r.raw.len()).sum::<usize>() + item.raw.len();
        while size > CACHE_BYTES || cache.len() >= 24 {
            size -= cache.pop_front().unwrap().raw.len();
        }
        cache.push_back(item.clone());
        Ok(Some(item))
    }

    pub(crate) fn read_raw(
        &self,
        world: usize,
        kind: RegionKind,
        x: i32,
        z: i32,
    ) -> Result<Option<Vec<u8>>> {
        let key = Key {
            world,
            kind,
            x: x.div_euclid(32),
            z: z.div_euclid(32),
        };
        let Some(region) = self.region(key)? else {
            return Ok(None);
        };
        let (lx, lz) = (x.rem_euclid(32) as usize, z.rem_euclid(32) as usize);
        let i = 4 * (lx + 32 * lz);
        let raw = &region.raw;
        let location = u32::from_be_bytes(raw[i..i + 4].try_into()?);
        if location == 0 {
            return Ok(None);
        }
        let start = (location >> 8) as usize * 4096;
        let sectors = (location & 255) as usize;
        ensure!(
            start >= 8192 && sectors > 0 && start + sectors * 4096 <= raw.len(),
            "invalid sector range at byte {start} (sector count {sectors})"
        );
        let len = u32::from_be_bytes(raw[start..start + 4].try_into()?) as usize;
        ensure!(
            len > 0 && len + 4 <= sectors * 4096,
            "invalid chunk length {len} (expected 1 to {} bytes)",
            sectors * 4096 - 4
        );
        let codec = raw[start + 4];
        let external;
        let body = if codec & 128 != 0 {
            ensure!(len == 1, "unexpected external chunk length {len}");
            external = self
                .region_bytes(world, kind, x, z, true)?
                .with_context(|| format!("missing external chunk c.{x}.{z}.mcc"))?;
            &external[..]
        } else {
            &raw[start + 5..start + 4 + len]
        };
        let scheme = codec & 127;
        if scheme == 4 {
            check_lz4(body)?;
        }
        // fastanvil expands into a Vec. use a capped stream for large deflate inputs and .mcc
        let bytes = if codec < 128 && (body.len() <= 8192 || matches!(scheme, 3 | 4)) {
            region
                .reader
                .clone()
                .read_chunk(lx, lz)?
                .context("missing indexed chunk")?
        } else {
            match scheme {
                1 => limited(GzDecoder::new(body), MAX_CHUNK)?,
                2 => limited(ZlibDecoder::new(body), MAX_CHUNK)?,
                3 => limited(body, MAX_CHUNK)?,
                4 => limited(lz4_java_wrc::Lz4BlockInput::new(body), MAX_CHUNK)?,
                _ => bail!("unsupported chunk compression {scheme}"),
            }
        };
        ensure!(bytes.len() as u64 <= MAX_CHUNK, "chunk exceeds 16 MiB");
        if scheme == 2 {
            ensure!(
                body.ends_with(&adler2::adler32_slice(&bytes).to_be_bytes()),
                "truncated or corrupt zlib stream"
            );
        }
        Ok(Some(bytes))
    }
}

fn check_lz4(mut bytes: &[u8]) -> Result<()> {
    let mut total = 0u64;
    while !bytes.is_empty() {
        let header = bytes.split_off(..21).context("truncated LZ4 header")?;
        ensure!(header.starts_with(b"LZ4Block"), "invalid LZ4 header");
        let packed = u32::from_le_bytes(header[9..13].try_into()?) as usize;
        let expanded = u32::from_le_bytes(header[13..17].try_into()?);
        total += u64::from(expanded);
        ensure!(total <= MAX_CHUNK, "LZ4 chunk exceeds 16 MiB");
        bytes = bytes.get(packed..).context("truncated LZ4 data")?;
        ensure!(
            expanded != 0 || bytes.is_empty(),
            "LZ4 data after end marker"
        );
    }
    Ok(())
}
