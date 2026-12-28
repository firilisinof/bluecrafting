use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use anyhow::{Context, Result, ensure};
use blueprint::{Decoration, Detail, MAX_TEMPLATES, Shape, State, Volume};
use glam::{Mat3, Vec3};
use serde_json::Value;

use super::{
    Baker, LEATHER, rgb,
    special::{Frame, Paint, board, dye, flag},
};

fn get(d: &Decoration, key: &str) -> Value {
    d.details
        .get(key)
        .and_then(|v| serde_json::from_str(v).ok())
        .unwrap_or_default()
}

fn yes(v: &Value) -> bool {
    v.as_bool()
        .unwrap_or_else(|| v.as_i64().is_some_and(|n| n != 0))
}
fn id(v: &Value) -> &str {
    v.as_str()
        .unwrap_or_default()
        .trim_start_matches("minecraft:")
}

// text components are data, never markup or commands
fn text(v: &Value, out: &mut String) {
    if out.len() >= 256 {
        return;
    }
    if let Some(s) = v.as_str() {
        out.extend(s.chars().take(64))
    } else if let Some(items) = v.as_array() {
        for i in items {
            text(i, out)
        }
    } else if v.is_object() {
        text(&v["text"], out);
        text(&v["translate"], out);
        text(&v["extra"], out);
    }
}

fn dye_color(item: &Value) -> Option<Vec3> {
    let value = &item["components"]["minecraft:dyed_color"];
    value
        .as_u64()
        .or_else(|| value["rgb"].as_u64())
        .map(|n| rgb(n as u32))
}

#[derive(Clone, Copy)]
pub(super) struct Armor {
    base: Paint,
    overlay: Option<Paint>,
}

impl Armor {
    fn draw(
        self,
        at: Frame,
        faces: &mut Vec<blueprint::Template>,
        lo: [f32; 3],
        hi: [f32; 3],
        uv: [f32; 2],
        size: [f32; 3],
    ) {
        at.skin(faces, lo, hi, self.base, uv, size);
        if let Some(trim) = self.overlay {
            at.skin(
                faces,
                lo.map(|v| v - 0.01),
                hi.map(|v| v + 0.01),
                trim,
                uv,
                size,
            );
        }
    }
}

fn pose(poses: &Value, name: &str) -> Mat3 {
    let v = &poses[name];
    let angle = |i: usize| (v[i].as_f64().unwrap_or_default().rem_euclid(360.) as f32).to_radians();
    Mat3::from_rotation_z(-angle(2))
        * Mat3::from_rotation_y(-angle(1))
        * Mat3::from_rotation_x(angle(0))
}

impl Baker<'_> {
    pub(super) fn details(
        &mut self,
        vol: &Volume,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<Vec<Detail>> {
        let mut extras = Vec::new();
        for (i, d) in vol.decorations.iter().enumerate() {
            if i % 16 == 0 {
                check()?
            }
            let start = self.faces.len();
            let state = vol.at(d.anchor).context("Decoration outside crop")?;
            let origin = Vec3::from(std::array::from_fn(|axis| {
                (d.position[axis] - f64::from(vol.bounds.min[axis])) as f32
            }));
            let result = if d.attached() {
                self.attached(state, d)
            } else if d.kind == "minecraft:armor_stand" {
                self.stand(d, origin)
            } else {
                self.wall_art(d, origin)
            };
            let missing = result.is_err();
            if missing && self.faces.len() == start && !d.attached() {
                self.placeholder();
                let offset = (d.anchor.iter().zip(vol.bounds.min)).enumerate();
                for (i, (v, m)) in offset {
                    for f in &mut self.faces[start..] {
                        f[0][i] += (*v - m) as f32
                    }
                }
            }
            ensure!(
                self.faces.len() <= MAX_TEMPLATES,
                "Too much decoration detail. Choose a smaller crop."
            );
            if self.faces.len() != start {
                extras.push(Detail {
                    key: vol.decoration_key(i),
                    anchor: vol.bounds.offset(d.anchor),
                    shape: Shape {
                        start: start as u32,
                        end: self.faces.len() as u32,
                        missing,
                        ..Default::default()
                    },
                })
            }
        }
        Ok(extras)
    }

    fn attached(&mut self, state: &State, d: &Decoration) -> Result<()> {
        if d.kind == "minecraft:decorated_pot" {
            let frame = Frame::block(state);
            let sherds = get(d, "sherds");
            // back, left, right, front. Java records the direction of placement,
            // so the front looks back toward the player
            for (i, angle) in [0., FRAC_PI_2, -FRAC_PI_2, PI].into_iter().enumerate() {
                let Some(pattern) = id(&sherds[i]).strip_suffix("_pottery_sherd") else {
                    continue;
                };
                let Ok(skin) =
                    self.paint(&format!("entity/decorated_pot/{pattern}_pottery_pattern"))
                else {
                    continue;
                };
                frame.at([0.; 3], Mat3::from_rotation_y(angle)).panel(
                    &mut self.faces,
                    [-7., 0., 7.003],
                    [14., 16.],
                    skin.rect([1., 0., 14., 16.]),
                );
            }
            return Ok(());
        }
        if d.kind == "minecraft:banner" {
            let frame = flag(state);
            let patterns = get(d, "patterns");
            for (i, pattern) in patterns
                .as_array()
                .into_iter()
                .flatten()
                .take(32)
                .enumerate()
            {
                let name = id(&pattern["pattern"]);
                let Ok(p) = self.paint(&format!("entity/banner/{name}")) else {
                    continue;
                };
                let cloth = p.rect([1., 1., 20., 40.]).dyed(dye(id(&pattern["color"])));
                let z = 0.025 * (i + 1) as f32;
                frame.panel(
                    &mut self.faces,
                    [-6.67, -26.67, 1. + z],
                    [13.34, 26.67],
                    cloth,
                );
                frame
                    .at([0., 0., 0.6 - z], Mat3::from_rotation_y(PI))
                    .panel(&mut self.faces, [-6.67, -26.67, 0.], [13.34, 26.67], cloth);
            }
            return Ok(());
        }
        let (frame, w, h) = board(state);
        let depth = if state.id().ends_with("_hanging_sign") {
            1.04
        } else {
            0.71
        };
        let texture = self.paint("font/ascii")?;
        for (name, angle) in [("front_text", 0.), ("back_text", PI)] {
            let face = get(d, name);
            let board = frame.at([0.; 3], Mat3::from_rotation_y(angle));
            let glow = yes(&face["has_glowing_text"]);
            let ink = face["color"].as_str().unwrap_or("black");
            let mut glyph = texture.dyed(dye(ink) * if glow { 1. } else { 0.42 });
            glyph.glow = glow;
            for (i, msg) in face["messages"]
                .as_array()
                .into_iter()
                .flatten()
                .take(4)
                .enumerate()
            {
                let mut line = String::new();
                text(msg, &mut line);
                let n = line.chars().count().min(64);
                let scale = (h / 5.).min((w - 0.8) / (0.75 * n.max(1) as f32));
                let y = (1.5 - i as f32) * (h / 4.5) - scale * 0.5;
                for (j, c) in line.chars().take(n).enumerate() {
                    if c.is_whitespace() {
                        continue;
                    }
                    let code = if c.is_ascii_graphic() { c as u32 } else { 63 };
                    let x = (j as f32 - n as f32 / 2.) * scale * 0.75;
                    let g = glyph.rect([(code % 16 * 8) as f32, (code / 16 * 8) as f32, 8., 8.]);
                    board.panel(&mut self.faces, [x, y, depth], [scale, scale], g);
                }
            }
        }
        Ok(())
    }

    fn wall_art(&mut self, d: &Decoration, origin: Vec3) -> Result<()> {
        let painting = d.kind == "minecraft:painting";
        let rot = if painting {
            let yaw = get(d, "facing")
                .as_i64()
                .or_else(|| get(d, "Facing").as_i64())
                .map_or_else(|| d.rotation[0].to_radians(), |f| f as f32 * FRAC_PI_2);
            Mat3::from_rotation_y(-yaw)
        } else {
            match get(d, "Facing").as_i64() {
                Some(0) => Mat3::from_rotation_x(FRAC_PI_2),
                Some(1) => Mat3::from_rotation_x(-FRAC_PI_2),
                Some(2) => Mat3::from_rotation_y(PI),
                Some(3) => Mat3::IDENTITY,
                Some(4) => Mat3::from_rotation_y(-FRAC_PI_2),
                Some(5) => Mat3::from_rotation_y(FRAC_PI_2),
                _ => {
                    Mat3::from_rotation_y(-d.rotation[0].to_radians())
                        * Mat3::from_rotation_x(d.rotation[1].to_radians())
                }
            }
        };
        let frame = Frame::new(origin, rot);
        if painting {
            let v = get(d, "variant");
            let info = if v.is_string() {
                self.atlas
                    .data
                    .json::<Value>(&format!("data/minecraft/painting_variant/{}.json", id(&v)))?
            } else {
                v
            };
            let art = self.paint(&format!("painting/{}", id(&info["asset_id"])))?;
            let back = self.paint("painting/back")?;
            let w = info["width"].as_u64().unwrap_or(1).clamp(1, 16) as f32 * 8.;
            let h = info["height"].as_u64().unwrap_or(1).clamp(1, 16) as f32 * 8.;
            frame.cube(&mut self.faces, [-w, -h, -0.5], [w, h, 0.45], back);
            frame.panel(&mut self.faces, [-w, -h, 0.5], [w * 2., h * 2.], art);
        } else {
            let glow = d.kind == "minecraft:glow_item_frame";
            if !yes(&get(d, "Invisible")) {
                let mut base = self.paint(if glow {
                    "block/glow_item_frame"
                } else {
                    "block/item_frame"
                })?;
                base.glow = glow;
                let wood = self.paint("block/birch_planks")?;
                frame.cube(&mut self.faces, [-5., -5., -0.5], [5., 5., 0.], base);
                for edge in [-6., 5.] {
                    frame.cube(
                        &mut self.faces,
                        [-6., edge, -0.5],
                        [6., edge + 1., 0.5],
                        wood,
                    );
                    frame.cube(
                        &mut self.faces,
                        [edge, -5., -0.5],
                        [edge + 1., 5., 0.5],
                        wood,
                    );
                }
            }
            let angle = get(d, "ItemRotation").as_i64().unwrap_or_default() as f32 * FRAC_PI_4;
            self.item(
                frame.at([0., 0., 0.3], Mat3::from_rotation_z(-angle)),
                &get(d, "Item"),
                glow,
            )?;
        }
        Ok(())
    }

    fn item(&mut self, f: Frame, item: &Value, glow: bool) -> Result<()> {
        let name = id(&item["id"]);
        if name.is_empty() || name == "air" {
            return Ok(());
        }
        let image = self
            .paint(&format!("item/{name}"))
            .or_else(|_| self.paint(&format!("block/{name}")))
            .or_else(|_| self.paint(&format!("block/{name}_side")))
            .or_else(|_| {
                // clocks and compasses use numbered sprites, even when held still
                let data = self.atlas.data;
                let (_, layer) = data.model(&data.inventory_model(name))?;
                let texture = layer.context("No still picture for the displayed item")?;
                self.paint(texture.trim_start_matches("minecraft:"))
            });
        let Ok(image) = image else {
            // special items such as beds and chests have geometry but no flat picture
            return self.display_model(
                f.at([0., 0., 3.], Mat3::from_rotation_y(-0.25) * 7.),
                name,
                glow,
            );
        };
        let (color, overlay) = self.item_colors(name)?;
        let mut draw = |offset: f32, mut paint: Paint| {
            paint.glow = glow;
            f.panel(&mut self.faces, [-4., -4., offset], [8., 8.], paint);
            f.at([0., 0., -0.02 - offset], Mat3::from_rotation_y(PI))
                .panel(&mut self.faces, [-4., -4., 0.], [8., 8.], paint);
        };
        draw(0., image.dyed(dye_color(item).unwrap_or(color)));
        if let Some(trim) = overlay {
            draw(0.02, Paint::new(trim));
        }
        Ok(())
    }

    fn display_model(&mut self, frame: Frame, name: &str, glow: bool) -> Result<()> {
        let state = State {
            name: format!("minecraft:{name}"),
            properties: Default::default(),
        };
        let start = self.faces.len();
        if let Err(why) = self.inventory_item(&state) {
            self.faces.truncate(start);
            return Err(why);
        }
        ensure!(start < self.faces.len(), "Empty item picture");
        for face in &mut self.faces[start..] {
            for (i, xyz) in face[..3].iter_mut().enumerate() {
                let corner = Vec3::from_slice(xyz);
                let point = if i == 0 {
                    frame.origin + frame.axes * (corner - 0.5)
                } else {
                    frame.axes * corner
                };
                xyz[..3].copy_from_slice(&point.to_array());
            }
            if glow {
                face[4][2] = 1.;
            }
        }
        Ok(())
    }

    fn headwear(&mut self, head: Frame, item: &Value) -> Result<()> {
        let name = id(&item["id"]);
        if name.is_empty() || name == "air" {
            return Ok(());
        }
        if name.ends_with("_skull") || name.ends_with("_head") && name != "piston_head" {
            // use the actual head shape at the neck pivot, including snouts and ears
            let state = State {
                name: format!("minecraft:{name}"),
                properties: Default::default(),
            };
            let skull = head.at([0.; 3], Mat3::IDENTITY * 1.1875);
            ensure!(skull.head(self, &state)?, "Unknown head");
            return Ok(());
        }
        if self
            .atlas
            .data
            .files
            .contains_key(&format!("assets/minecraft/blockstates/{name}.json"))
        {
            // the head transform centers a block four pixels above the neck at 5/8 size
            return self.display_model(
                head.at([0., 4., 0.], Mat3::from_rotation_y(PI) * 10.),
                name,
                false,
            );
        }
        self.item(head.at([0., 4., 1.2], Mat3::IDENTITY), item, false)
    }

    fn stand(&mut self, d: &Decoration, origin: Vec3) -> Result<()> {
        let size = if yes(&get(d, "Small")) { 0.5 } else { 1. };
        let base = Frame::new(
            origin,
            Mat3::from_rotation_y(-d.rotation[0].to_radians()) * size,
        );
        let poses = get(d, "Pose");
        let body = base.at([0., 13., 0.], pose(&poses, "Body"));
        let head = body.at([0., 11., 0.], pose(&poses, "Head"));
        let shown = !yes(&get(d, "Invisible"));
        let wood = self.paint("entity/armorstand/wood")?;
        let plank = self.paint("block/oak_planks")?;
        if shown {
            if !yes(&get(d, "NoBasePlate")) {
                let stone = self.paint("block/stone")?;
                base.cube(&mut self.faces, [-6., 0., -6.], [6., 1., 6.], stone);
            }
            for x in [-3., 1.] {
                body.skin(
                    &mut self.faces,
                    [x, 0., -1.],
                    [x + 2., 10., 1.],
                    wood,
                    [16., 0.],
                    [2., 7., 2.],
                );
            }
            body.cube(&mut self.faces, [-4., -1., -1.5], [4., 1., 1.5], plank);
            body.cube(&mut self.faces, [-6., 9., -1.5], [6., 11., 1.5], plank);
            head.cube(&mut self.faces, [-1., 0., -1.], [1., 7., 1.], plank);
        }
        let hands = get(d, "HandItems");
        let armor = get(d, "ArmorItems");
        let mut missing = false;
        for (i, (limb, side)) in [("Right", -1.), ("Left", 1.)].into_iter().enumerate() {
            let arm = body.at([side * 5., 10., 0.], pose(&poses, &format!("{limb}Arm")));
            let leg = base.at([side * 2., 12., 0.], pose(&poses, &format!("{limb}Leg")));
            if shown {
                if yes(&get(d, "ShowArms")) {
                    arm.cube(&mut self.faces, [-1., -11., -1.], [1., 1., 1.], plank)
                }
                leg.cube(&mut self.faces, [-1., -11., -1.], [1., 1., 1.], plank);
            }
            if let Some(hand) = hands.get(i) {
                missing |= self
                    .item(
                        arm.at([0., -9., 2.], Mat3::from_rotation_z(-side * FRAC_PI_4)),
                        hand,
                        false,
                    )
                    .is_err();
            }
            if let Some(p) = self.armor(&armor[0], 1) {
                p.draw(
                    leg,
                    &mut self.faces,
                    [-2.2, -12., -2.2],
                    [2.2, 0., 2.2],
                    [0., 16.],
                    [4., 12., 4.],
                )
            }
            if let Some(p) = self.armor(&armor[1], 2) {
                p.draw(
                    leg,
                    &mut self.faces,
                    [-2.1, -12., -2.1],
                    [2.1, 0., 2.1],
                    [0., 16.],
                    [4., 12., 4.],
                )
            }
            if let Some(p) = self.armor(&armor[2], 1) {
                p.draw(
                    arm,
                    &mut self.faces,
                    [-2.3, -10., -2.3],
                    [2.3, 2., 2.3],
                    [40., 16.],
                    [4., 12., 4.],
                )
            }
        }
        if let Some(p) = self.armor(&armor[2], 1) {
            p.draw(
                body,
                &mut self.faces,
                [-4.5, -1., -2.5],
                [4.5, 11., 2.5],
                [16., 16.],
                [8., 12., 4.],
            )
        }
        if let Some(p) = self.armor(&armor[3], 1) {
            p.draw(
                head,
                &mut self.faces,
                [-4.5, 0., -4.5],
                [4.5, 9., 4.5],
                [0., 0.],
                [8., 8., 8.],
            );
        } else {
            missing |= self.headwear(head, &armor[3]).is_err();
        }
        ensure!(!missing, "A displayed armor stand item has no model");
        Ok(())
    }

    pub(super) fn armor(&mut self, item: &Value, layer: u8) -> Option<Armor> {
        let (material, piece) = id(&item["id"]).split_once('_')?;
        if !matches!(piece, "boots" | "helmet" | "leggings" | "chestplate") {
            return None;
        }
        let equipment = self.atlas.data.version().data() >= 4080;
        let kind = match material {
            "golden" => "gold",
            "turtle" if equipment => "turtle_scute",
            _ => material,
        };
        let name = if equipment {
            let slot = if layer == 2 {
                "humanoid_leggings"
            } else {
                "humanoid"
            };
            format!("entity/equipment/{slot}/{kind}")
        } else {
            format!("models/armor/{kind}_layer_{layer}")
        };
        let tex = self.paint(&name).ok()?;
        let (base, overlay) = if material == "leather" {
            (
                tex.dyed(dye_color(item).unwrap_or_else(|| rgb(LEATHER))),
                self.paint(&format!("{name}_overlay")).ok(),
            )
        } else {
            (tex, None)
        };
        Some(Armor { base, overlay })
    }
}
