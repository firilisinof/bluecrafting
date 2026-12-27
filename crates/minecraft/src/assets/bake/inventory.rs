use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use blueprint::{Models, Shape, State};
use glam::{Mat3, Vec2, Vec3};

use super::{Baker, GameData, template};
use crate::assets::{Part, texture::Atlas};

impl GameData {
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
    fn inventory_item(&mut self, state: &State) -> Result<()> {
        let id = state.id();
        let model = format!("item/{id}");
        let start = self.faces.len();
        let (elements, sprite) = self.atlas.data.model(&model).unwrap_or_default();
        if !elements.is_empty() {
            let item = Part {
                model,
                x: 0,
                y: 0,
                uvlock: false,
                elements,
            };
            self.parts(state, &mut Shape::default(), vec![item])?;
        } else if self.block(state).is_err() || self.faces.len() == start {
            self.faces.truncate(start);
            // generated items such as diamonds use the client's inventory sprite
            let texture = sprite
                .as_deref()
                .unwrap_or(&model)
                .trim_start_matches("minecraft:");
            let sprite = self.atlas.get(texture)?;
            let turn =
                Mat3::from_rotation_y(-std::f32::consts::FRAC_PI_4) * Mat3::from_rotation_x(-0.54);
            let u = turn * Vec3::X * 1.5;
            let v = turn * Vec3::Y * 1.5;
            self.faces.push(template(
                [Vec3::splat(0.5) - (u + v) * 0.5, u, v],
                Some(sprite),
                [Vec2::Y, Vec2::ONE, Vec2::ZERO],
                Vec3::ONE,
                1.,
                0.,
                0,
            ));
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
            for face in &mut self.faces[start..] {
                let origin = (Vec3::from_slice(&face[0]) - (lo + hi) * 0.5) * scale + 0.5;
                face[0][..3].copy_from_slice(&origin.to_array());
                for edge in &mut face[1..3] {
                    for c in &mut edge[..3] {
                        *c *= scale
                    }
                }
            }
        }
        Ok(())
    }
}
