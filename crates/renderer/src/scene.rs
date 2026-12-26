pub const SIZE: [f32; 2] = [1000., 480.];
pub const TOP: u8 = 9;
const WIDTH: u8 = 13;
const DEPTH: u8 = 11;
pub type Block = [u8; 3];
type Point = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Grass,
    Stone,
    Bricks,
    Copper,
    Lamp,
    Air,
}

impl Material {
    fn color(self) -> [f32; 3] {
        match self {
            Self::Grass => [0.48, 0.69, 0.42],
            Self::Stone => [0.72, 0.77, 0.83],
            Self::Bricks => [0.92, 0.89, 0.80],
            Self::Copper => [0.22, 0.76, 0.71],
            Self::Lamp => [1., 0.69, 0.20],
            Self::Air => [0.17, 0.22, 0.29],
        }
    }
}

// synthetic watchtower centered at (6, 5) in a 13 × 11 footprint
pub fn block([x, y, z]: Block) -> Material {
    use Material::*;
    let dx = x.abs_diff(6);
    let dz = z.abs_diff(5);
    let radius = dx.max(dz);
    let along = dx.min(dz);
    match y {
        0 if x < WIDTH && z < DEPTH => Grass,
        1 if radius <= 4 => Stone,
        2..=4 if radius == 3 && along == 0 => Air,
        5 if radius == 3 && along == 2 => Lamp,
        2..=6 if radius == 3 && along == 3 => Stone,
        2..=6 if radius == 3 => Bricks,
        7 if radius <= 4 => Copper,
        8 if radius <= 4 => Bricks,
        9 if radius == 4 && along.is_multiple_of(2) => Stone,
        _ => Air,
    }
}

const EAST: Point = [20., 10.];
const SOUTH: Point = [-20., 10.];
const UP: Point = [0., -23.];

#[derive(PartialEq)]
pub struct Face {
    position: Block,
    origin: Point,
    u: Point,
    v: Point,
    shade: f32,
}

impl Face {
    pub fn instance(&self, selected: Option<Block>) -> [f32; 10] {
        let [x, y] = self.origin;
        let [r, g, b] = block(self.position).color().map(|v| v * self.shade);
        let sx = 2. / SIZE[0];
        let sy = -2. / SIZE[1];
        [
            x * sx - 1.,
            y * sy + 1.,
            self.u[0] * sx,
            self.u[1] * sy,
            self.v[0] * sx,
            self.v[1] * sy,
            r,
            g,
            b,
            f32::from(selected == Some(self.position)),
        ]
    }

    fn contains(&self, [x, y]: Point) -> bool {
        let delta = [x - self.origin[0], y - self.origin[1]];
        let cross = |a: Point, b: Point| a[0] * b[1] - a[1] * b[0];
        let area = cross(self.u, self.v);
        let u = cross(delta, self.v) / area;
        let v = cross(self.u, delta) / area;
        (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)
    }
}

pub fn faces(layer: u8) -> Vec<Face> {
    let mut faces = Vec::new();
    // from the positive octant, overlapping voxels are ordered on every axis
    for x in 0..WIDTH {
        for z in 0..DEPTH {
            for y in 0..=layer {
                let position = [x, y, z];
                if block(position) == Material::Air {
                    continue;
                }
                let sx = 238. + 20. * (f32::from(x) - f32::from(z));
                let sy = 210. + 10. * f32::from(x + z) - 23. * f32::from(y);
                if block([x + 1, y, z]) == Material::Air {
                    faces.push(Face {
                        position,
                        origin: [sx + 20., sy + 10.],
                        u: SOUTH,
                        v: UP,
                        shade: 0.64,
                    });
                }
                if block([x, y, z + 1]) == Material::Air {
                    faces.push(Face {
                        position,
                        origin: [sx - 20., sy + 10.],
                        u: EAST,
                        v: UP,
                        shade: 0.86,
                    });
                }
                if y == layer || block([x, y + 1, z]) == Material::Air {
                    faces.push(Face {
                        position,
                        origin: [sx, sy - 23.],
                        u: EAST,
                        v: SOUTH,
                        shade: 1.,
                    });
                }
            }

            faces.push(Face {
                position: [x, layer, z],
                origin: [548. + 32. * f32::from(x), 64. + 32. * f32::from(z)],
                u: [32., 0.],
                v: [0., 32.],
                shade: 1.,
            });
        }
    }
    faces
}

// picking walks the same geometry in reverse paint order, respecting the cut
pub fn pick(faces: &[Face], point: Point) -> Option<Block> {
    let face = faces.iter().rev().find(|f| f.contains(point))?;
    (block(face.position) != Material::Air).then_some(face.position)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_model_agree_on_topmost_block() {
        let model = faces(TOP);
        assert_eq!(pick(&model, [258., 180.]), Some([10, 9, 9]));
        assert_eq!(pick(&model, [884., 368.]), Some([10, 9, 9]));
        assert_eq!(pick(&model, [756., 240.]), None);
        assert_eq!(pick(&model, [0., 0.]), None);
    }

    #[test]
    fn cut_exposes_hidden_top_and_clips_above_it() {
        let top = |face: &Face| face.position == [6, 7, 5] && face.v == SOUTH;
        assert!(!faces(TOP).iter().any(top));
        let cut = faces(7);
        assert!(cut.iter().any(top));
        assert!(cut.iter().all(|face| face.position[1] <= 7));
        assert_eq!(pick(&cut, [258., 146.]), Some([6, 7, 5]));
        assert_eq!(pick(&cut, [756., 240.]), Some([6, 7, 5]));
        assert_eq!(block([6, 7, 5]), Material::Copper);
    }

    #[test]
    fn bottom_grid_includes_all_four_corner_blocks_and_respects_bounds() {
        let grid = faces(0);
        for x in [0, 12] {
            for z in [0, 10] {
                let center = [564. + 32. * f32::from(x), 80. + 32. * f32::from(z)];
                assert_eq!(pick(&grid, center), Some([x, 0, z]));
            }
        }
        assert_eq!(pick(&grid, [964., 416.]), None);
        assert_eq!(pick(&grid, [548., 64.]), Some([0, 0, 0]));
        assert_eq!(pick(&grid, [963., 415.]), Some([12, 0, 10]));
    }

    #[test]
    fn base_edges_have_pickable_exposed_walls() {
        let grid = faces(0);
        assert_eq!(block([13, 0, 5]), Material::Air);
        assert_eq!(block([6, 0, 11]), Material::Air);
        assert_eq!(pick(&grid, [388., 374.]), Some([12, 0, 5]));
        assert_eq!(pick(&grid, [148., 364.]), Some([6, 0, 10]));
    }

    #[test]
    fn every_cut_surface_is_pickable_and_maps_inside_canvas() {
        for y in 0..=TOP {
            let model = faces(y);
            for face in &model {
                let [x, _, z] = face.position;
                let [sx, sy, ux, uy, vx, vy, _, _, _, selected] =
                    face.instance(Some(face.position));
                assert_eq!(selected, 1.);
                assert!((sx + ux + vx).abs() <= 1. && (sy + uy + vy).abs() <= 1.);
                if face.position[1] == y && face.v == SOUTH {
                    let center = [face.origin[0], face.origin[1] + 10.];
                    assert_eq!(pick(&model, center), Some([x, y, z]));
                }
            }
        }
    }
}
