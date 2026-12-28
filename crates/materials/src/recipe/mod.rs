//! Local Java recipes, and the dependency order for a fixed choice of conversions.

mod defaults;
mod graph;
mod plan;
mod read;

use std::collections::BTreeMap;

pub use graph::{Batch, Graph, Source};
use minecraft::assets::GameData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Craft,
    Cut,
    Smelt,
    Blast,
    Smoke,
    Campfire,
    Smith,
}

#[derive(Debug)]
pub struct Recipe {
    pub id: String,
    pub method: Method,
    pub yield_count: u64,
    // one slot per consumed unit, with all valid choices for that slot
    pub slots: Vec<Vec<String>>,
}

#[derive(Default)]
pub struct Book {
    version: Option<blueprint::JavaVersion>,
    pub choices: BTreeMap<String, Vec<Recipe>>,
    pub dynamic: usize,
    special: std::collections::BTreeSet<String>,
    pub invalid: usize,
}

impl Book {
    pub fn read(game: &GameData) -> Self {
        let mut book = read::parse(game.files());
        book.version = Some(game.version());
        book
    }
}
