use blueprint::{Bounds, Class, LIQUID, Models, SUBMERGED, Selection, Shape, TRANSLUCENT, Volume};
use std::collections::BTreeSet;

pub type Instance = [u32; 2];
const UNCERTAIN: u32 = 1 << 29;
const REMOVED: u32 = 1 << 30;
pub const MAX_FACES: usize = 16_000_000;
pub const CHUNK: [u32; 3] = [64, 32, 64];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Lower {
    Visible,
    Dimmed,
    Hidden,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub axis: usize,
    pub layer: u32,
    pub lower: Lower,
}

impl Cut {
    pub fn includes(self, cell: [u32; 3]) -> bool {
        let at = cell[self.axis];
        self.layer == at || (self.layer > at && self.lower != Lower::Hidden)
    }
}

pub struct Grid {
    pub bounds: Bounds,
    pub cells: Vec<u16>,
    pub selection: Selection,
    pub reveal: bool,
    pub models: Models,
    details: Vec<Vec<usize>>,
}

pub struct Batch {
    pub start: [u32; 3],
    pub end: [u32; 3],
    pub layers: Vec<u32>,
    pub translucent: Vec<Instance>,
    pub translucent_layers: Vec<u32>,
    pub faces: Vec<Instance>,
}

impl Grid {
    pub fn new(volume: &Volume, models: Models, selection: Selection) -> Self {
        let [w, h, d] = volume.bounds.size();
        let mut details = vec![vec![]; h as usize];
        for (i, detail) in models.extras.iter().enumerate() {
            details[(detail.anchor / w / d) as usize].push(i);
        }
        Self {
            bounds: volume.bounds,
            cells: volume.expand(),
            selection,
            reveal: false,
            details,
            models,
        }
    }

    // refreshing a boundary cell can expose its neighbor in another spatial chunk
    pub fn touched(&self, volume: &Volume, keys: impl Iterator<Item = u32>) -> BTreeSet<[u32; 3]> {
        let mut dirty = BTreeSet::new();
        let size = self.bounds.size();
        for key in keys {
            let Some(point) = volume.anchor(key) else {
                continue;
            };
            let local: [u32; 3] = std::array::from_fn(|i| point[i].abs_diff(self.bounds.min[i]));
            let start = std::array::from_fn(|i| local[i] / CHUNK[i] * CHUNK[i]);
            dirty.insert(start);
            for axis in 0..3 {
                let mut next = start;
                if local[axis] == start[axis] && start[axis] != 0 {
                    next[axis] -= CHUNK[axis];
                } else if local[axis] + 1 == start[axis] + CHUNK[axis]
                    && local[axis] + 1 < size[axis]
                {
                    next[axis] += CHUNK[axis];
                } else {
                    continue;
                }
                dirty.insert(next);
            }
        }
        dirty
    }

    fn mark(&self, key: u32) -> u32 {
        if self.reveal && !self.selection.included(key) {
            REMOVED
        } else if self.selection.class(key) == Class::Uncertain
            && self.selection.decision(key).is_none()
        {
            UNCERTAIN
        } else {
            0
        }
    }

    pub fn batches(&self) -> Vec<[u32; 3]> {
        let [w, h, d] = self.bounds.size();
        let mut starts = Vec::new();
        for y in (0..h).step_by(CHUNK[1] as usize) {
            for z in (0..d).step_by(CHUNK[2] as usize) {
                for x in (0..w).step_by(CHUNK[0] as usize) {
                    starts.push([x, y, z]);
                }
            }
        }
        starts
    }

    // keep the starting instance at each elevation for constant-time layer ranges
    pub fn build(&self, start: [u32; 3]) -> Result<Batch, &'static str> {
        self.region(start, None)
    }

    // only the active plane needs new neighbor tests, all other ranges stay on the GPU
    pub fn slice(&self, cut: Cut) -> Result<Vec<Batch>, &'static str> {
        let size = self.bounds.size();
        if cut.axis > 2
            || cut.layer >= size[cut.axis]
            || (cut.axis != 1 && cut.lower != Lower::Hidden)
        {
            return Err("Invalid cross section.");
        }
        let mut result = Vec::new();
        let mut faces = 0;
        let [a, b] = match cut.axis {
            0 => [2, 1],
            1 => [0, 2],
            _ => [0, 1],
        };
        let mut start = [0; 3];
        start[cut.axis] = cut.layer;
        for outer in (0..size[b]).step_by(CHUNK[b] as usize) {
            start[b] = outer;
            for inner in (0..size[a]).step_by(CHUNK[a] as usize) {
                start[a] = inner;
                let batch = self.region(start, Some(cut))?;
                faces += batch.faces.len() + batch.translucent.len();
                if faces > MAX_FACES {
                    return Err("This layer has too much detail to draw.");
                }
                result.push(batch)
            }
        }
        Ok(result)
    }

    fn region(&self, start: [u32; 3], cut: Option<Cut>) -> Result<Batch, &'static str> {
        let sizes = self.bounds.size();
        let [w, h, d] = sizes;
        let mut end = std::array::from_fn(|i| (start[i] + CHUNK[i]).min(sizes[i]));
        let mut clipped = [false; 6];
        if let Some(cut) = cut {
            end[cut.axis] = start[cut.axis] + 1;
            clipped[cut.axis * 2] = cut.lower == Lower::Hidden;
            clipped[cut.axis * 2 + 1] = true;
        }
        let mut batch = Batch {
            start,
            end,
            faces: Vec::new(),
            translucent: Vec::new(),
            translucent_layers: vec![0],
            layers: vec![0],
        };
        let area = w * d;
        let outside = Shape::default();
        let state = |key: u32| {
            let slot = self.cells[key as usize];
            if slot == 0 || (!self.reveal && !self.selection.included(key)) {
                outside
            } else {
                self.models.states[slot as usize]
            }
        };
        for y in start[1]..end[1] {
            for z in start[2]..end[2] {
                let base = (y * d + z) * w;
                for x in start[0]..end[0] {
                    let key = base + x;
                    let shape = state(key);
                    if shape.start == shape.end {
                        continue;
                    }
                    let adjacent = [
                        if x > 0 && !clipped[0] {
                            state(key - 1)
                        } else {
                            outside
                        },
                        if x + 1 < w && !clipped[1] {
                            state(key + 1)
                        } else {
                            outside
                        },
                        if y > 0 && !clipped[2] {
                            state(key - area)
                        } else {
                            outside
                        },
                        if y + 1 < h && !clipped[3] {
                            state(key + area)
                        } else {
                            outside
                        },
                        if z > 0 && !clipped[4] {
                            state(key - w)
                        } else {
                            outside
                        },
                        if z + 1 < d && !clipped[5] {
                            state(key + w)
                        } else {
                            outside
                        },
                    ];
                    if shape.opaque == 63 && adjacent.iter().all(|n| n.opaque == 63) {
                        continue;
                    }
                    let submerged = shape.liquid != 0 && adjacent[3].liquid == shape.liquid;
                    let mark = self.mark(key);
                    for i in shape.start..shape.end {
                        let flags = self.models.faces[i as usize][5][3] as u8;
                        let side = flags & 7;
                        let fluid = flags & LIQUID != 0;
                        let mut instance = i | mark;
                        if side != 0 {
                            let dir = (side - 1) as usize;
                            let other = adjacent[dir];
                            if other.opaque & (1 << (dir ^ 1)) != 0
                                || (!fluid && shape.join != 0 && other.join == shape.join)
                            {
                                continue;
                            }
                            if fluid && other.liquid == shape.liquid {
                                let neighbor = match dir {
                                    0 => key - 1,
                                    1 => key + 1,
                                    4 => key - w,
                                    5 => key + w,
                                    _ => continue,
                                };
                                let covered = !clipped[3]
                                    && y + 1 < h
                                    && state(neighbor + area).liquid == shape.liquid;
                                if covered || (!submerged && other.level <= shape.level) {
                                    continue;
                                }
                                // draw just the height difference at a falling liquid edge
                                instance |= u32::from(8 - other.level) << 20;
                            }
                        }
                        let buffer = if flags & TRANSLUCENT != 0 {
                            &mut batch.translucent
                        } else {
                            &mut batch.faces
                        };
                        if fluid && submerged {
                            instance |= SUBMERGED
                        }
                        buffer.push([key, instance]);
                    }
                    if batch.faces.len() + batch.translucent.len() > 4_000_000 {
                        return Err("This area has too much detail. Choose a smaller crop.");
                    }
                }
            }
            for &index in &self.details[y as usize] {
                let extra = &self.models.extras[index];
                let k = extra.anchor;
                if (!self.reveal && !self.selection.included(extra.key))
                    || !(start[0]..end[0]).contains(&(k % w))
                    || !(start[2]..end[2]).contains(&(k / w % d))
                {
                    continue;
                }
                for i in extra.shape.start..extra.shape.end {
                    let flags = self.models.faces[i as usize][5][3] as u8;
                    let buffer = if flags & TRANSLUCENT != 0 {
                        &mut batch.translucent
                    } else {
                        &mut batch.faces
                    };
                    // preserve anchor height for free decorations whose geometry spans layers
                    buffer.push([extra.key, i | (y << 20) | self.mark(extra.key)]);
                }
            }
            batch.layers.push(batch.faces.len() as u32);
            batch
                .translucent_layers
                .push(batch.translucent.len() as u32);
        }
        Ok(batch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blueprint::State;
    #[test]
    fn falling_liquid_draws_only_the_exposed_strip_until_cut() {
        let grid = Grid {
            bounds: Bounds::from_corners([0, 0], [1, 0], 0, 1),
            cells: vec![1, 1, 1, 0],
            selection: Selection::default(),
            reveal: false,
            details: vec![vec![], vec![]],
            models: Models {
                states: vec![
                    Shape::default(),
                    Shape {
                        end: 6,
                        liquid: 1,
                        ..Default::default()
                    },
                ],
                faces: (1..=6)
                    .map(|side| {
                        let mut face = [[0.; 4]; 6];
                        face[5][3] = f32::from(side | LIQUID | TRANSLUCENT);
                        face
                    })
                    .collect(),
                ..Default::default()
            },
        };
        let interface = |batch: &Batch| {
            batch
                .translucent
                .iter()
                .copied()
                .filter(|[key, i]| {
                    (*key == 0 && i & 0xfffff == 1) || (*key == 1 && i & 0xfffff == 0)
                })
                .collect::<Vec<_>>()
        };
        let wall = grid.build([0; 3]).unwrap();
        assert_eq!(interface(&wall), [[0, SUBMERGED | (8 << 20) | 1]]);
        let cut = grid
            .slice(Cut {
                axis: 1,
                layer: 0,
                lower: Lower::Visible,
            })
            .unwrap();
        assert!(interface(&cut[0]).is_empty());
    }

    #[test]
    fn only_exterior_faces_across_spatial_chunks() {
        let bounds = Bounds::from_corners([-17, -16], [49, 1], -20, 20);
        let volume = Volume {
            bounds,
            palette: ["air", "stone"]
                .map(|s| State {
                    name: format!("minecraft:{s}"),
                    properties: Default::default(),
                })
                .to_vec(),
            decorations: vec![],
            sections: vec![vec![1]; bounds.sections().volume() as usize],
        };
        let models = Models {
            states: vec![
                Shape::default(),
                Shape {
                    end: 6,
                    opaque: 63,
                    ..Default::default()
                },
            ],
            faces: (1..=6)
                .map(|i| {
                    let mut f = [[0.; 4]; 6];
                    f[5][3] = i as f32;
                    f
                })
                .collect(),
            ..Default::default()
        };
        assert_eq!(volume.nonempty_count(), bounds.volume());
        let mut grid = Grid::new(&volume, models, Selection::new(&volume));
        let batches = grid.batches();
        assert_eq!(batches.len(), 4);
        let faces: usize = batches
            .into_iter()
            .map(|pos| grid.build(pos).unwrap().faces.len())
            .sum();
        assert_eq!(faces, 2 * (67 * 41 + 67 * 18 + 41 * 18));
        for layer in [0, 1, 31, 32, 39, 40] {
            for lower in [Lower::Dimmed, Lower::Hidden, Lower::Visible] {
                let cut = Cut {
                    axis: 1,
                    layer,
                    lower,
                };
                let top = grid.slice(cut).unwrap();
                let mut caps = vec![0; 67 * 18];
                for [key, i] in top.into_iter().flat_map(|b| b.faces) {
                    assert_eq!(key / (67 * 18), layer);
                    if i == 3 {
                        caps[key as usize % (67 * 18)] += 1;
                    }
                    if i == 2 {
                        assert!(layer == 0 || lower == Lower::Hidden);
                    }
                }
                assert!(caps.iter().all(|n| *n == 1));
            }
        }
        // a vertical slice exposes both faces of each cell, including across chunk seams
        for axis in [0, 2] {
            for layer in [0, 1, bounds.size()[axis] - 1] {
                let cut = Cut {
                    axis,
                    layer,
                    lower: Lower::Hidden,
                };
                let mut caps = [0; 2];
                for [key, i] in grid.slice(cut).unwrap().into_iter().flat_map(|b| b.faces) {
                    let p = bounds.point(key);
                    assert_eq!(p[axis].abs_diff(bounds.min[axis]), layer);
                    if i as usize / 2 == axis {
                        caps[i as usize % 2] += 1;
                    }
                }
                assert_eq!(caps, [bounds.volume() / bounds.size()[axis]; 2]);
            }
        }
        grid.selection.set_suggestion(0, Class::Uncertain, false);
        assert!(grid.build([0; 3]).unwrap().faces.contains(&[0, UNCERTAIN]));
        grid.selection.set_override(0, Some(true));
        assert!(grid.build([0; 3]).unwrap().faces.contains(&[0, 0]));
        let key = bounds.offset([47, -1, -6]);
        grid.selection.set_override(key, Some(false));
        let touched = grid.touched(&volume, std::iter::once(key));
        assert_eq!(touched, BTreeSet::from([[0, 0, 0], [64, 0, 0]]));
        let exposed = grid.build([0; 3]).unwrap();
        assert!(exposed.faces.contains(&[key - 1, 1]));
        grid.reveal = true;
        assert!(!grid.build([0; 3]).unwrap().faces.contains(&[key - 1, 1]));
        grid.selection.set_override(0, Some(false));
        assert!(grid.build([0; 3]).unwrap().faces.contains(&[0, REMOVED]));
    }
}
