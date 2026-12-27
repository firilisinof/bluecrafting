use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const WORLD_LIMIT: i32 = 29_999_984;
pub const TILE: i32 = 64;
pub const VERSION: i32 = 3953;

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
    pub version: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Opening {
    Picking,
    Indexing(u8),
    Worlds(Vec<WorldInfo>, Vec<String>),
    Failed(String),
    Cancelled,
}
