mod bake;
mod model;
mod texture;
pub use model::{Element, ElementFace, Part, Rotation};

use std::{
    collections::BTreeMap,
    fs,
    io::{Seek, Write},
    path::Path,
    sync::atomic::Ordering,
};

use anyhow::{Context, Result, ensure};
use blueprint::JavaVersion;
use serde::de::DeserializeOwned;
use serde_json::Value;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::source::{archive, read_sized};

pub fn cache_file(version: JavaVersion) -> String {
    format!("java-{}-v1.pack", version.data())
}
const MAX_RESOURCE: u64 = 4 << 20;
const MAX_TOTAL: u64 = 64 << 20;

pub struct GameData {
    version: JavaVersion,
    files: BTreeMap<String, Vec<u8>>,
    language: BTreeMap<String, String>,
}

// before the pale garden release these recipes lived in the bundled experiment
fn winter_drop(name: &str) -> Option<&str> {
    let path = name.strip_prefix("data/minecraft/datapacks/winter_drop/")?;
    let id = path
        .strip_prefix("data/minecraft/recipe/")
        .or_else(|| path.strip_prefix("data/minecraft/tags/item/"))?
        .strip_suffix(".json")?;
    (id.starts_with("pale_") || id.starts_with("stripped_pale_")).then_some(path)
}

fn wanted(name: &str) -> bool {
    name == "version.json"
        || name == "assets/minecraft/lang/en_us.json"
        || name.ends_with(".json")
            && [
                "assets/minecraft/blockstates/",
                "assets/minecraft/models/",
                "assets/minecraft/items/",
                "data/minecraft/recipe/",
                "data/minecraft/tags/",
                "data/minecraft/painting_variant/",
            ]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        || name.ends_with(".png")
            && [
                "block/",
                "item/",
                "entity/",
                "painting/",
                "font/",
                "models/armor/",
            ]
            .iter()
            .any(|prefix| {
                name.strip_prefix("assets/minecraft/textures/")
                    .is_some_and(|s| s.starts_with(prefix))
            })
}

impl GameData {
    pub fn version(&self) -> JavaVersion {
        self.version
    }

    pub fn load(path: &Path, progress: impl FnMut(u8) -> Result<()>) -> Result<Self> {
        Self::read_archive(path, None, progress)
    }

    pub fn load_for(
        path: &Path,
        version: JavaVersion,
        progress: impl FnMut(u8) -> Result<()>,
    ) -> Result<Self> {
        Self::read_archive(path, Some(version), progress)
    }

    fn read_archive(
        path: &Path,
        expected: Option<JavaVersion>,
        mut progress: impl FnMut(u8) -> Result<()>,
    ) -> Result<Self> {
        progress(0)?;
        let metadata = fs::symlink_metadata(path)?;
        ensure!(
            metadata.is_file() && metadata.len() <= 128 << 20,
            "Choose a regular Minecraft Java client JAR up to 128 MiB."
        );
        let (mut zip, indexed) = archive(path)
            .context("Cannot read this archive. Choose an unmodified Minecraft Java client JAR.")?;
        let n = zip.len();
        ensure!(
            (1..=50000).contains(&n),
            "The game archive is empty or has too many entries."
        );
        let mut selected = vec![];
        for i in 0..n {
            if i % 256 == 0 {
                progress((20 * i / n) as u8)?;
            }
            let entry = zip.by_index_data(i)?;
            let name = entry.name()?;
            ensure!(
                name.len() <= 1024
                    && entry.enclosed_name().is_some()
                    && !entry.is_symlink()
                    && !name.contains(['\\', ':', '\0'])
                    && !name.split('/').any(|p| p == ".." || p == "."),
                "Unsafe path in the game archive. Choose an unmodified client JAR."
            );
            if !entry.is_dir() && (wanted(&name) || winter_drop(&name).is_some()) {
                selected.push((i, name.to_string()));
            }
        }
        indexed.store(true, Ordering::Relaxed);
        let mut files = BTreeMap::new();
        let mut winter = BTreeMap::new();
        let mut total = 0;
        let count = selected.len();
        for (j, (index, name)) in selected.into_iter().enumerate() {
            if j % 64 == 0 {
                progress(20 + (79 * j / count) as u8)?;
            }
            let member = zip.by_index(index)?;
            let size = member.size();
            ensure!(
                size <= MAX_RESOURCE && size + total <= MAX_TOTAL,
                "Game resources exceed the local size limit."
            );
            let data = read_sized(member, size, MAX_RESOURCE)?;
            total += size;
            let previous = match winter_drop(&name) {
                Some(path) => winter.insert(path.to_owned(), data),
                None => files.insert(name, data),
            };
            ensure!(previous.is_none(), "Duplicate game resource.");
        }
        let manifest: Value = serde_json::from_slice(
            files
                .get("version.json")
                .context("No version.json in this client JAR.")?,
        )
        .context("Invalid version.json in this client JAR.")?;
        let id = manifest["id"]
            .as_str()
            .filter(|id| id.len() <= 64 && !id.chars().any(char::is_control))
            .unwrap_or("unknown");
        let version = JavaVersion::from_id(id);
        if let Some(expected) = expected {
            ensure!(
                version == Some(expected),
                "This is Minecraft {id}. Choose {expected}.jar."
            );
        }
        let version = version.with_context(|| {
            format!("Minecraft {id} is unsupported. Choose a stable Java client JAR.")
        })?;
        if matches!(version.data(), 4080 | 4082) {
            for (name, data) in winter {
                files.entry(name).or_insert(data);
            }
        }
        ensure!(
            manifest["world_version"].as_i64() == Some(i64::from(version.data()))
                && manifest
                    .get("stable")
                    .is_none_or(|flag| flag.as_bool() == Some(true)),
            "This archive does not match Java {version} (data version {}). Choose the original {version}.jar.",
            version.data()
        );
        ensure!(
            [
                "assets/minecraft/blockstates/",
                "assets/minecraft/models/block/",
                "assets/minecraft/textures/block/",
                "data/minecraft/recipe/",
            ]
            .iter()
            .all(|prefix| files.keys().any(|s| s.starts_with(prefix))),
            "The archive is missing game resources. Choose the full {version}.jar client file."
        );
        let language = files
            .get("assets/minecraft/lang/en_us.json")
            .map(|bytes| serde_json::from_slice(bytes))
            .transpose()
            .context("The client has an invalid English name list.")?
            .unwrap_or_default();
        progress(100)?;
        Ok(Self {
            version,
            files,
            language,
        })
    }

    pub fn has_item(&self, id: &str) -> bool {
        // a missing inventory model need not erase a known item from the shopping list
        self.files
            .contains_key(&format!("assets/minecraft/items/{id}.json"))
            || self
                .files
                .contains_key(&format!("assets/minecraft/models/item/{id}.json"))
            || self.language.contains_key(&format!("item.minecraft.{id}"))
            || (self.language.contains_key(&format!("block.minecraft.{id}"))
                && self
                    .files
                    .contains_key(&format!("assets/minecraft/blockstates/{id}.json")))
    }

    pub fn label(&self, name: &str) -> String {
        self.translated(name, ["block", "item", "entity"])
    }

    pub fn item_label(&self, name: &str) -> String {
        self.translated(name, ["item", "block", "entity"])
    }

    fn translated(&self, name: &str, prefixes: [&str; 3]) -> String {
        let id = name.strip_prefix("minecraft:").unwrap_or(name);
        for prefix in prefixes {
            if let Some(label) = self.language.get(&format!("{prefix}.minecraft.{id}"))
                && !label.is_empty()
                && label.len() <= 160
                && !label.contains(char::is_control)
            {
                return label.clone();
            }
        }
        id.rsplit(':')
            .next()
            .unwrap_or(id)
            .split('_')
            .filter_map(|word| {
                let mut chars = word.chars();
                Some(format!(
                    "{}{}",
                    chars.next()?.to_uppercase(),
                    chars.as_str()
                ))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn write_cache(
        &self,
        dest: impl Write + Seek,
        mut report: impl FnMut(u8) -> Result<()>,
    ) -> Result<()> {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let mut zip = ZipWriter::new(dest);
        for (i, (name, data)) in self.files.iter().enumerate() {
            if i % 64 == 0 {
                report((100 * i / self.files.len()) as u8)?
            }
            zip.start_file(name, options)?;
            zip.write_all(data)?;
        }
        zip.finish()?;
        report(100)
    }

    pub fn files(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.files.iter().map(|(k, v)| (k.as_str(), v.as_slice()))
    }

    pub fn json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let bytes = self
            .files
            .get(path)
            .with_context(|| format!("Missing {path}"))?;
        serde_json::from_slice(bytes).with_context(|| format!("Invalid {path}"))
    }
}
