use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result, bail, ensure};
use blueprint::{VERSION, WORLD_LIMIT, WorldInfo};
use cap_std::fs::Dir;
use flate2::read::GzDecoder;
use serde::Deserialize;
use zip::ZipArchive;

use crate::nbt::{decode, limited};

const MAX_FILES: usize = 100_000;
const LEVEL_LIMIT: u64 = 16 << 20;

// stop oversized central directories before the ZIP parser builds an unbounded index
pub(crate) struct Budget {
    file: BufReader<File>,
    left: u64,
    indexed: Arc<AtomicBool>,
}

impl Read for Budget {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.indexed.load(Ordering::Relaxed) {
            return self.file.read(buf);
        }
        if self.left == 0 {
            return Err(io::Error::other(
                "ZIP directory exceeds the 32 MiB read limit",
            ));
        }
        let count = self.file.by_ref().take(self.left).read(buf)?;
        self.left -= count as u64;
        Ok(count)
    }
}

impl Seek for Budget {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.file.seek(position)
    }
}

pub(crate) fn archive(path: &Path) -> Result<(ZipArchive<Budget>, Arc<AtomicBool>)> {
    let indexed = Arc::new(AtomicBool::new(false));
    let reader = Budget {
        file: BufReader::new(File::open(path)?),
        left: 32 << 20,
        indexed: indexed.clone(),
    };
    Ok((ZipArchive::new(reader)?, indexed))
}

enum Input {
    Folder(Dir),
    Zip(Mutex<ZipArchive<Budget>>),
}

pub(crate) fn read_sized(mut input: impl Read, size: u64, max: u64) -> Result<Vec<u8>> {
    ensure!(size <= max, "input exceeds {max} bytes");
    let mut buffer = vec![0; size as usize];
    input.read_exact(&mut buffer)?;
    ensure!(
        input.read(&mut [0])? == 0,
        "input changed size while reading"
    );
    Ok(buffer)
}

impl Input {
    fn read(&self, path: &Path, max: u64) -> Result<Vec<u8>> {
        match self {
            Self::Folder(dir) => {
                let file = dir.open(path)?;
                let metadata = file.metadata()?;
                ensure!(metadata.is_file(), "not a regular file");
                read_sized(file, metadata.len(), max)
            }
            Self::Zip(archive) => {
                let mut zip = archive
                    .lock()
                    .map_err(|_| anyhow::anyhow!("could not read ZIP"))?;
                let member = zip.by_name(path.to_str().context("invalid filename")?)?;
                let size = member.size();
                read_sized(member, size, max)
            }
        }
    }
}

#[derive(Default)]
struct Index {
    files: BTreeSet<PathBuf>,
    levels: BTreeSet<PathBuf>,
    regions: BTreeSet<PathBuf>,
    count: usize,
}

impl Index {
    fn add(&mut self, path: &Path, dir: bool) -> Result<()> {
        self.count += 1;
        ensure!(
            self.count <= MAX_FILES,
            "too many entries, choose a smaller folder or ZIP"
        );
        ensure!(
            path.as_os_str().len() <= 2048,
            "world path longer than 2048 bytes"
        );
        if dir {
            if path.ends_with("region") {
                self.regions
                    .insert(path.parent().unwrap_or(Path::new("")).to_owned());
            }
        } else if path.ends_with("level.dat") {
            self.levels
                .insert(path.parent().unwrap_or(Path::new("")).to_owned());
        } else if let Some(parent) = path.parent()
            && (parent.ends_with("region") || parent.ends_with("entities"))
            && matches!(
                path.extension().and_then(|v| v.to_str()),
                Some("mca" | "mcc")
            )
        {
            if parent.ends_with("region") {
                self.regions
                    .insert(parent.parent().unwrap_or(Path::new("")).to_owned());
            }
            self.files.insert(path.to_owned());
        }
        Ok(())
    }

    fn walk(
        &mut self,
        root: &Dir,
        here: &Path,
        progress: &impl Fn(u8) -> Result<()>,
    ) -> Result<()> {
        ensure!(
            here.components().count() < 40,
            "too many enclosing directories, choose a save folder"
        );
        let entries = if here.as_os_str().is_empty() {
            root.entries()?
        } else {
            root.read_dir(here)?
        };
        for entry in entries {
            let entry = entry?;
            let ty = entry.file_type()?;
            let path = here.join(entry.file_name());
            ensure!(
                ty.is_dir() || ty.is_file(),
                "unsupported link or special file {}",
                path.display()
            );
            self.add(&path, ty.is_dir())?;
            if self.count.is_multiple_of(32) {
                progress(10 + (self.count / 32).min(55) as u8)?;
            }
            if ty.is_dir() {
                self.walk(root, &path, progress)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegionKind {
    Terrain,
    Entities,
}

pub struct Source {
    pub(crate) cache: crate::region::Cache,
    input: Input,
    files: BTreeSet<PathBuf>,
    worlds: Vec<WorldInfo>,
    pub warnings: Vec<String>,
}

#[derive(Deserialize)]
struct Level {
    #[serde(rename = "Data")]
    data: LevelData,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct LevelData {
    level_name: String,
    spawn_x: i32,
    spawn_y: i32,
    spawn_z: i32,
    data_version: i32,
}

impl Source {
    pub fn open(path: &Path, progress: impl Fn(u8) -> Result<()>) -> Result<Self> {
        progress(1)?;
        let ty = fs::symlink_metadata(path)?.file_type();
        let mut index = Index::default();
        let input = if ty.is_dir() {
            let root = Dir::open_ambient_dir(path, cap_std::ambient_authority())?;
            index.walk(&root, Path::new(""), &progress)?;
            Input::Folder(root)
        } else if ty.is_file() {
            let (zip, indexed) =
                archive(path).context("Cannot open ZIP. Choose a complete world archive")?;
            ensure!(
                zip.len() <= MAX_FILES,
                "ZIP has more than {MAX_FILES} entries"
            );
            for i in 0..zip.len() {
                if i.is_multiple_of(32) {
                    progress(10 + (55 * i / zip.len()) as u8)?;
                }
                let entry = zip.by_index_data(i)?;
                let name = entry.name()?;
                ensure!(
                    entry.enclosed_name().is_some()
                        && !entry.is_symlink()
                        && !name.contains(['\\', ':', '\0'])
                        && !name.split('/').any(|s| s == ".."),
                    "Unsafe ZIP path {name:?}. Choose a ZIP without links or parent paths"
                );
                index.add(Path::new(&*name), entry.is_dir())?;
            }
            indexed.store(true, Ordering::Relaxed);
            Input::Zip(Mutex::new(zip))
        } else {
            bail!("Choose a world folder or ZIP, without symbolic links");
        };
        let roots: Vec<_> = index.levels.intersection(&index.regions).collect();
        ensure!(
            !roots.is_empty(),
            "No Java save found. Choose a folder or ZIP containing level.dat beside region/"
        );
        ensure!(
            roots.len() <= 128,
            "more than 128 worlds, choose a smaller folder"
        );
        let mut worlds = vec![];
        let mut failures = vec![];
        for (i, root) in roots.iter().enumerate() {
            progress(70 + (28 * i / roots.len()) as u8)?;
            match Self::level(&input, root) {
                Ok(world) => worlds.push(world),
                Err(e) => failures.push(format!(
                    "{}level.dat: {e:#}",
                    if root.as_os_str().is_empty() {
                        String::new()
                    } else {
                        format!("{}/", root.display())
                    }
                )),
            }
        }
        ensure!(!worlds.is_empty(), "{}", failures.join(" · "));
        progress(100)?;
        Ok(Self {
            cache: Default::default(),
            input,
            files: index.files,
            worlds,
            warnings: failures,
        })
    }

    fn level(input: &Input, root: &Path) -> Result<WorldInfo> {
        let bytes = input.read(&root.join("level.dat"), LEVEL_LIMIT)?;
        let level: Level = decode(&limited(GzDecoder::new(bytes.as_slice()), LEVEL_LIMIT)?)?;
        let data = level.data;
        if data.data_version == 3955 {
            bail!("Java 1.21.1 (3955) is unsupported. Choose a Java 1.21 world ({VERSION})");
        }
        ensure!(
            data.data_version == VERSION,
            "Unsupported data version {}. Choose a Java 1.21 world ({VERSION})",
            data.data_version
        );
        ensure!(
            data.spawn_x.unsigned_abs() <= WORLD_LIMIT as u32
                && data.spawn_z.unsigned_abs() <= WORLD_LIMIT as u32,
            "invalid spawn X or Z outside world bounds"
        );
        Ok(WorldInfo {
            root: root.to_str().context("invalid save name")?.to_owned(),
            name: data.level_name,
            spawn: [data.spawn_x, data.spawn_y, data.spawn_z],
            version: data.data_version,
        })
    }

    pub fn worlds(&self) -> &[WorldInfo] {
        &self.worlds
    }

    pub fn region_bytes(
        &self,
        world: usize,
        kind: RegionKind,
        x: i32,
        z: i32,
        external: bool,
    ) -> Result<Option<Vec<u8>>> {
        let dir = match kind {
            RegionKind::Terrain => "region",
            RegionKind::Entities => "entities",
        };
        let (relative, max) = if external {
            (format!("{dir}/c.{x}.{z}.mcc"), 16 << 20)
        } else {
            (format!("{dir}/r.{x}.{z}.mca"), 64 << 20)
        };
        let path =
            Path::new(&self.worlds.get(world).context("unknown world")?.root).join(&relative);
        if !self.files.contains(&path) {
            return Ok(None);
        }
        self.input
            .read(&path, max)
            .with_context(|| format!("Cannot read {relative}"))
            .map(Some)
    }
}

impl Source {
    pub fn terrain_regions(&self, world: usize) -> Result<Vec<[i32; 2]>> {
        let dir = Path::new(&self.worlds.get(world).context("unknown world")?.root).join("region");
        let mut regions = vec![];
        for path in self
            .files
            .iter()
            .filter(|p| p.parent() == Some(dir.as_path()))
        {
            let Some(name) = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|s| s.strip_prefix("r."))
                .and_then(|s| s.strip_suffix(".mca"))
            else {
                continue;
            };
            let (x, z) = name.split_once('.').context("invalid region coordinates")?;
            let [x, z] = [x.parse::<i32>()?, z.parse::<i32>()?];
            ensure!(
                x.unsigned_abs() <= 60000 && z.unsigned_abs() <= 60000,
                "region outside world bounds"
            );
            regions.push([x, z]);
        }
        Ok(regions)
    }
}
