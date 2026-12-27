// models whose geometry Java normally supplies outside its block model files
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use anyhow::Result;
use blueprint::{State, Template};
use glam::{Mat3, Vec2, Vec3};

use super::{Baker, Sprite, face, rgb, shade, template};

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub origin: Vec3,
    pub axes: Mat3,
}

impl Frame {
    // coordinates in model pixels, relative to the center of the bottom of a block
    pub fn new(origin: Vec3, rotation: Mat3) -> Self {
        Self {
            origin,
            axes: rotation * (1. / 16.),
        }
    }

    pub fn block(state: &State) -> Self {
        let angle = match state.property("facing") {
            "north" => PI,
            "east" => FRAC_PI_2,
            "west" => -FRAC_PI_2,
            "south" => 0.,
            _ => -(state.property("rotation").parse::<u8>().unwrap_or(0) as f32) * TAU / 16.,
        };
        Self::new(Vec3::new(0.5, 0., 0.5), Mat3::from_rotation_y(angle))
    }

    pub fn at(self, offset: [f32; 3], r: Mat3) -> Self {
        Self {
            origin: self.origin + self.axes * Vec3::from(offset),
            axes: self.axes * r,
        }
    }

    pub fn panel(self, faces: &mut Vec<Template>, from: [f32; 3], size: [f32; 2], paint: Paint) {
        let [w, h] = size;
        self.quad(faces, [Vec3::from(from), Vec3::X * w, Vec3::Y * h], paint)
    }

    pub fn cube(self, faces: &mut Vec<Template>, lo: [f32; 3], hi: [f32; 3], paint: Paint) {
        for dir in 0..6 {
            self.quad(faces, face(lo.into(), hi.into(), dir), paint);
        }
    }

    // unwrap a box from an entity skin, including its lid, back and sides
    pub fn skin(
        self,
        faces: &mut Vec<Template>,
        lo: [f32; 3],
        hi: [f32; 3],
        paint: Paint,
        uv: [f32; 2],
        dimensions: [f32; 3],
    ) {
        let [x, y] = uv;
        let [w, h, d] = dimensions;
        for (dir, rect) in [
            [x, y + d, d, h],
            [x + w + d, y + d, d, h],
            [x + w + d, y, w, d],
            [x + d, y, w, d],
            [x + w + 2. * d, y + d, w, h],
            [x + d, y + d, w, h],
        ]
        .into_iter()
        .enumerate()
        {
            self.quad(faces, face(lo.into(), hi.into(), dir), paint.rect(rect));
        }
    }

    fn quad(self, faces: &mut Vec<Template>, [p, u, v]: [Vec3; 3], paint: Paint) {
        let xyz = [self.origin + self.axes * p, self.axes * u, self.axes * v];
        let normal = xyz[1].cross(xyz[2]).normalize_or_zero();
        let texture = paint.texture;
        faces.push(template(
            xyz,
            texture,
            [Vec2::Y, Vec2::ONE, Vec2::ZERO],
            paint.tint,
            if paint.glow { 1. } else { shade(normal) },
            if texture.is_some() { 0. } else { -2. },
            0,
        ));
    }
}

#[derive(Clone, Copy)]
pub(super) struct Paint {
    texture: Option<Sprite>,
    tint: Vec3,
    pub glow: bool,
}

impl Paint {
    pub fn new(s: Sprite) -> Self {
        Self {
            texture: Some(s),
            tint: Vec3::ONE,
            glow: false,
        }
    }
    pub fn solid(color: u32) -> Self {
        Self {
            texture: None,
            tint: rgb(color),
            glow: false,
        }
    }
    pub fn dyed(mut self, color: Vec3) -> Self {
        self.tint = color;
        self
    }
    pub fn rect(mut self, [x, y, w, h]: [f32; 4]) -> Self {
        if let Some(texture) = &mut self.texture {
            texture.origin += Vec2::new(x, y);
            texture.size = Vec2::new(w, h);
        }
        self
    }
}

pub(super) fn dye(name: &str) -> Vec3 {
    rgb(match name {
        "orange" => 0xf9801d,
        "magenta" => 0xc74ebd,
        "light_blue" => 0x3ab3da,
        "yellow" => 0xfed83d,
        "lime" => 0x80c71f,
        "pink" => 0xf38baa,
        "gray" => 0x474f52,
        "light_gray" => 0x9d9d97,
        "cyan" => 0x169c9c,
        "purple" => 0x8932b8,
        "blue" => 0x3c44aa,
        "brown" => 0x835432,
        "green" => 0x5e7c16,
        "red" => 0xb02e26,
        "black" => 0x1d1d21,
        _ => 0xf9fffe,
    })
}

pub(super) fn board(state: &State) -> (Frame, f32, f32) {
    let frame = Frame::block(state);
    let id = state.id();
    let (y, z, w, h) = if id.ends_with("_hanging_sign") {
        (5., 0., 14., 10.)
    } else if id.ends_with("_wall_sign") {
        (7.5, -7., 16., 8.)
    } else {
        (13.5, 0., 16., 8.)
    };
    (frame.at([0., y, z], Mat3::IDENTITY), w, h)
}

pub(super) fn flag(state: &State) -> Frame {
    Frame::block(state).at(
        if state.id().contains("_wall_") {
            [0., 13., -6.]
        } else {
            [0., 28., 0.]
        },
        Mat3::IDENTITY,
    )
}

impl Baker<'_> {
    pub(super) fn paint(&mut self, name: &str) -> Result<Paint> {
        self.atlas.get(name).map(Paint::new)
    }

    pub(super) fn special(&mut self, state: &State) -> Result<bool> {
        let id = state.id();
        let frame = Frame::block(state);
        let wall = id.contains("_wall_");
        if let Some(prefix) = id.strip_suffix("_sign") {
            let (sign, w, h) = board(state);
            let hanging = prefix.ends_with("_hanging");
            let wood = prefix
                .trim_end_matches("_hanging")
                .trim_end_matches("_wall");
            let texture = self.paint(&format!(
                "entity/signs/{}{wood}",
                if hanging { "hanging/" } else { "" }
            ))?;
            let skin = if hanging {
                [14., 10., 2.]
            } else {
                [24., 12., 2.]
            };
            sign.skin(
                &mut self.faces,
                [-w / 2., -h / 2., -0.7],
                [w / 2., h / 2., 0.7],
                texture,
                if hanging { [0., 12.] } else { [0., 0.] },
                skin,
            );
            if hanging {
                let iron = self.paint("block/iron_block")?;
                for x in [-5., 5.] {
                    frame.cube(
                        &mut self.faces,
                        [x - 0.45, 10., -0.45],
                        [x + 0.45, 16., 0.45],
                        iron,
                    );
                }
                if wall {
                    let plank = self.paint(&format!("block/{wood}_planks"))?;
                    frame.cube(&mut self.faces, [-8., 14., -2.], [8., 16., 2.], plank);
                }
            } else if !wall {
                frame.skin(
                    &mut self.faces,
                    [-0.7, 0., -0.7],
                    [0.7, 10., 0.7],
                    texture,
                    [0., 14.],
                    [2., 14., 2.],
                );
            }
        } else if let Some(prefix) = id.strip_suffix("_banner") {
            let color = dye(prefix.trim_end_matches("_wall"));
            let cloth = self
                .paint("entity/banner/base")?
                .dyed(color)
                .rect([1., 1., 20., 40.]);
            let pole = self.paint("block/oak_planks")?;
            if !wall {
                frame.cube(&mut self.faces, [-0.68, 0., -0.68], [0.68, 28., 0.68], pole)
            }
            let f = flag(state);
            f.cube(&mut self.faces, [-6.7, -0.5, -0.6], [6.7, 0.8, 0.6], pole);
            f.cube(&mut self.faces, [-6.67, -26.67, 0.6], [6.67, 0., 1.], cloth);
        } else if id.ends_with("_skull") || id.ends_with("_head") && id != "piston_head" {
            let skin = match id
                .trim_end_matches("_skull")
                .trim_end_matches("_head")
                .trim_end_matches("_wall")
            {
                "skeleton" => "skeleton/skeleton",
                "wither_skeleton" => "skeleton/wither_skeleton",
                "zombie" => "zombie/zombie",
                "creeper" => "creeper/creeper",
                "player" => "player/wide/steve",
                "piglin" => "piglin/piglin",
                "dragon" => "enderdragon/dragon",
                _ => return Ok(false),
            };
            let texture = self.paint(&format!("entity/{skin}"))?;
            let f = if wall {
                frame.at([0., 4., -4.], Mat3::IDENTITY)
            } else {
                frame
            };
            f.skin(
                &mut self.faces,
                [-4., 0., -4.],
                [4., 8., 4.],
                texture,
                [0., 0.],
                [8., 8., 8.],
            );
        } else if matches!(id, "chest" | "ender_chest" | "trapped_chest") {
            let base = match id {
                "ender_chest" => "ender",
                "trapped_chest" => "trapped",
                _ => "normal",
            };
            let (lo, hi, suffix) = match state.property("type") {
                "left" => (-7., 8., "_left"),
                "right" => (-8., 7., "_right"),
                _ => (-7., 7., ""),
            };
            let tex = self.paint(&format!("entity/chest/{base}{suffix}"))?;
            frame.skin(
                &mut self.faces,
                [lo, 0., -7.],
                [hi, 10., 7.],
                tex,
                [0., 19.],
                [hi - lo, 10., 14.],
            );
            frame.skin(
                &mut self.faces,
                [lo, 10., -7.],
                [hi, 14., 7.],
                tex,
                [0., 0.],
                [hi - lo, 5., 14.],
            );
            let x = match suffix {
                "_left" => 7.,
                "_right" => -7.,
                _ => 0.,
            };
            frame.skin(
                &mut self.faces,
                [x - 1., 7., 7.],
                [x + 1., 11., 8.],
                tex,
                [0., 0.],
                [2., 4., 1.],
            );
        } else if let Some(color) = id.strip_suffix("_bed") {
            let tex = self.paint(&format!("entity/bed/{color}"))?;
            let head = state.property("part") == "head";
            let y = if head { 6. } else { 28. };
            frame.cube(
                &mut self.faces,
                [-8., 3., -8.],
                [8., 9., 8.],
                tex.rect([6., y, 16., 16.]),
            );
            let leg = tex.rect([53., 4., 3., 3.]);
            let z = if head { 5. } else { -8. };
            for x in [-8., 5.] {
                frame.cube(&mut self.faces, [x, 0., z], [x + 3., 3., z + 3.], leg)
            }
        } else if let Some(prefix) = id.strip_suffix("shulker_box") {
            let name = if prefix.is_empty() {
                "shulker".to_owned()
            } else {
                format!("shulker_{}", prefix.trim_end_matches('_'))
            };
            let tex = self.paint(&format!("entity/shulker/{name}"))?;
            let r = match state.property("facing") {
                "down" => Mat3::from_rotation_x(PI),
                "north" | "south" | "east" | "west" => Mat3::from_rotation_x(FRAC_PI_2),
                _ => Mat3::IDENTITY,
            };
            let f = frame.at([0., 8., 0.], r);
            f.skin(
                &mut self.faces,
                [-8., -8., -8.],
                [8., 0., 8.],
                tex,
                [0., 28.],
                [16., 8., 16.],
            );
            // the lid overlaps the base, offset its skirt to avoid coplanar faces
            f.skin(
                &mut self.faces,
                [-8.01, -4., -8.01],
                [8.01, 8., 8.01],
                tex,
                [0., 0.],
                [16., 12., 16.],
            );
        } else if id == "decorated_pot" {
            let side = self.paint("entity/decorated_pot/decorated_pot_side")?;
            let top = self.paint("block/terracotta")?;
            frame.cube(&mut self.faces, [-7., 0., -7.], [7., 13., 7.], side);
            frame.cube(&mut self.faces, [-3., 13., -3.], [3., 15., 3.], top);
            frame.cube(&mut self.faces, [-4., 15., -4.], [4., 16., 4.], top);
            frame.cube(
                &mut self.faces,
                [-3., 15.95, -3.],
                [3., 16.01, 3.],
                Paint::solid(0x30190f),
            );
        } else if id == "conduit" {
            let tex = self.paint("entity/conduit/base")?;
            frame.skin(
                &mut self.faces,
                [-3., 5., -3.],
                [3., 11., 3.],
                tex,
                [0., 0.],
                [6., 6., 6.],
            );
        } else if matches!(id, "barrier" | "structure_void" | "light") {
            let tex = self.paint(if id == "light" {
                "item/light_15"
            } else if id == "barrier" {
                "item/barrier"
            } else {
                "item/structure_void"
            })?;
            for i in 0..4 {
                frame
                    .at([0.; 3], Mat3::from_rotation_y(i as f32 * FRAC_PI_2))
                    .panel(&mut self.faces, [-6., 2., 0.], [12., 12.], tex)
            }
        } else if matches!(id, "end_portal" | "end_gateway") {
            let tex = self.paint("entity/end_portal")?;
            let h = if id == "end_portal" { 12. } else { 16. };
            frame.cube(&mut self.faces, [-8., 0., -8.], [8., h, 8.], tex);
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
