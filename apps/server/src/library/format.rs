use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, ensure};
use blueprint::{JavaVersion, Saved, Selection, Volume};
use flate2::{Compression, bufread::ZlibDecoder, write::ZlibEncoder};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use super::Draft;

const MAGIC: &[u8; 4] = b"MCBP";
const FORMAT: u32 = 1;
const PREFIX: usize = 16;
pub(super) const LIMIT: usize = 220 << 20;
pub(super) const UNSUPPORTED: &str =
    "This build uses a different blueprint version. Open it in a compatible version of the app.";

#[derive(Serialize, Deserialize)]
struct Header {
    id: String,
    name: String,
    source: String,
    game_version: i32,
    volume_bytes: usize,
}

pub(super) fn path(dir: &Path, revision: &str) -> Result<PathBuf> {
    ensure!(
        revision.len() == 32 && revision.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid build reference"
    );
    ensure!(dir.symlink_metadata()?.is_dir(), "Invalid library folder");
    Ok(dir.join(format!("{revision}.mcbp")))
}

fn encode(draft: &Draft, saved: &Saved) -> Result<Vec<u8>> {
    let volume = draft.volume.encode().map_err(anyhow::Error::msg)?;
    let header = serde_json::to_vec(&Header {
        id: saved.id.clone(),
        name: saved.name.clone(),
        source: draft.source.clone(),
        game_version: draft.version.data(),
        volume_bytes: volume.len(),
    })?;
    ensure!(header.len() <= 4096, "Invalid source information");
    let selection = draft.selection.bytes();
    let len = 4 + header.len() + volume.len() + selection.len();
    ensure!(len <= LIMIT, "Build exceeds file limit");
    let mut buffer = vec![0u8; PREFIX];
    buffer[..4].copy_from_slice(MAGIC);
    buffer[4..8].copy_from_slice(&FORMAT.to_le_bytes());
    buffer[8..12].copy_from_slice(&(len as u32).to_le_bytes());
    let mut stream = ZlibEncoder::new(buffer, Compression::fast());
    stream.write_all(&(header.len() as u32).to_le_bytes())?;
    stream.write_all(&header)?;
    stream.write_all(&volume)?;
    stream.write_all(selection)?;
    let mut bytes = stream.finish()?;
    let crc = crc32fast::hash(&bytes[PREFIX..]);
    bytes[12..16].copy_from_slice(&crc.to_le_bytes());
    Ok(bytes)
}

pub(super) fn read(path: &Path, checksum: u32) -> Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= LIMIT as u64,
        "Invalid blueprint file"
    );
    let mut bytes = Vec::with_capacity(meta.len() as usize + 1);
    File::open(path)?
        .take(meta.len() + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() >= PREFIX && bytes.len() == meta.len() as usize && &bytes[..4] == MAGIC,
        "Invalid blueprint header"
    );
    ensure!(bytes[4..8] == FORMAT.to_le_bytes(), UNSUPPORTED);
    ensure!(
        crc32fast::hash(&bytes) == checksum
            && bytes[12..16] == crc32fast::hash(&bytes[PREFIX..]).to_le_bytes(),
        "Blueprint checksum failed"
    );
    Ok(bytes)
}

pub(super) fn load(path: &Path, checksum: u32, saved: &Saved) -> Result<Draft> {
    let bytes = read(path, checksum)?;
    let len = u32::from_le_bytes(bytes[8..12].try_into()?) as usize;
    ensure!((4..=LIMIT).contains(&len), "Invalid blueprint size");
    let mut decoder = ZlibDecoder::new(&bytes[PREFIX..]);
    // allow one overflow byte without repeatedly doubling the decompression buffer
    let mut raw = Vec::with_capacity(len + 1);
    (&mut decoder).take(len as u64 + 1).read_to_end(&mut raw)?;
    ensure!(
        raw.len() == len && decoder.total_in() as usize == bytes.len() - PREFIX,
        "Incomplete blueprint"
    );
    let hlen = u32::from_le_bytes(raw[..4].try_into()?) as usize;
    ensure!(
        hlen <= 4096 && hlen + 4 <= len,
        "Invalid blueprint metadata"
    );
    let header: Header = serde_json::from_slice(&raw[4..4 + hlen])?;
    let version =
        JavaVersion::try_from(header.game_version).map_err(|_| anyhow::anyhow!(UNSUPPORTED))?;
    ensure!(
        header.id == saved.id && !header.name.is_empty() && header.volume_bytes <= len - 4 - hlen,
        "Invalid build identity or size"
    );
    let end = 4 + hlen + header.volume_bytes;
    let volume = Volume::decode(&raw[4 + hlen..end]).map_err(anyhow::Error::msg)?;
    let selection = Selection::decode(raw[end..].to_vec(), &volume).map_err(anyhow::Error::msg)?;
    let occupied = selection.occupied(&volume).context("Empty build")?;
    ensure!(
        occupied.bounds.size() == saved.size,
        "Occupied size mismatch"
    );
    Ok(Draft {
        version,
        source: header.source,
        volume: Arc::new(volume),
        selection: Arc::new(selection),
    })
}

pub(super) fn write(dir: &Path, draft: &Draft, saved: &Saved) -> Result<u32> {
    fs::create_dir_all(dir)?;
    let target = path(dir, &saved.token)?;
    let bytes = encode(draft, saved)?;
    let checksum = crc32fast::hash(&bytes);
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    drop(bytes);
    // read back the bytes from disk before publishing a new, immutable file
    let restored = load(file.path(), checksum, saved)?;
    ensure!(restored == *draft, "Could not verify the saved build");
    file.persist_noclobber(&target)?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(checksum)
}
