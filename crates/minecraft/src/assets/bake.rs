#[cfg(test)]
mod audit;
mod decorations;
mod inventory;
mod special;

use std::collections::HashMap;

use anyhow::{Context, Result, ensure};
use blueprint::{LIQUID, MAX_TEMPLATES, Models, Shape, State, TRANSLUCENT, Template, Volume};
use glam::{Mat3, Vec2, Vec3};

use super::{
    GameData, Rotation,
    texture::{Atlas, Sprite},
};

pub(super) const SIDES: [&str; 6] = ["west", "east", "down", "up", "north", "south"];
const LEATHER: u32 = 0xa06540;
const NORMALS: [Vec3; 6] = [
    Vec3::NEG_X,
    Vec3::X,
    Vec3::NEG_Y,
    Vec3::Y,
    Vec3::NEG_Z,
    Vec3::Z,
];

pub(super) fn face(min: Vec3, max: Vec3, dir: usize) -> [Vec3; 3] {
    let [x, y, z] = min.to_array();
    let [a, b, c] = max.to_array();
    let [w, h, d] = (max - min).to_array();
    let (base, u, v) = match dir {
        0 => ([x, y, z], [0., 0., d], [0., h, 0.]),
        1 => ([a, y, c], [0., 0., -d], [0., h, 0.]),
        2 => ([x, y, z], [w, 0., 0.], [0., 0., d]),
        3 => ([x, b, c], [w, 0., 0.], [0., 0., -d]),
        4 => ([a, y, z], [-w, 0., 0.], [0., h, 0.]),
        _ => ([x, y, c], [w, 0., 0.], [0., h, 0.]),
    };
    [base, u, v].map(Vec3::from)
}

fn default_uv([x, y, z]: [f32; 3], [a, b, c]: [f32; 3], i: usize) -> [f32; 4] {
    match i {
        0 => [z, 16. - b, c, 16. - y],
        1 => [16. - c, 16. - b, 16. - z, 16. - y],
        2 => [x, 16. - c, a, 16. - z],
        3 => [x, z, a, c],
        4 => [16. - a, 16. - b, 16. - x, 16. - y],
        _ => [x, 16. - b, a, 16. - y],
    }
}

fn rotated(dir: usize, rotation: Mat3) -> usize {
    let n = rotation * NORMALS[dir];
    NORMALS.iter().position(|v| v.dot(n) > 0.99).unwrap_or(dir)
}

fn element_axes(r: &Rotation) -> Result<Mat3> {
    let [x, y, z] = r
        .angles()
        .context("Invalid element rotation")?
        .map(f32::to_radians);
    let mut axes = Mat3::from_rotation_z(z) * Mat3::from_rotation_y(y) * Mat3::from_rotation_x(x);
    if r.rescale {
        // keep the face width for oblique rotations, including negative angles
        let scale = |angle: f32| {
            let tilt = (angle.abs() + std::f32::consts::FRAC_PI_4)
                .rem_euclid(std::f32::consts::FRAC_PI_2)
                - std::f32::consts::FRAC_PI_4;
            tilt.cos().recip()
        };
        let [a, b, c] = [x, y, z].map(scale);
        axes = Mat3::from_diagonal(Vec3::new(b * c, a * c, a * b)) * axes;
    }
    Ok(axes)
}

fn texture_coords(rect: [f32; 4], rotation: i32, lock: Option<(usize, Mat3)>) -> [Vec2; 3] {
    let [x, y, a, b] = rect;
    let uv = |mut p: Vec2| {
        for _ in 0..rotation.rem_euclid(360) / 90 {
            p = Vec2::new(p.y, 1. - p.x)
        }
        let mut v = Vec2::new(x + (a - x) * p.x, y + (b - y) * p.y);
        if let Some((dir, r)) = lock {
            let [_, u0, v0] = face(Vec3::ZERO, Vec3::ONE, dir);
            let [_, u1, v1] = face(Vec3::ZERO, Vec3::ONE, rotated(dir, r));
            let axis = r * (u0 * (v.x - 8.) - v0 * (v.y - 8.));
            v = Vec2::new(axis.dot(u1) + 8., 8. - axis.dot(v1));
        }
        v / 16.
    };
    [uv(Vec2::Y), uv(Vec2::ONE), uv(Vec2::ZERO)]
}

pub(super) fn shade(n: Vec3) -> f32 {
    (n.x.abs() * 0.72 + n.z.abs() * 0.86 + n.y.abs() * if n.y > 0. { 1. } else { 0.56 })
        / n.abs().element_sum().max(0.01)
}

pub(super) fn template(
    [p, u, v]: [Vec3; 3],
    sprite: Option<Sprite>,
    coords: [Vec2; 3],
    tint: Vec3,
    light: f32,
    material: f32,
    mut flags: u8,
) -> Template {
    let flat = sprite.map_or(tint, |s| s.average * tint);
    let [base, a, b] = coords.map(|pos| sprite.map_or(pos, |s| s.origin + s.size * pos));
    let du = a - base;
    let dv = b - base;
    if sprite.is_some_and(|s| s.blend) {
        flags |= TRANSLUCENT
    }
    [
        p.extend(flat.x).to_array(),
        u.extend(flat.y).to_array(),
        v.extend(flat.z).to_array(),
        [base.x, base.y, du.x, du.y],
        [dv.x, dv.y, light, material],
        tint.extend(flags as f32).to_array(),
    ]
}

fn tint(state: &State) -> Vec3 {
    tint_rule(state).unwrap_or(Vec3::ONE)
}

// a tint index marks the face, but the block still needs an assigned color
fn tint_rule(state: &State) -> Option<Vec3> {
    let code = match state.id() {
        "redstone_wire" => {
            let p = state.property("power").parse::<u8>().unwrap_or(0).min(15) as f32 / 15.;
            return Some(Vec3::new(
                if p > 0. { p * 0.6 + 0.4 } else { 0.3 },
                (p * p * 0.7 - 0.5).max(0.),
                (p * p * 0.6 - 0.7).max(0.),
            ));
        }
        "spruce_leaves" => 0x619961,
        "birch_leaves" => 0x80a755,
        "lily_pad" => 0x208030,
        "grass_block" | "short_grass" | "tall_grass" | "fern" | "large_fern" | "potted_fern"
        | "pink_petals" | "sugar_cane" | "wildflowers" | "bush" | "firefly_bush" => 0x91bd59,
        "water" | "bubble_column" | "water_cauldron" => 0x3f76e4,
        "vine" | "acacia_leaves" | "dark_oak_leaves" | "mangrove_leaves" | "oak_leaves"
        | "jungle_leaves" => 0x77ab2f,
        "melon_stem" | "pumpkin_stem" => {
            let age = state
                .property("age")
                .parse::<u32>()
                .unwrap_or_default()
                .min(7);
            ((32 * age) << 16) | ((255 - 8 * age) << 8) | (4 * age)
        }
        "attached_melon_stem" | "attached_pumpkin_stem" => 0xe0c71c,
        "leaf_litter" => 0x9e6335,
        "cherry_leaves"
        | "pale_oak_leaves"
        | "orange_poplar_leaves"
        | "red_poplar_leaves"
        | "yellow_poplar_leaves"
        | "bamboo"
        | "bamboo_sapling"
        | "lava_cauldron"
        | "powder_snow_cauldron"
        | "stonecutter" => 0xffffff,
        _ => return None,
    };
    Some(rgb(code))
}

pub(super) fn rgb(code: u32) -> Vec3 {
    Vec3::new(
        ((code >> 16) & 255) as f32,
        ((code >> 8) & 255) as f32,
        (code & 255) as f32,
    ) / 255.
}

pub(super) struct Baker<'a> {
    pub atlas: Atlas<'a>,
    pub faces: Vec<Template>,
    groups: HashMap<String, u16>,
}

impl GameData {
    pub fn bake(&self, volume: &Volume, mut check: impl FnMut() -> Result<()>) -> Result<Models> {
        let mut bake = Baker {
            atlas: Atlas::new(self),
            faces: vec![],
            groups: HashMap::new(),
        };
        let mut states = Vec::with_capacity(volume.palette.len());
        for (i, state) in volume.palette.iter().enumerate() {
            if i % 16 == 0 {
                check()?
            }
            let start = bake.faces.len();
            let shape = bake.block(state).unwrap_or_else(|_| {
                bake.faces.truncate(start);
                bake.placeholder()
            });
            ensure!(
                bake.faces.len() <= MAX_TEMPLATES,
                "Too much model detail. Choose a smaller crop."
            );
            states.push(shape);
        }
        let extras = bake.details(volume, check)?;
        let names = volume
            .palette
            .iter()
            .map(|state| &state.name)
            .chain(volume.decorations.iter().map(|d| &d.kind))
            .map(|name| (name.clone(), self.label(name)))
            .collect();
        Ok(Models {
            names,
            faces: bake.faces,
            states,
            extras,
            pixels: bake.atlas.pixels,
        })
    }
}

impl Baker<'_> {
    fn placeholder(&mut self) -> Shape {
        let start = self.faces.len() as u32;
        for i in 0..6 {
            self.faces.push(template(
                face(Vec3::ZERO, Vec3::ONE, i),
                None,
                [Vec2::Y, Vec2::ONE, Vec2::ZERO],
                Vec3::ONE,
                1.,
                -1.,
                i as u8 + 1,
            ));
        }
        Shape {
            start,
            end: start + 6,
            opaque: 63,
            missing: true,
            ..Default::default()
        }
    }

    fn block(&mut self, state: &State) -> Result<Shape> {
        let mut shape = Shape {
            start: self.faces.len() as u32,
            ..Default::default()
        };
        if !state.air() {
            let id = state.id();
            let connected_ice = self.atlas.data.version().data() >= 5136
                && matches!(id, "ice" | "brittle_ice" | "frosted_ice");
            if id.contains("glass") || id.ends_with("_leaves") || id == "ice" || connected_ice {
                let next = self.groups.len() as u16 + 1;
                let group = if connected_ice { "ice" } else { id };
                shape.join = *self.groups.entry(group.to_owned()).or_insert(next);
            }
            if !matches!(id, "water" | "lava" | "bubble_column") {
                if !self.special(state)? {
                    self.elements(state, &mut shape)?;
                    self.with_block_model(state)?;
                }
                ensure!(self.faces.len() > shape.start as usize, "No model faces");
            }
            if matches!(
                id,
                "water"
                    | "lava"
                    | "bubble_column"
                    | "seagrass"
                    | "tall_seagrass"
                    | "kelp"
                    | "kelp_plant"
            ) || state.property("waterlogged") == "true"
            {
                self.fluid(state, &mut shape)?;
            }
        }
        shape.end = self.faces.len() as u32;
        Ok(shape)
    }

    fn elements(&mut self, state: &State, shape: &mut Shape) -> Result<()> {
        self.parts(state, shape, self.atlas.data.resolve(state)?)
    }

    fn parts(&mut self, state: &State, shape: &mut Shape, parts: Vec<super::Part>) -> Result<()> {
        for part in parts {
            let r = Mat3::from_rotation_z(-(part.z as f32).to_radians())
                * Mat3::from_rotation_y(-(part.y as f32).to_radians())
                * Mat3::from_rotation_x(-(part.x as f32).to_radians());
            for e in part.elements {
                let transform = if let Some(rot) = &e.rotation {
                    Some((Vec3::from(rot.origin), element_axes(rot)?))
                } else {
                    None
                };
                let point = |v: Vec3| {
                    let p = transform.map_or(v, |(origin, axes)| origin + axes * (v - origin));
                    (r * (p - 8.) + 8.) / 16.
                };
                for (i, side) in SIDES.iter().enumerate() {
                    let Some(f) = e.faces.get(*side) else {
                        continue;
                    };
                    let mut sprite = self.atlas.get(&f.texture)?;
                    if f.translucent {
                        sprite.opaque = false;
                        sprite.blend = true;
                    }
                    let [p, u, v] = face(e.from.into(), e.to.into(), i);
                    let quad = [point(p), point(p + u) - point(p), point(p + v) - point(p)];
                    let n = quad[1].cross(quad[2]).normalize_or_zero();
                    if n.length_squared() < 0.5 {
                        continue;
                    }
                    let light = if let Some(dir) = &e.shade_direction_override {
                        let j = SIDES
                            .iter()
                            .position(|name| name == dir)
                            .context("Invalid shade direction")?;
                        shade(NORMALS[j])
                    } else if e.shade == Some(false) {
                        1.
                    } else {
                        shade(n)
                    };
                    let color = if f.tintindex.is_some_and(|n| n >= 0) {
                        tint(state)
                    } else {
                        Vec3::ONE
                    };
                    let coords = texture_coords(
                        f.uv.unwrap_or_else(|| default_uv(e.from, e.to, i)),
                        f.rotation,
                        part.uvlock.then_some((i, r)),
                    );
                    let cull = if let Some(c) = &f.cullface {
                        // Java 1.21 scaffolding calls its four lower rail faces "bottom"
                        let side = if c == "bottom" { "down" } else { c.as_str() };
                        let j = SIDES
                            .iter()
                            .position(|s| *s == side)
                            .context("Invalid cullface")?;
                        let dir = rotated(j, r);
                        if sprite.opaque && e.rotation.is_none() && entire_face(quad, dir) {
                            shape.opaque |= 1 << dir;
                        }
                        dir as u8 + 1
                    } else {
                        0
                    };
                    self.faces
                        .push(template(quad, Some(sprite), coords, color, light, 0., cull));
                }
            }
        }
        Ok(())
    }

    fn fluid(&mut self, state: &State, shape: &mut Shape) -> Result<()> {
        let water = state.id() != "lava";
        shape.liquid = if water { 1 } else { 2 };
        let level = state.property("level").parse::<u8>().unwrap_or(0) % 8;
        shape.level = level;
        let h = (8 - level) as f32 / 9.;
        let sprite = self.atlas.get(if water {
            "block/water_still"
        } else {
            "block/lava_still"
        })?;
        let tint = if water { rgb(0x3f76e4) } else { Vec3::ONE };
        for (i, &normal) in NORMALS.iter().enumerate() {
            let flags = LIQUID | (i as u8 + 1) | if water { TRANSLUCENT } else { 0 };
            self.faces.push(template(
                face(Vec3::ZERO, Vec3::ONE, i),
                Some(sprite),
                [Vec2::Y, Vec2::ONE, Vec2::ZERO],
                tint,
                shade(normal),
                h,
                flags,
            ));
        }
        Ok(())
    }
}

fn entire_face([p, u, v]: [Vec3; 3], dir: usize) -> bool {
    let min = p.min(p + u).min(p + v).min(p + u + v);
    let max = p.max(p + u).max(p + v).max(p + u + v);
    let axis = NORMALS[dir].abs();
    let expected = if dir % 2 == 1 { axis } else { Vec3::ZERO };
    min.abs_diff_eq(expected, 0.0001) && max.abs_diff_eq(expected + Vec3::ONE - axis, 0.0001)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outward_normals_and_occlusion_at_all_orthogonal_rotations() {
        for (i, dir) in NORMALS.iter().enumerate() {
            let [p, u, v] = face(Vec3::ZERO, Vec3::ONE, i);
            assert_eq!(u.cross(v), *dir);
            for angle in [0., 90., 180., 270.] {
                let r = Mat3::from_rotation_y(f32::to_radians(angle))
                    * Mat3::from_rotation_x(std::f32::consts::PI);
                let j = rotated(i, r);
                let origin = r * (p - 0.5) + 0.5;
                assert!(entire_face([origin, r * u, r * v], j));
                assert!(!entire_face([origin, r * u, r * v / 2.], j));
            }
        }
    }

    #[test]
    fn transparent_pixels_and_partial_faces_never_hide_adjacent_solid_blocks() {
        let data = GameData {
            version: blueprint::JavaVersion::V1_21,
            files: Default::default(),
            language: Default::default(),
        };
        let mut atlas = Atlas::new(&data);
        for (a, opaque, blend) in [(255, true, false), (96, false, true), (0, false, false)] {
            let s = atlas
                .add(&super::super::texture::Image {
                    width: 2,
                    height: 1,
                    pixels: vec![15, 30, 115, a, 255, 255, 255, 255],
                })
                .unwrap();
            assert_eq!((s.opaque, s.blend), (opaque, blend));
            let t = template(
                face(Vec3::ZERO, Vec3::ONE, 0),
                Some(s),
                [Vec2::Y, Vec2::ONE, Vec2::ZERO],
                Vec3::ONE,
                1.,
                0.,
                1,
            );
            assert_eq!((t[5][3] as u8) & TRANSLUCENT != 0, blend);
        }
    }
}
