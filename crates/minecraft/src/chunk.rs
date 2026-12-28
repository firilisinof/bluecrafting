mod defaults;

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result, ensure};
use blueprint::{Decoration, JavaVersion, State};
use fastanvil::{bits_per_block, expand_generic_1_16};
use fastnbt::{IntArray, LongArray, Value};
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, MapAccess, Visitor, value::MapAccessDeserializer},
};

use crate::{RegionKind, Source, nbt::decode, visual};

#[derive(Deserialize)]
struct StoredChunk {
    #[serde(rename = "DataVersion")]
    version: i32,
    #[serde(rename = "xPos")]
    x: i32,
    #[serde(rename = "zPos")]
    z: i32,
    #[serde(rename = "Status", alias = "status")]
    status: String,
    #[serde(default)]
    sections: Vec<StoredSection>,
    #[serde(default)]
    block_entities: Vec<HashMap<String, Value>>,
}

#[derive(Deserialize)]
struct StoredSection {
    #[serde(rename = "Y")]
    y: i8,
    block_states: Option<Blocks>,
}

#[derive(Deserialize)]
struct Blocks {
    palette: Vec<PaletteEntry>,
    data: Option<LongArray>,
}

// since 26.3 a default state is a string, wrapped under "" in a mixed nbt list
struct PaletteEntry(State);

impl<'de> Deserialize<'de> for PaletteEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entry;
        impl<'de> Visitor<'de> for Entry {
            type Value = PaletteEntry;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a block ID or a palette compound")
            }

            fn visit_str<E>(self, name: &str) -> Result<Self::Value, E> {
                Ok(PaletteEntry(State {
                    name: name.into(),
                    properties: BTreeMap::new(),
                }))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                #[derive(Deserialize)]
                struct Compound {
                    #[serde(rename = "Name", alias = "id", alias = "")]
                    name: String,
                    #[serde(default, rename = "Properties", alias = "properties")]
                    properties: BTreeMap<String, String>,
                }
                let Compound { name, properties } =
                    Compound::deserialize(MapAccessDeserializer::new(map))?;
                Ok(PaletteEntry(State { name, properties }))
            }
        }
        deserializer.deserialize_any(Entry)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Entities {
    data_version: i32,
    position: IntArray,
    entities: Vec<HashMap<String, Value>>,
}

#[derive(Debug, PartialEq)]
pub struct Section {
    pub palette: Vec<State>,
    pub indices: Vec<u16>,
}

impl Section {
    pub fn palette_index(&self, index: usize) -> usize {
        if self.indices.is_empty() {
            0
        } else {
            self.indices[index] as usize
        }
    }

    fn from_blocks(blocks: Blocks) -> Result<Self> {
        let n = blocks.palette.len();
        ensure!(
            (1..=4096).contains(&n),
            "expected 1 to 4096 states, got {n}"
        );
        let mut indices = vec![];
        if let Some(data) = blocks.data {
            let bits = bits_per_block(n);
            let expected = 4096usize.div_ceil(64 / bits);
            ensure!(
                data.len() == expected,
                "invalid packed palette length {}, expected {expected}",
                data.len()
            );
            indices = expand_generic_1_16(&data, bits);
            indices.truncate(4096);
            ensure!(
                indices.iter().all(|i| (*i as usize) < n),
                "invalid block index outside palette of {n}"
            );
        } else {
            ensure!(n == 1, "missing packed data for {n} states");
        }
        Ok(Self {
            palette: blocks.palette.into_iter().map(|p| p.0).collect(),
            indices,
        })
    }
}

#[derive(Debug, PartialEq)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    pub sections: BTreeMap<i32, Section>,
    pub decorations: Vec<Decoration>,
}

impl Chunk {
    pub fn at(&self, [x, y, z]: [i32; 3]) -> Option<&State> {
        if x.div_euclid(16) != self.x || z.div_euclid(16) != self.z {
            return None;
        }
        let section = self.sections.get(&y.div_euclid(16))?;
        let i = ((y & 15) * 256 + (z & 15) * 16 + (x & 15)) as usize;
        Some(&section.palette[section.palette_index(i)])
    }
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "DataVersion")]
    version: i32,
}

impl Source {
    fn check_version(&self, world: usize, version: i32) -> Result<JavaVersion> {
        let target = self.worlds().get(world).context("unknown world")?.version;
        let found = JavaVersion::try_from(version).map_err(|_| {
            let remedy = if version < JavaVersion::V1_21.data() {
                "In Minecraft, optimize a copy of the world in a supported release, then open the copy."
            } else {
                "Choose a world saved in a supported release."
            };
            anyhow::anyhow!("Unsupported chunk from {}. {remedy}", crate::source::unsupported(version))
        })?;
        ensure!(
            version <= target.data(),
            "Chunk from Java {found} ({version}) is newer than this Java {target} world. Choose a matching save."
        );
        Ok(found)
    }

    fn decode_record<T: DeserializeOwned>(&self, world: usize, bytes: &[u8]) -> Result<T> {
        // old chunks may lack fields required by the modern format
        decode(bytes).or_else(|error| {
            if let Ok(header) = decode::<Header>(bytes) {
                self.check_version(world, header.version)?;
            }
            Err(error)
        })
    }

    pub fn chunk(
        &self,
        world: usize,
        x: i32,
        z: i32,
        with_decorations: bool,
    ) -> Result<Option<Chunk>> {
        self.decode_chunk(world, x, z, with_decorations)
            .with_context(|| {
                format!(
                    "Cannot read chunk {x}, {z} in r.{}.{}.mca",
                    x.div_euclid(32),
                    z.div_euclid(32)
                )
            })
    }

    fn decode_chunk(
        &self,
        world: usize,
        x: i32,
        z: i32,
        with_decorations: bool,
    ) -> Result<Option<Chunk>> {
        let Some(bytes) = self.read_raw(world, RegionKind::Terrain, x, z)? else {
            return Ok(None);
        };
        let raw: StoredChunk = self.decode_record(world, &bytes)?;
        let version = self.check_version(world, raw.version)?;
        let target = self.worlds()[world].version;
        ensure!(
            (raw.x, raw.z) == (x, z),
            "misplaced terrain data for {}, {}",
            raw.x,
            raw.z
        );
        if !matches!(raw.status.as_str(), "minecraft:full" | "full") {
            return Ok(None);
        }
        let mut sections = BTreeMap::new();
        for entry in raw.sections {
            let y = i32::from(entry.y);
            if !(-4..=19).contains(&y) {
                continue;
            }
            let blocks = entry
                .block_states
                .with_context(|| format!("missing block states in section {y}"))?;
            let mut section =
                Section::from_blocks(blocks).with_context(|| format!("section {y}"))?;
            if version.data() >= 5023 || version != target {
                for state in &mut section.palette {
                    if version.data() >= 5023 {
                        defaults::expand(state, version);
                    }
                    if version != target {
                        upgrade(state, version, target);
                    }
                }
            }
            ensure!(
                sections.insert(y, section).is_none(),
                "duplicate section {y}"
            );
        }
        ensure!(!sections.is_empty(), "missing terrain sections");
        let mut decorations = vec![];
        if with_decorations {
            for data in raw.block_entities {
                if let Some(d) = visual::attached(&data, version)? {
                    decorations.push(d);
                }
            }
            for data in self.entity_entries(world, x, z).context("entity region")? {
                if let Some(d) = visual::entity(&data)? {
                    decorations.push(d);
                }
            }
        }
        Ok(Some(Chunk {
            x,
            z,
            sections,
            decorations,
        }))
    }

    pub(crate) fn entity_entries(
        &self,
        world: usize,
        x: i32,
        z: i32,
    ) -> Result<Vec<HashMap<String, Value>>> {
        let Some(bytes) = self.read_raw(world, RegionKind::Entities, x, z)? else {
            return Ok(vec![]);
        };
        let mut entities: Entities = self.decode_record(world, &bytes)?;
        let version = self.check_version(world, entities.data_version)?;
        if version.data() < 4554 && self.worlds()[world].version.data() >= 4554 {
            for entity in &mut entities.entities {
                visual::rename_chain(entity);
            }
        }
        ensure!(entities.position[..] == [x, z], "misplaced entity chunk");
        Ok(entities.entities)
    }
}

// align renamed vanilla states with the target world's registry in memory only
fn upgrade(state: &mut State, from: JavaVersion, to: JavaVersion) {
    if from.data() < 4554 && to.data() >= 4554 && state.name == "minecraft:chain" {
        state.name = "minecraft:iron_chain".into();
    }
    if from.data() < 5136 && to.data() >= 5136 && state.name == "minecraft:jukebox" {
        state
            .properties
            .entry("playlist_mode".into())
            .or_insert_with(|| "false".into());
    }
    if state.name == "minecraft:creaking_heart" {
        let mut dormant = false;
        if from.data() < 4189
            && to.data() >= 4189
            && let Some(value) = state.properties.remove("creaking")
        {
            dormant = value == "dormant";
            state
                .properties
                .insert("active".into(), (value != "disabled").to_string());
            state.properties.insert("natural".into(), "false".into());
        }
        if from.data() < 4325
            && to.data() >= 4325
            && let Some(active) = state.properties.remove("active")
        {
            let state_name = if dormant {
                "dormant"
            } else if active == "true" {
                "awake"
            } else {
                "uprooted"
            };
            state
                .properties
                .insert("creaking_heart_state".into(), state_name.into());
        }
    }
}
