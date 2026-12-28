use std::collections::VecDeque;

use super::{Faces, Position, State, Targets, Wand, X, Y, Z, add, allowed, neg};

// heights in quarter blocks. sample an upright stair between its two treads
#[derive(Clone, Copy)]
pub(super) struct Tile {
    pub height: i32,
    leaves: bool,
    related: bool,
}

fn base(name: &str) -> &str {
    let name = name.strip_prefix("polished_").unwrap_or(name);
    name.strip_suffix("_bricks")
        .or_else(|| name.strip_suffix("_tiles"))
        .unwrap_or(name)
}

impl Tile {
    pub fn new(s: &State, group: &str, seed: &str) -> Self {
        let id = s.id();
        let leaves = id.ends_with("_leaves");
        let height = if leaves
            || [
                "_trapdoor",
                "_door",
                "_fence_gate",
                "_log",
                "_wood",
                "_pane",
                "_sign",
            ]
            .iter()
            .any(|suffix| id.ends_with(suffix))
        {
            0
        } else if (id.ends_with("_slab") && s.property("type") == "bottom")
            || (id.ends_with("campfire") && s.property("lit") == "false")
        {
            2
        } else if id.ends_with("_stairs") && s.property("half") == "bottom" {
            3
        } else {
            4
        };
        Self {
            height,
            leaves,
            related: base(group) == base(seed),
        }
    }
}

impl Faces<'_> {
    // an indoor stair or floor can have the same profile as a roof
    pub(super) fn open_above(&self, [x, y, z]: Position) -> bool {
        let top = self.work.bounds.max[1].min(self.work.volume.bounds.max[1]);
        // a steep riser can have one tile immediately above it
        (y + 2..=top).all(|h| self.at([x, h, z]).is_none_or(|b| b.tile.leaves))
    }

    pub(super) fn roof(&self, p: Position, normal: Position) -> Option<Tile> {
        let b = self.at(p)?;
        if b.post
            || !b.accepted
            || b.tile.height == 0
            || b.shape == super::Surface::Soil
            || self.at(add(p, normal)).is_some_and(|a| !a.tile.leaves)
        {
            return None;
        }
        Some(b.tile)
    }
}

// whole and half steps share the same horizontal grid. the phase tells which
// row of a half pitch rises, even for an upside down stair or a double slab
#[derive(Clone, Copy)]
pub(super) struct Pitch {
    rise: i32,
    bias: i32,
    lift: Position,
}

fn along(p: Position, axis: Position) -> i32 {
    p[0] * axis[0] + p[1] * axis[1] + p[2] * axis[2]
}

impl Pitch {
    pub fn new(start: Position, axis: Position, lift: Position, rise: i32, phase: i32) -> Self {
        Self {
            rise,
            bias: phase - rise * along(start, axis),
            lift,
        }
    }

    fn level(self, p: Position, axis: Position) -> i32 {
        self.rise * along(p, axis) + self.bias
    }

    pub fn step(self, p: Position, axis: Position, dir: i32) -> Position {
        let phase = self.level(p, axis).rem_euclid(2);
        let rise = (phase + dir * self.rise).div_euclid(2);
        add(axis.map(|v| v * dir), self.lift.map(|v| v * rise))
    }

    pub fn fits(self, p: Position, axis: Position, tile: Tile) -> bool {
        self.lift != Y
            || self.rise != 1
            || tile
                .height
                .abs_diff(2 + 2 * self.level(p, axis).rem_euclid(2))
                <= 1
    }
}

fn height(faces: &Faces, p: Position) -> Option<i32> {
    let tile = faces.roof(p, Y)?;
    tile.related.then_some(4 * p[1] + tile.height)
}

fn neighbors(faces: &Faces, p: Position, h: i32) -> impl Iterator<Item = (Position, i32)> {
    [X, neg(X), Z, neg(Z)].into_iter().filter_map(move |step| {
        let q = add(p, step);
        [add(q, Y), q, add(q, neg(Y))].into_iter().find_map(|q| {
            let other = height(faces, q)?;
            (other.abs_diff(h) <= 4).then_some((q, other))
        })
    })
}

// a dome drops on all four sides of its crown. a gable continues along a
// ridge instead. bound the probe separately from the player's selection
pub(super) fn dome(faces: &Faces, start: Position, wand: Wand) -> Option<Targets> {
    const SIDE: usize = 17;
    const MID: usize = SIDE / 2;
    let seed = height(faces, start)?;
    let mut peak = seed;
    let mut samples = vec![(start, seed)];
    let mut seen = [[false; SIDE]; SIDE];
    seen[MID][MID] = true;
    let mut head = 0;
    while let Some(&(p, h)) = samples.get(head) {
        head += 1;
        for (q, other) in neighbors(faces, p, h) {
            let slot = |i: usize| (q[i] - start[i] + MID as i32) as usize;
            let (x, z) = (slot(0), slot(2));
            if x < SIDE && z < SIDE && !seen[x][z] {
                seen[x][z] = true;
                peak = peak.max(other);
                samples.push((q, other));
            }
        }
    }
    // a broad level platform can have a flight of stairs on every side
    let crown = samples.iter().filter(|(_, h)| *h >= peak - 1).count();
    if 4 * crown >= samples.len() {
        return None;
    }
    // an isolated step on a flat floor has no intermediate course
    let low = samples.iter().map(|&(_, h)| h).min()?;
    if !samples.iter().any(|&(_, h)| h >= low + 2 && h <= peak - 2) {
        return None;
    }
    for axis in [X, neg(X), Z, neg(Z)] {
        let edge = samples
            .iter()
            .filter(|(_, h)| *h >= peak - 2)
            .map(|&(p, _)| along(p, axis))
            .max()?;
        if samples
            .iter()
            .filter(|&&(p, h)| along(p, axis) > edge && h <= peak - 4)
            .take(3)
            .count()
            < 3
        {
            return None;
        }
    }
    let v = faces.work.volume;
    let mut targets = Targets::new(v);
    targets.insert(v.bounds.offset(start));
    let mut queue = VecDeque::from([(start, seed)]);
    while let Some((p, h)) = queue.pop_front() {
        for (q, other) in neighbors(faces, p, h) {
            let k = v.bounds.offset(q);
            if targets.contains(k) || !allowed(add(q, neg(p)), wand) {
                continue;
            }
            if targets.count == wand.limit {
                targets.truncated = true;
                return Some(targets);
            }
            targets.insert(k);
            queue.push_back((q, other));
        }
    }
    Some(targets)
}
