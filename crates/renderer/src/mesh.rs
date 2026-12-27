use blueprint::{Bounds, LIQUID, Models, SUBMERGED, Shape, TRANSLUCENT, Volume};

pub type Instance = [u32; 2];
pub const MAX_FACES: usize = 16_000_000;
pub const CHUNK: [u32; 3] = [64, 32, 64];

pub struct Grid {
    pub bounds: Bounds,
    pub cells: Vec<u16>,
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
    pub fn new(volume: &Volume, models: Models) -> Self {
        let [w, h, d] = volume.bounds.size();
        let mut details = vec![vec![]; h as usize];
        for (i, detail) in models.extras.iter().enumerate() {
            details[(detail.anchor / w / d) as usize].push(i);
        }
        Self {
            bounds: volume.bounds,
            cells: volume.expand(),
            details,
            models,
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
        let sizes = self.bounds.size();
        let [w, h, d] = sizes;
        let end = std::array::from_fn(|i| (start[i] + CHUNK[i]).min(sizes[i]));
        let mut batch = Batch {
            start,
            end,
            faces: Vec::new(),
            translucent: Vec::new(),
            translucent_layers: vec![0],
            layers: vec![0],
        };
        let area = w * d;
        let state = |key: u32| self.models.states[self.cells[key as usize] as usize];
        let outside = Shape::default();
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
                        if x > 0 { state(key - 1) } else { outside },
                        if x + 1 < w { state(key + 1) } else { outside },
                        if y > 0 { state(key - area) } else { outside },
                        if y + 1 < h {
                            state(key + area)
                        } else {
                            outside
                        },
                        if z > 0 { state(key - w) } else { outside },
                        if z + 1 < d { state(key + w) } else { outside },
                    ];
                    if shape.opaque == 63 && adjacent.iter().all(|n| n.opaque == 63) {
                        continue;
                    }
                    let submerged = shape.liquid != 0 && adjacent[3].liquid == shape.liquid;
                    for i in shape.start..shape.end {
                        let flags = self.models.faces[i as usize][5][3] as u8;
                        let side = flags & 7;
                        let fluid = flags & LIQUID != 0;
                        if side != 0 {
                            let dir = (side - 1) as usize;
                            let other = adjacent[dir];
                            if other.opaque & (1 << (dir ^ 1)) != 0
                                || (!fluid && shape.join != 0 && other.join == shape.join)
                                || (fluid
                                    && other.liquid == shape.liquid
                                    && (dir == 2 || dir == 3 || other.level <= shape.level))
                            {
                                continue;
                            }
                        }
                        let buffer = if flags & TRANSLUCENT != 0 {
                            &mut batch.translucent
                        } else {
                            &mut batch.faces
                        };
                        buffer.push([key, if fluid && submerged { i | SUBMERGED } else { i }]);
                    }
                    if batch.faces.len() + batch.translucent.len() > 4_000_000 {
                        return Err("This area has too much detail. Choose a smaller crop.");
                    }
                }
            }
            for &index in &self.details[y as usize] {
                let extra = &self.models.extras[index];
                let k = extra.anchor;
                if !(start[0]..end[0]).contains(&(k % w))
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
                    buffer.push([extra.key, i]);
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
        let grid = Grid::new(&volume, models);
        let batches = grid.batches();
        assert_eq!(batches.len(), 4);
        let faces: usize = batches
            .into_iter()
            .map(|pos| grid.build(pos).unwrap().faces.len())
            .sum();
        assert_eq!(faces, 2 * (67 * 41 + 67 * 18 + 41 * 18));
    }
}
