use blueprint::{Bounds, Volume, color};

pub type Instance = [u32; 2];
pub type Template = [[f32; 4]; 6];
pub const MAX_FACES: usize = 16_000_000;
pub const CHUNK: [u32; 3] = [64, 32, 64];

const CUBE: [[[f32; 3]; 3]; 6] = [
    [[0., 0., 0.], [0., 0., 1.], [0., 1., 0.]],
    [[1., 0., 1.], [0., 0., -1.], [0., 1., 0.]],
    [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]],
    [[0., 1., 1.], [1., 0., 0.], [0., 0., -1.]],
    [[1., 0., 0.], [-1., 0., 0.], [0., 1., 0.]],
    [[0., 0., 1.], [1., 0., 0.], [0., 1., 0.]],
];

pub struct Models {
    pub faces: Vec<Template>,
    pub states: Vec<Shape>,
}

#[derive(Default)]
pub struct Shape {
    pub full: bool,
    pub faces: Vec<Face>,
}

#[derive(Clone, Copy)]
pub struct Face {
    pub template: u32,
    pub cull: Option<usize>,
}

impl Models {
    pub fn cubes(volume: &Volume) -> Self {
        let mut faces = Vec::new();
        let mut states = Vec::new();
        for state in &volume.palette {
            let mut shape = Shape::default();
            if !state.air() {
                let rgb = color(state.id()).map(|n| f32::from(n) / 255.);
                shape.full = true;
                for (i, [p, u, v]) in CUBE.into_iter().enumerate() {
                    let shade = [0.78, 0.68, 0.54, 1., 0.73, 0.87][i];
                    shape.faces.push(Face {
                        template: faces.len() as u32,
                        cull: Some(i),
                    });
                    faces.push([
                        [p[0], p[1], p[2], 0.],
                        [u[0], u[1], u[2], 0.],
                        [v[0], v[1], v[2], 0.],
                        [0., 1., 1., 0.],
                        [0., -1., shade, 0.],
                        [rgb[0], rgb[1], rgb[2], 1.],
                    ]);
                }
            }
            states.push(shape);
        }
        Self { faces, states }
    }
}

pub struct Grid {
    pub bounds: Bounds,
    pub cells: Vec<u16>,
    pub models: Models,
}

pub struct Batch {
    pub start: [u32; 3],
    pub end: [u32; 3],
    pub layers: Vec<u32>,
    pub faces: Vec<Instance>,
}

impl Grid {
    pub fn new(volume: &Volume, models: Models) -> Self {
        Self {
            bounds: volume.bounds,
            cells: volume.expand(),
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
            layers: vec![0],
        };
        let area = w * d;
        let full = |n: u32| self.models.states[self.cells[n as usize] as usize].full;
        for y in start[1]..end[1] {
            for z in start[2]..end[2] {
                let base = (y * d + z) * w;
                for x in start[0]..end[0] {
                    let key = base + x;
                    let id = self.cells[key as usize];
                    if id == 0 {
                        continue;
                    }
                    let shape = &self.models.states[id as usize];
                    if shape.faces.is_empty() {
                        continue;
                    }
                    let covered = [
                        x > 0 && full(key - 1),
                        x + 1 < w && full(key + 1),
                        y > 0 && full(key - area),
                        y + 1 < h && full(key + area),
                        z > 0 && full(key - w),
                        z + 1 < d && full(key + w),
                    ];
                    if covered.iter().all(|n| *n) && shape.full {
                        continue;
                    }
                    for face in &shape.faces {
                        if face.cull.is_some_and(|i| covered[i]) {
                            continue;
                        }
                        batch.faces.push([key, face.template]);
                    }
                    if batch.faces.len() > 4_000_000 {
                        return Err("This area has too much detail. Choose a smaller crop.");
                    }
                }
            }
            batch.layers.push(batch.faces.len() as u32);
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
        let grid = Grid::new(&volume, Models::cubes(&volume));
        let batches = grid.batches();
        assert_eq!(batches.len(), 4);
        let faces: usize = batches
            .into_iter()
            .map(|pos| grid.build(pos).unwrap().faces.len())
            .sum();
        assert_eq!(faces, 2 * (67 * 41 + 67 * 18 + 41 * 18));
    }
}
