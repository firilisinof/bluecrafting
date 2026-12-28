mod java;
pub use java::JavaVersion;
mod materials;
pub use materials::*;
mod models;
pub use models::*;
mod bounds;
mod selection;
mod volume;
pub use bounds::*;
pub use selection::*;
pub use volume::*;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const WORLD_LIMIT: i32 = 29_999_984;
pub const TILE: i32 = 64;
pub const VERSION: i32 = JavaVersion::V1_21.data();

// adapted from Misode's Deepslate BlockState and chunk addressing, see crates/minecraft/DEEPSLATE-LICENSE
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct State {
    pub name: String,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

impl State {
    pub fn id(&self) -> &str {
        self.name.strip_prefix("minecraft:").unwrap_or(&self.name)
    }

    pub fn property(&self, key: &str) -> &str {
        self.properties.get(key).map_or("", String::as_str)
    }

    pub fn air(&self) -> bool {
        matches!(self.id(), "air" | "cave_air" | "void_air")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldInfo {
    pub root: String,
    pub name: String,
    pub spawn: [i32; 3],
    pub spawn_dimension: String,
    pub version: JavaVersion,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Opening {
    Picking,
    Indexing(u8),
    Worlds(Vec<WorldInfo>, Vec<String>),
    Failed(String),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decoration {
    pub id: String,
    pub kind: String,
    pub position: [f64; 3],
    pub anchor: [i32; 3],
    pub rotation: [f32; 2],
    // visual properties only, encoded as inert JSON
    pub details: BTreeMap<String, String>,
}

impl Decoration {
    pub fn attached(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "minecraft:sign"
                | "minecraft:hanging_sign"
                | "minecraft:banner"
                | "minecraft:decorated_pot"
        )
    }
}

pub const UNGENERATED: i16 = i16::MIN;
pub const EMPTY: i16 = i16::MIN + 1;
pub const UNREADABLE: i16 = i16::MIN + 2;
pub const TILE_AREA: usize = (TILE * TILE) as usize;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameStatus {
    Missing,
    Choosing,
    Reading(u8),
    Ready,
    Failed(String),
}

// tiles without failures have no trailer, preserving the original two planes
#[derive(Serialize, Deserialize)]
pub struct ChunkIssue {
    pub chunk: [i32; 2],
    pub reason: String,
}

impl ChunkIssue {
    pub fn from_tile(bytes: &[u8]) -> Result<Vec<Self>, String> {
        let trailer = bytes
            .get(TILE_AREA * 6..)
            .ok_or("The map tile was incomplete. Reopen this world.")?;
        if trailer.is_empty() {
            return Ok(vec![]);
        }
        serde_json::from_slice(trailer)
            .map_err(|_| "Could not read the chunk warnings. Reopen this world.".into())
    }
}
