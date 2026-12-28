mod material;
mod part;
mod refine;

pub use refine::Combine;

use blueprint::{Bounds, Position, Selection, Volume};
use material::{family, solid};

pub const DEFAULT_LIMIT: u32 = 4096;
pub const MAX_LIMIT: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    Part,
    Block,
    Material,
    State,
    Family,
    Solid,
}

#[derive(Clone, Copy, Debug)]
pub struct Wand {
    pub mode: Match,
    // west, east, down, up, north, south
    pub directions: [bool; 6],
    pub limit: u32,
}

impl Default for Wand {
    fn default() -> Self {
        Self {
            mode: Match::Part,
            directions: [true; 6],
            limit: DEFAULT_LIMIT,
        }
    }
}

// CPU traversal and the GPU preview share one bit per crop position
#[derive(Clone, Debug)]
pub struct Targets {
    words: Vec<u32>,
    count: u32,
    truncated: bool,
}

impl Targets {
    pub fn new(volume: &Volume) -> Self {
        Self {
            words: vec![
                0;
                (volume.bounds.volume() as usize + volume.decorations.len()).div_ceil(32)
            ],
            count: 0,
            truncated: false,
        }
    }

    pub fn words(&self) -> &[u32] {
        &self.words
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    pub fn contains(&self, key: u32) -> bool {
        self.words[key as usize / 32] & (1 << (key % 32)) != 0
    }

    pub fn insert(&mut self, key: u32) -> bool {
        let bit = 1 << (key % 32);
        let word = &mut self.words[key as usize / 32];
        if *word & bit != 0 {
            return false;
        }
        *word |= bit;
        self.count += 1;
        true
    }

    pub fn keys(&self) -> impl Iterator<Item = u32> + '_ {
        self.words
            .iter()
            .enumerate()
            .filter(|&(_, &w)| w != 0)
            .flat_map(|(i, &word)| {
                let mut bits = word;
                std::iter::from_fn(move || {
                    if bits == 0 {
                        return None;
                    }
                    let bit = bits.trailing_zeros();
                    bits &= bits - 1;
                    Some(i as u32 * 32 + bit)
                })
            })
    }
}

pub struct Work<'a> {
    pub volume: &'a Volume,
    pub cells: &'a [u16],
    pub selection: &'a Selection,
    pub bounds: Bounds,
    pub revealed: bool,
    pub filter: &'a str,
}

impl Work<'_> {
    fn visible(&self, key: u32) -> bool {
        self.revealed || self.selection.included(key)
    }

    fn accepts(&self, name: &str) -> bool {
        self.filter.is_empty() || name == self.filter
    }

    // brush fragments are already depth tested, including attached block details
    pub fn paint(&self, targets: &mut Targets, key: u32) -> bool {
        let Some(p) = self.volume.anchor(key) else {
            return false;
        };
        if !self.bounds.contains(p) || !self.visible(key) {
            return false;
        }
        if let Some(&slot) = self.cells.get(key as usize) {
            let state = &self.volume.palette[slot as usize];
            if state.air() || !self.accepts(&state.name) {
                return false;
            }
        } else {
            let d = &self.volume.decorations[(key - self.volume.bounds.volume()) as usize];
            if d.attached() || !self.accepts(&d.kind) {
                return false;
            }
        }
        targets.insert(key)
    }

    pub fn rectangle(&self, a: Position, b: Position) -> Result<Targets, &'static str> {
        if !self.bounds.contains(a)
            || !self.bounds.contains(b)
            || !self.volume.bounds.contains(a)
            || !self.volume.bounds.contains(b)
        {
            return Err("Both corners must be inside the current section or crop.");
        }
        let bounds =
            Bounds::from_corners([a[0], a[2]], [b[0], b[2]], a[1].min(b[1]), a[1].max(b[1]));
        let mut targets = Targets::new(self.volume);
        let matches: Vec<_> = self
            .volume
            .palette
            .iter()
            .map(|s| !s.air() && self.accepts(&s.name))
            .collect();
        let [x, y, z] = bounds.min;
        let [width, _, _] = bounds.size();
        for row in y..=bounds.max[1] {
            for depth in z..=bounds.max[2] {
                let start = self.volume.bounds.offset([x, row, depth]);
                for key in start..start + width {
                    if matches[self.cells[key as usize] as usize] && self.visible(key) {
                        targets.insert(key);
                    }
                }
            }
        }
        for (i, d) in self.volume.decorations.iter().enumerate() {
            if !d.attached() && bounds.contains(d.anchor) && self.accepts(&d.kind) {
                let key = self.volume.decoration_key(i);
                if self.visible(key) {
                    targets.insert(key);
                }
            }
        }
        if targets.count() == 0 {
            return Err("No matching blocks in this box.");
        }
        Ok(targets)
    }

    pub fn wand(&self, seed: u32, wand: Wand) -> Result<Targets, &'static str> {
        self.wand_face(seed, wand, None)
    }

    pub fn wand_face(
        &self,
        seed: u32,
        wand: Wand,
        normal: Option<Position>,
    ) -> Result<Targets, &'static str> {
        if !(1..=MAX_LIMIT).contains(&wand.limit) {
            return Err("Use a block limit from 1 to 1,000,000.");
        }
        let b = self.volume.bounds;
        let Some(&slot) = self.cells.get(seed as usize) else {
            return Err("Use Brush or Box for a decoration.");
        };
        let start = &self.volume.palette[slot as usize];
        if start.air() || !self.bounds.contains(b.point(seed)) || !self.visible(seed) {
            return Err("Select a visible block.");
        }
        if !self.accepts(&start.name) {
            return Err("This block does not match the material filter.");
        }
        if wand.mode == Match::Block {
            let mut targets = Targets::new(self.volume);
            targets.insert(seed);
            return Ok(targets);
        }
        if wand.mode == Match::Part && solid(start) {
            return Ok(part::select(self, seed, wand, normal));
        }
        if wand.mode == Match::Solid && !solid(start) {
            return Err("Choose a solid block.");
        }
        // compare every palette entry once, including duplicate states in other sections
        let matches: Vec<_> = self
            .volume
            .palette
            .iter()
            .map(|s| {
                !s.air()
                    && self.accepts(&s.name)
                    && match wand.mode {
                        // a plant or fluid has no structural face
                        Match::Part | Match::Material => s.name == start.name,
                        Match::Block => false,
                        Match::State => s == start,
                        Match::Family => family(s) == family(start),
                        Match::Solid => solid(s),
                    }
            })
            .collect();
        let mut targets = Targets::new(self.volume);
        let mut frontier = std::collections::VecDeque::from([seed]);
        targets.insert(seed);
        while let Some(k) = frontier.pop_front() {
            let point = b.point(k);
            for (i, &allowed) in wand.directions.iter().enumerate() {
                if !allowed {
                    continue;
                }
                let mut next = point;
                next[i / 2] += if i % 2 == 0 { -1 } else { 1 };
                if !self.bounds.contains(next) || !b.contains(next) {
                    continue;
                }
                let other = b.offset(next);
                if matches[self.cells[other as usize] as usize]
                    && self.visible(other)
                    && !targets.contains(other)
                {
                    if targets.count == wand.limit {
                        targets.truncated = true;
                        return Ok(targets);
                    }
                    targets.insert(other);
                    frontier.push_back(other);
                }
            }
        }
        Ok(targets)
    }
}
