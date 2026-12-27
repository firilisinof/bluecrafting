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
pub const TILE_AREA: usize = (TILE * TILE) as usize;

// map colors need no client JAR
pub fn color(id: &str) -> [u8; 3] {
    let code: i32 = if id.contains("water") || id.contains("bubble_column") {
        0x427eaa
    } else if id.contains("lava") || id.contains("magma") {
        0xeb7929
    } else if id.contains("leaves") || id.contains("vine") || id.contains("azalea") {
        0x436d41
    } else if id.contains("grass") || id.contains("moss") || id.contains("fern") {
        0x84a85c
    } else if id.contains("lily_pad") || id.contains("kelp") {
        0x4c8f73
    } else if id.contains("dirt") || id.contains("mud") || id.contains("path") {
        0x927057
    } else if id.contains("sand") && !id.contains("red") {
        0xe5d399
    } else if id.contains("snow")
        || id.contains("quartz")
        || id.contains("white")
        || id.contains("calcite")
    {
        0xe6e5df
    } else if id.contains("glass") || id.contains("ice") {
        0x9dc6cb
    } else if id.contains("warped") || id.contains("prismarine") || id.contains("oxidized") {
        0x4a9283
    } else if id.contains("deepslate")
        || id.contains("blackstone")
        || id.contains("obsidian")
        || id.contains("black_")
    {
        0x404048
    } else if id.contains("bricks") && !id.contains("stone")
        || id.starts_with("brick")
        || id.contains("red_")
        || id.contains("granite")
        || id.contains("copper")
    {
        0xb96548
    } else if id.contains("blue") || id.contains("lapis") {
        0x506fa0
    } else if id.contains("yellow")
        || id.contains("gold")
        || id.contains("hay")
        || id.contains("torch")
        || id.contains("lantern")
    {
        0xe2b654
    } else if id.contains("purple") || id.contains("amethyst") {
        0x865ea9
    } else if id.contains("oak") && !id.contains("dark") || id.contains("birch") {
        0xc4a36a
    } else if id.contains("log")
        || id.contains("spruce")
        || id.contains("dark_oak")
        || id.contains("chest")
        || id.contains("wood")
    {
        0x735138
    } else if id.contains("terracotta") || id.contains("acacia") || id.contains("orange") {
        0xc17a54
    } else if id.contains("tuff") || id.contains("cobblestone") {
        0x73766e
    } else if id.contains("stone_brick") {
        0x96948c
    } else if id.contains("stone")
        || id.contains("gravel")
        || id.contains("andesite")
        || id.contains("gray")
    {
        0x838388
    } else {
        0xb3ada2
    };
    [(code >> 16) as u8, (code >> 8) as u8, code as u8]
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameStatus {
    Missing,
    Choosing,
    Reading(u8),
    Ready,
    Failed(String),
}
