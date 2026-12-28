use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use blueprint::{Models, Shape, State};
use glam::{Mat3, Vec2, Vec3};
use serde_json::Value;

use super::{Baker, GameData, LEATHER, Sprite, rgb, template, tint};
use crate::assets::{Part, texture::Atlas};

// a still, unused item in an inventory. use the first layer for a composite icon
fn still(model: &Value, depth: u8) -> Option<&str> {
    if depth > 16 {
        return None;
    }
    let kind = model.get("type")?.as_str()?;
    let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
    let next = |node| still(node, depth + 1);
    match kind {
        "model" => model["model"].as_str(),
        "special" => model["base"].as_str(),
        "condition" => next(&model["on_false"]),
        "select" => {
            if matches!(
                model["property"].as_str(),
                Some("display_context" | "minecraft:display_context")
            ) {
                let gui = |value: &Value| matches!(value.as_str(), Some("gui" | "minecraft:gui"));
                if let Some(case) = model["cases"].as_array().and_then(|cases| {
                    cases.iter().find(|case| {
                        let when = &case["when"];
                        gui(when) || when.as_array().is_some_and(|values| values.iter().any(gui))
                    })
                }) {
                    return next(&case["model"]);
                }
            }
            next(&model["fallback"]).or_else(|| next(&model["cases"][0]["model"]))
        }
        "range_dispatch" => {
            next(&model["fallback"]).or_else(|| next(&model["entries"][0]["model"]))
        }
        "composite" => model["models"].as_array()?.iter().find_map(next),
        _ => None,
    }
}

impl GameData {
    pub(in crate::assets) fn inventory_model(&self, id: &str) -> String {
        let file = format!("assets/minecraft/items/{id}.json");
        if let Ok(data) = self.json::<Value>(&file)
            && let Some(model) = still(&data["model"], 0)
        {
            return model.to_string();
        }
        format!("item/{id}")
    }

    pub fn inventory(&self, ids: &[String]) -> Result<Models> {
        ensure!(
            (1..=64).contains(&ids.len()),
            "Request between 1 and 64 item pictures."
        );
        let mut bake = Baker {
            atlas: Atlas::new(self),
            faces: vec![],
            groups: Default::default(),
        };
        let mut states = Vec::with_capacity(ids.len());
        for id in ids {
            ensure!(
                !id.is_empty()
                    && id.len() <= 128
                    && id
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'),
                "Invalid item identifier."
            );
            let state = State {
                name: format!("minecraft:{id}"),
                properties: BTreeMap::new(),
            };
            let start = bake.faces.len();
            let shape = if bake.inventory_item(&state).is_ok() && bake.faces.len() > start {
                Shape {
                    start: start as u32,
                    end: bake.faces.len() as u32,
                    ..Default::default()
                }
            } else {
                bake.faces.truncate(start);
                bake.placeholder()
            };
            states.push(shape);
        }
        Ok(Models {
            faces: bake.faces,
            states,
            pixels: bake.atlas.pixels,
            ..Default::default()
        })
    }
}

impl Baker<'_> {
    // overlays retain their original colors, including on dyed armor in a frame
    pub(super) fn item_colors(&mut self, id: &str) -> Result<(Vec3, Option<Sprite>)> {
        if !id.starts_with("leather_") {
            return Ok((Vec3::ONE, None));
        }
        let overlay = format!("item/{id}_overlay");
        let file = format!("assets/minecraft/textures/{overlay}.png");
        let trim = self
            .atlas
            .data
            .files
            .contains_key(&file)
            .then(|| self.atlas.get(&overlay))
            .transpose()?;
        Ok((rgb(LEATHER), trim))
    }

    pub(super) fn inventory_item(&mut self, state: &State) -> Result<()> {
        let id = state.id();
        let model = self.atlas.data.inventory_model(id);
        let start = self.faces.len();
        let (elements, sprite) = self.atlas.data.model(&model).unwrap_or_default();
        if id == "shield" {
            // the front plate and handle share the plain shield skin
            let wood = self.paint("entity/shield_base_nopattern")?;
            let frame = super::special::Frame::new(Vec3::splat(0.5), Mat3::IDENTITY);
            frame.skin(
                &mut self.faces,
                [-6., -11., 0.],
                [6., 11., 1.],
                wood,
                [0., 0.],
                [12., 22., 1.],
            );
            frame.skin(
                &mut self.faces,
                [-1., -3., -6.],
                [1., 3., 0.],
                wood,
                [26., 0.],
                [2., 6., 6.],
            );
        } else if !elements.is_empty() && !id.ends_with("_bed") {
            let item = Part {
                model,
                x: 0,
                y: 0,
                z: 0,
                uvlock: false,
                elements,
            };
            self.parts(state, &mut Shape::default(), vec![item])?;
        } else if id.ends_with("glass_pane") || id == "iron_bars" || id.ends_with("copper_bars") {
            // without connections the multipart definition only emits the center post
            let mut connected = state.clone();
            for side in ["east", "west", "north", "south"] {
                connected
                    .properties
                    .insert(side.into(), matches!(side, "east" | "west").to_string());
            }
            self.block(&connected)?;
        } else if id == "lever" {
            let mut lever = state.clone();
            lever.properties = BTreeMap::from([
                ("face".into(), "floor".into()),
                ("facing".into(), "south".into()),
                ("powered".into(), "false".into()),
            ]);
            self.block(&lever)?;
        } else if id.ends_with("_bed") {
            let mut bed = state.clone();
            bed.properties.insert("facing".into(), "south".into());
            bed.properties.insert("occupied".into(), "false".into());
            bed.properties.insert("part".into(), "foot".into());
            self.block(&bed)?;
            bed.properties.insert("part".into(), "head".into());
            let head = self.faces.len();
            self.block(&bed)?;
            for face in &mut self.faces[head..] {
                face[0][2] += 1.;
            }
        } else if id.ends_with("_sign") && sprite.is_none() {
            let mut sign = state.clone();
            sign.properties.insert("rotation".into(), "0".into());
            sign.properties.insert("attached".into(), "false".into());
            self.block(&sign)?;
        } else if sprite.is_some() || self.block(state).is_err() || self.faces.len() == start {
            self.faces.truncate(start);
            // generated inventory items carry their own sprite, e.g. kelp without its water
            let texture = sprite
                .as_deref()
                .unwrap_or(&model)
                .trim_start_matches("minecraft:");
            let (color, overlay) = if texture.starts_with("block/") {
                (tint(state), None)
            } else {
                self.item_colors(id)?
            };
            let sprite = self.atlas.get(texture)?;
            let turn =
                Mat3::from_rotation_y(-std::f32::consts::FRAC_PI_4) * Mat3::from_rotation_x(-0.54);
            let u = turn * Vec3::X * 1.5;
            let v = turn * Vec3::Y * 1.5;
            let origin = Vec3::splat(0.5) - (u + v) * 0.5;
            let mut draw = |z, layer, tint| {
                self.faces.push(template(
                    [origin + turn * Vec3::Z * z, u, v],
                    Some(layer),
                    [Vec2::Y, Vec2::ONE, Vec2::ZERO],
                    tint,
                    1.,
                    0.,
                    0,
                ));
            };
            draw(0., sprite, color);
            if let Some(trim) = overlay {
                draw(0.001, trim, Vec3::ONE);
            }
            return Ok(());
        }
        if !matches!(id, "water" | "lava") {
            let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for face in &self.faces[start..] {
                let [p, u, v] = [0, 1, 2].map(|i| Vec3::from_slice(&face[i]));
                for corner in [p, p + u, p + v, p + u + v] {
                    lo = lo.min(corner);
                    hi = hi.max(corner);
                }
            }
            let scale = 1. / (hi - lo).max_element().max(0.45);
            // the hanging flower faces down, with transparent margins on each petal
            let transform = if id == "spore_blossom" {
                Mat3::from_rotation_x(std::f32::consts::PI) * (scale * 1.5)
            } else if id == "shield" {
                Mat3::from_rotation_y(-0.56) * Mat3::from_rotation_x(-0.42) * (scale * 1.36)
            } else if id == "dragon_head" {
                Mat3::from_rotation_y(-0.31) * Mat3::from_rotation_x(-0.30) * (scale * 1.48)
            } else if id.ends_with("_banner") {
                Mat3::from_rotation_y(-0.54) * Mat3::from_rotation_x(-0.31) * (scale * 1.35)
            } else {
                Mat3::IDENTITY * scale
            };
            for face in &mut self.faces[start..] {
                let origin = transform * (Vec3::from_slice(&face[0]) - (lo + hi) * 0.5) + 0.5;
                face[0][..3].copy_from_slice(&origin.to_array());
                for edge in &mut face[1..3] {
                    let v = transform * Vec3::from_slice(edge);
                    edge[..3].copy_from_slice(&v.to_array());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn gui_case_takes_priority_over_the_held_item() {
        let held = json!({"type":"special","base":"item/held"});
        for when in [json!("gui"), json!(["fixed", "gui", "ground"])] {
            let mut select = json!({"type":"minecraft:select","property":"minecraft:display_context",
                "cases":[{"when":"firstperson_righthand","model":held},
                         {"when":when,"model":{"type":"model","model":"item/inventory"}}],
                "fallback":held});
            assert_eq!(still(&select, 0), Some("item/inventory"));
            select["cases"][1]["when"] = json!("fixed");
            assert_eq!(still(&select, 0), Some("item/held"));
            select["cases"][1]["when"] = json!("gui");
            select["property"] = json!("minecraft:context_dimension");
            assert_eq!(still(&select, 0), Some("item/held"));
        }
    }

    #[test]
    fn use_the_idle_branch_of_item_definitions() {
        let oak = json!({"type":"minecraft:model","model":"minecraft:block/oak_planks"});
        for model in [
            oak.clone(),
            json!({"type":"minecraft:select","cases":[],"fallback":oak}),
            json!({"type":"minecraft:condition","on_false":oak,"on_true":{"type":"minecraft:empty"}}),
            json!({"type":"range_dispatch","entries":[{"model":oak}]}),
            json!({"type":"composite","models":[{"type":"empty"},oak]}),
        ] {
            assert_eq!(still(&model, 0), Some("minecraft:block/oak_planks"));
        }
        assert_eq!(
            still(&json!({"type":"minecraft:special","base":"item/bed"}), 0),
            Some("item/bed")
        );
        assert!(still(&oak, 17).is_none());
    }
}
