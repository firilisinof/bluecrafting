// adapted from Misode's Deepslate BlockDefinition and BlockModel, see DEEPSLATE-LICENSE
use std::collections::{BTreeMap, HashSet};

use anyhow::{Context, Result, bail, ensure};
use blueprint::State;
use serde::Deserialize;
use serde_json::Value;

use super::GameData;

#[derive(Clone, Debug, Deserialize)]
pub struct ElementFace {
    pub texture: String,
    #[serde(skip)]
    pub translucent: bool,
    pub uv: Option<[f32; 4]>,
    #[serde(default)]
    pub rotation: i32,
    pub cullface: Option<String>,
    pub tintindex: Option<i32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Rotation {
    pub origin: [f32; 3],
    axis: Option<String>,
    angle: Option<f32>,
    #[serde(default)]
    x: f32,
    #[serde(default)]
    y: f32,
    #[serde(default)]
    z: f32,
    #[serde(default)]
    pub rescale: bool,
}

impl Rotation {
    pub fn angles(&self) -> Option<[f32; 3]> {
        // Java gives a legacy axis and angle precedence over the newer fields
        match (self.axis.as_deref(), self.angle) {
            (Some("x"), Some(n)) => Some([n, 0., 0.]),
            (Some("y"), Some(n)) => Some([0., n, 0.]),
            (Some("z"), Some(n)) => Some([0., 0., n]),
            (None, None) => Some([self.x, self.y, self.z]),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Element {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub rotation: Option<Rotation>,
    pub faces: BTreeMap<String, ElementFace>,
    pub shade: Option<bool>,
    pub shade_direction_override: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Texture {
    Id(String),
    Object {
        sprite: String,
        #[serde(default)]
        force_translucent: bool,
    },
}

impl Texture {
    fn sprite(&self) -> &str {
        match self {
            Self::Id(id) => id,
            Self::Object { sprite, .. } => sprite,
        }
    }

    fn translucent(&self) -> bool {
        matches!(
            self,
            Self::Object {
                force_translucent: true,
                ..
            }
        )
    }
}

#[derive(Debug, Deserialize)]
struct Model {
    parent: Option<String>,
    #[serde(default)]
    textures: BTreeMap<String, Texture>,
    elements: Option<Vec<Element>>,
}

#[derive(Debug, Deserialize)]
pub struct Part {
    pub model: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub z: i32,
    #[serde(default)]
    pub uvlock: bool,
    #[serde(skip)]
    pub elements: Vec<Element>,
}

fn condition(expr: &Value, state: &State) -> bool {
    expr.as_object().is_some_and(|map| {
        map.iter().all(|(key, value)| match key.as_str() {
            "OR" => value
                .as_array()
                .is_some_and(|list| list.iter().any(|e| condition(e, state))),
            "AND" => value
                .as_array()
                .is_some_and(|list| list.iter().all(|e| condition(e, state))),
            _ => value.as_str().is_some_and(|target| {
                let (not, values) = target
                    .strip_prefix('!')
                    .map_or((false, target), |n| (true, n));
                state
                    .properties
                    .get(key)
                    .is_some_and(|v| not != values.split('|').any(|s| s == v))
            }),
        })
    })
}

fn path(s: &str) -> Result<&str> {
    let path = s.strip_prefix("minecraft:").unwrap_or(s);
    ensure!(
        !path.is_empty() && !path.contains([':', '#']) && !path.contains(".."),
        "Not a vanilla resource"
    );
    Ok(path)
}

fn variant(value: &Value) -> Result<Part> {
    // use the first weighted alternative, consistently across revisits and edits
    let first = if let Some(list) = value.as_array() {
        list.first().context("Empty model variant")?
    } else {
        value
    };
    let part: Part = serde_json::from_value(first.clone())?;
    ensure!(
        [part.x, part.y, part.z]
            .iter()
            .all(|v| matches!(v, 0 | 90 | 180 | 270)),
        "Invalid block rotation"
    );
    Ok(part)
}

impl GameData {
    pub fn resolve(&self, state: &State) -> Result<Vec<Part>> {
        let name = path(&state.name)?;
        let definition: Value = self.json(&format!("assets/minecraft/blockstates/{name}.json"))?;
        let mut parts = vec![];
        if let Some(variants) = definition["variants"].as_object() {
            let (_, value) = variants
                .iter()
                .find(|(k, _)| {
                    k.is_empty()
                        || k.split(',').all(|field| {
                            field
                                .split_once('=')
                                .is_some_and(|(prop, v)| state.property(prop) == v)
                        })
                })
                .context("No variant for this block state")?;
            parts.push(variant(value)?)
        } else if let Some(multi) = definition["multipart"].as_array() {
            for case in multi {
                if case.get("when").is_none_or(|expr| condition(expr, state)) {
                    ensure!(parts.len() < 64, "Too many model parts");
                    parts.push(variant(&case["apply"])?);
                }
            }
        }
        ensure!(!parts.is_empty(), "No matching model");
        let mut count = 0;
        for part in &mut parts {
            part.elements = self.elements(&part.model)?;
            count += part.elements.len();
            ensure!(count <= 512, "Too many elements in one block model");
        }
        Ok(parts)
    }

    fn elements(&self, model: &str) -> Result<Vec<Element>> {
        Ok(self.model(model)?.0)
    }

    pub(super) fn model(&self, model: &str) -> Result<(Vec<Element>, Option<String>)> {
        let mut current = Some(model.to_owned());
        let mut visited = HashSet::new();
        let mut textures = BTreeMap::new();
        let mut geometry = None;
        while let Some(name) = current {
            let name = path(&name)?;
            if name.starts_with("builtin/") {
                break;
            }
            ensure!(
                visited.len() < 32 && visited.insert(name.to_owned()),
                "Circular model parent"
            );
            let layer: Model = self.json(&format!("assets/minecraft/models/{name}.json"))?;
            for (key, value) in layer.textures {
                textures.entry(key).or_insert(value);
            }
            if geometry.is_none() {
                geometry = layer.elements;
            }
            current = layer.parent;
        }
        let mut geometry = geometry.unwrap_or_default();
        ensure!(geometry.len() <= 512, "Too many elements");
        for element in &mut geometry {
            ensure!(
                element.faces.len() <= 6
                    && element
                        .from
                        .iter()
                        .chain(&element.to)
                        .all(|v| (-32.0..=48.0).contains(v)),
                "Invalid element bounds"
            );
            if let Some(r) = &element.rotation {
                ensure!(
                    r.angles()
                        .is_some_and(|angles| angles.iter().all(|a| a.is_finite()))
                        && r.origin.iter().all(|p| p.abs() <= 64.),
                    "Invalid model rotation"
                );
            }
            for face in element.faces.values_mut() {
                if face.uv.is_some_and(|uv| uv.iter().any(|n| n.abs() > 256.)) {
                    bail!("Invalid texture coordinates")
                }
                // the 1.21 heavy core uses a bare texture key in place of #all
                let direct = textures.get(&face.texture);
                face.translucent = direct.is_some_and(Texture::translucent);
                let mut reference = direct.map_or(face.texture.as_str(), Texture::sprite);
                let mut depth = 0;
                while let Some(key) = reference.strip_prefix('#') {
                    depth += 1;
                    ensure!(depth <= 32, "Circular texture reference");
                    let target = textures.get(key).context("Missing texture variable")?;
                    face.translucent |= target.translucent();
                    reference = target.sprite();
                }
                face.texture = path(reference)?.to_string();
            }
        }
        Ok((
            geometry,
            textures
                .get("layer0")
                .map(|layer| layer.sprite().to_owned()),
        ))
    }
}
