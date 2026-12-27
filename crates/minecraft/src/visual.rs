use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result, ensure};
use blueprint::Decoration;
use fastnbt::Value;
use serde_json::Value as Json;

type Tags = HashMap<String, Value>;

fn vec_of<const N: usize>(data: &Tags, key: &str) -> Result<[f64; N]> {
    let Some(Value::List(list)) = data.get(key) else {
        anyhow::bail!("missing decoration {key}")
    };
    ensure!(list.len() == N, "expected {N} values in {key}");
    let mut out = [0.; N];
    for (n, v) in out.iter_mut().zip(list) {
        *n = v
            .as_f64()
            .filter(|x| x.is_finite())
            .context("invalid decoration coordinate")?;
    }
    Ok(out)
}

fn coords(data: &Tags, keys: [&str; 3]) -> Result<[i32; 3]> {
    let mut out = [0; 3];
    for (n, k) in out.iter_mut().zip(keys) {
        *n = i32::try_from(
            data.get(k)
                .and_then(Value::as_i64)
                .with_context(|| format!("missing decoration {k}"))?,
        )?;
    }
    Ok(out)
}

fn visual_only(v: &mut Json) {
    match v {
        Json::Array(list) => list.iter_mut().for_each(visual_only),
        Json::Object(map) => {
            map.retain(|key, _| {
                matches!(
                    key.as_str(),
                    "color"
                        | "has_glowing_text"
                        | "messages"
                        | "filtered_messages"
                        | "pattern"
                        | "id"
                        | "count"
                        | "components"
                        | "minecraft:dyed_color"
                        | "minecraft:trim"
                        | "material"
                        | "rgb"
                        | "minecraft:base_color"
                        | "minecraft:banner_patterns"
                        | "minecraft:custom_model_data"
                        | "minecraft:map_id"
                        | "minecraft:damage"
                        | "Head"
                        | "Body"
                        | "LeftArm"
                        | "RightArm"
                        | "LeftLeg"
                        | "RightLeg"
                        | "text"
                        | "extra"
                        | "translate"
                        | "with"
                        | "bold"
                        | "italic"
                        | "underlined"
                        | "strikethrough"
                        | "obfuscated"
                        | "font"
                        | "asset_id"
                        | "width"
                        | "height"
                )
            });
            map.values_mut().for_each(visual_only);
        }
        _ => {}
    }
}

fn details(data: &Tags, keys: &[&str]) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for &key in keys {
        if let Some(value) = data.get(key) {
            let mut json = serde_json::to_value(value)?;
            visual_only(&mut json);
            if matches!(key, "front_text" | "back_text") {
                for name in ["messages", "filtered_messages"] {
                    if let Some(lines) = json.get_mut(name).and_then(Json::as_array_mut) {
                        for line in lines {
                            if let Some(Ok(mut component)) =
                                line.as_str().map(serde_json::from_str::<Json>)
                            {
                                visual_only(&mut component);
                                *line = component;
                            }
                        }
                    }
                }
            }
            out.insert(key.to_owned(), json.to_string());
        }
    }
    Ok(out)
}

pub fn attached(data: &Tags) -> Result<Option<Decoration>> {
    let Some(kind) = data.get("id").and_then(Value::as_str) else {
        return Ok(None);
    };
    let keys: &[&str] = match kind {
        "minecraft:sign" | "minecraft:hanging_sign" => &["front_text", "back_text", "is_waxed"],
        "minecraft:banner" => &["patterns"],
        "minecraft:decorated_pot" => {
            let Some(Value::List(parts)) = data.get("sherds") else {
                return Ok(None);
            };
            if parts.len() > 4
                || parts
                    .iter()
                    .any(|p| p.as_str().is_none_or(|s| s.len() > 128))
            {
                return Ok(None);
            }
            &["sherds"]
        }
        _ => return Ok(None),
    };
    let anchor = coords(data, ["x", "y", "z"])?;
    Ok(Some(Decoration {
        id: format!("{kind}:{anchor:?}"),
        kind: kind.into(),
        position: anchor.map(f64::from),
        anchor,
        rotation: [0.; 2],
        details: details(data, keys)?,
    }))
}

pub fn entity(data: &Tags) -> Result<Option<Decoration>> {
    let Some(kind) = data.get("id").and_then(Value::as_str) else {
        return Ok(None);
    };
    let keys: &[&str] = match kind {
        "minecraft:painting" => &["variant", "facing", "Facing"],
        "minecraft:item_frame" | "minecraft:glow_item_frame" => {
            &["Facing", "Item", "ItemRotation", "Invisible", "Fixed"]
        }
        "minecraft:armor_stand" => &[
            "ArmorItems",
            "HandItems",
            "Pose",
            "Small",
            "ShowArms",
            "NoBasePlate",
            "Invisible",
            "Marker",
        ],
        _ => return Ok(None),
    };
    let Some(Value::IntArray(uuid)) = data.get("UUID") else {
        anyhow::bail!("missing {kind} UUID")
    };
    ensure!(uuid.len() == 4, "invalid {kind} UUID");
    let position = vec_of(data, "Pos")?;
    let anchor = if data.contains_key("TileX") {
        coords(data, ["TileX", "TileY", "TileZ"])?
    } else {
        position.map(|x| x.floor() as i32)
    };
    Ok(Some(Decoration {
        id: format!("{:?}", &uuid[..]),
        kind: kind.into(),
        position,
        anchor,
        rotation: vec_of::<2>(data, "Rotation")?.map(|v| v as f32),
        details: details(data, keys)?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fastnbt::nbt;

    #[test]
    fn pots_preserve_the_face_order_without_storing_their_contents() -> Result<()> {
        let Value::Compound(mut data) = nbt!({
            "id":"minecraft:decorated_pot", "x":-4, "y":1, "z":2,
            "sherds":["minecraft:brick","minecraft:archer_pottery_sherd","minecraft:brick","minecraft:heart_pottery_sherd"],
            "item":{"id":"minecraft:diamond","count":42}
        }) else {
            unreachable!()
        };
        let pot = attached(&data)?.unwrap();
        assert!(pot.attached());
        assert_eq!(pot.anchor, [-4, 1, 2]);
        assert_eq!(pot.details.len(), 1);
        let sides: Vec<String> = serde_json::from_str(&pot.details["sherds"])?;
        assert_eq!(sides[1], "minecraft:archer_pottery_sherd");
        assert_eq!(sides[3], "minecraft:heart_pottery_sherd");
        data.insert("sherds".into(), Value::List(vec![Value::Int(1)]));
        assert!(attached(&data)?.is_none());
        Ok(())
    }
}
