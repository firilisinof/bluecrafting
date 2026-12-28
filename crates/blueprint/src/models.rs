use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

pub const ATLAS_WIDTH: usize = 1024;
pub const MAX_ATLAS_HEIGHT: usize = 4096;
pub const MAX_TEMPLATES: usize = 500_000;
pub const TRANSLUCENT: u8 = 8;
pub const LIQUID: u8 = 16;
pub const SUBMERGED: u32 = 1 << 31;

// base, two edges, UV origin and derivatives, shade and material, tint and face flags
pub type Template = [[f32; 4]; 6];

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Shape {
    pub start: u32,
    pub end: u32,
    pub opaque: u8,
    pub liquid: u8,
    pub level: u8,
    pub join: u16,
    pub missing: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Detail {
    pub shape: Shape,
    pub key: u32,
    pub anchor: u32,
}

#[derive(Default)]
pub struct Models {
    pub names: BTreeMap<String, String>,
    pub faces: Vec<Template>,
    pub states: Vec<Shape>,
    pub extras: Vec<Detail>,
    pub pixels: Vec<u8>,
}

// the body holds one 96-byte template per face, then the RGBA atlas.
// neither amount depends on how many blocks reuse a model in the crop
fn payload_bytes(faces: usize, pixels: usize) -> Option<usize> {
    const LIMIT: usize = MAX_TEMPLATES * size_of::<Template>() + 4 * ATLAS_WIDTH * MAX_ATLAS_HEIGHT;
    let bytes = faces
        .checked_mul(size_of::<Template>())?
        .checked_add(pixels)?;
    (bytes <= LIMIT).then_some(bytes)
}

impl Models {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut bytes = vec![0; 4];
        serde_json::to_writer(
            &mut bytes,
            &(
                &self.states,
                &self.extras,
                self.faces.len(),
                &self.names,
                self.pixels.len(),
            ),
        )
        .map_err(|_| "Cannot encode models.")?;
        const TOO_LARGE: &str = "Too much model detail. Choose a smaller crop.";
        let n = bytes.len() - 4;
        if n > 32 << 20 || self.faces.len() > MAX_TEMPLATES {
            return Err(TOO_LARGE);
        }
        bytes[..4].copy_from_slice(&(n as u32).to_le_bytes());
        bytes.reserve(payload_bytes(self.faces.len(), self.pixels.len()).ok_or(TOO_LARGE)?);
        for v in self.faces.as_flattened().as_flattened() {
            bytes.extend(v.to_le_bytes());
        }
        bytes.extend_from_slice(&self.pixels);
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8], volume: &crate::Volume) -> Result<Self, &'static str> {
        Self::unpack(bytes, volume.palette.len(), Some(volume))
    }

    pub fn icons(bytes: &[u8], count: usize) -> Result<Self, &'static str> {
        Self::unpack(bytes, count, None)
    }

    fn unpack(
        mut bytes: &[u8],
        expected: usize,
        crop: Option<&crate::Volume>,
    ) -> Result<Self, &'static str> {
        const BAD: &str = "The local model data is incomplete. Reopen this preview.";
        let n = u32::from_le_bytes(bytes.split_off(..4).ok_or(BAD)?.try_into().unwrap()) as usize;
        if n > 32 << 20 {
            return Err(BAD);
        }
        let (states, extras, count, names, pixels): (
            Vec<Shape>,
            Vec<Detail>,
            usize,
            BTreeMap<String, String>,
            usize,
        ) = serde_json::from_slice(bytes.split_off(..n).ok_or(BAD)?).map_err(|_| BAD)?;
        let valid = |s: &Shape| s.start <= s.end && s.end as usize <= count && s.level < 8;
        if count > MAX_TEMPLATES
            || pixels == 0
            || !pixels.is_multiple_of(ATLAS_WIDTH * 4)
            || pixels > 4 * ATLAS_WIDTH * MAX_ATLAS_HEIGHT
            || payload_bytes(count, pixels) != Some(bytes.len())
            || states.len() != expected
            || !states.iter().all(valid)
            || !extras.iter().all(|d| valid(&d.shape))
        {
            return Err(BAD);
        }
        if !extras.is_empty() {
            let volume = crop.ok_or(BAD)?;
            if extras.len() > volume.decorations.len() {
                return Err(BAD);
            }
            // the baker can omit details. free entities keep their own selection keys
            // even when an attached detail shares the same anchor
            let mut available = HashMap::with_capacity(volume.decorations.len());
            for (i, detail) in volume.decorations.iter().enumerate() {
                let anchor = volume.bounds.key(detail.anchor).ok_or(BAD)?;
                let key = volume.decoration_key(i);
                *available.entry((key, anchor)).or_insert(0_u32) += 1;
            }
            for d in &extras {
                match available.get_mut(&(d.key, d.anchor)) {
                    Some(count) if *count > 0 => *count -= 1,
                    _ => return Err(BAD),
                }
            }
        }
        let mut faces = vec![[[0.; 4]; 6]; count];
        let raw = bytes
            .split_off(..count * size_of::<Template>())
            .ok_or(BAD)?;
        for (f, b) in faces
            .as_flattened_mut()
            .as_flattened_mut()
            .iter_mut()
            .zip(raw.as_chunks::<4>().0)
        {
            *f = f32::from_le_bytes(*b);
            if !f.is_finite() {
                return Err(BAD);
            }
        }
        Ok(Self {
            names,
            states,
            extras,
            faces,
            pixels: bytes.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bounds, State, Volume};

    #[test]
    fn packet_size_counts_faces_and_atlas_bytes_before_allocation() {
        // six groups of four floats per face, four bytes per pixel
        assert_eq!(payload_bytes(0, 4096), Some(4096));
        assert_eq!(payload_bytes(1, 4096), Some(4192));
        assert_eq!(payload_bytes(500_000, 16_777_216), Some(64_777_216));
        assert_eq!(payload_bytes(500_000, 16_777_217), None);
        assert_eq!(payload_bytes(usize::MAX, 0), None);
        assert_eq!(payload_bytes(1, usize::MAX), None);
    }

    #[test]
    fn bounded_model_transfer_rejects_truncation_and_invalid_indices() {
        let volume = Volume {
            bounds: Bounds::from_corners([0, 0], [0, 0], 0, 0),
            palette: vec![State {
                name: "minecraft:air".into(),
                properties: Default::default(),
            }],
            decorations: vec![],
            sections: vec![vec![0]],
        };
        let mut models = Models {
            states: vec![Shape::default()],
            pixels: vec![255; ATLAS_WIDTH * 4 * 2],
            faces: vec![[[0.; 4]; 6]],
            ..Default::default()
        };
        let data = models.encode().unwrap();
        assert!(Models::decode(&data, &volume).is_ok());
        assert!(Models::icons(&data, 1).is_ok());
        let mut extra_row = data.clone();
        extra_row.resize(data.len() + ATLAS_WIDTH * 4, 255);
        for len in [
            0,
            1,
            3,
            4,
            50,
            data.len() - 1,
            data.len() - ATLAS_WIDTH * 4,
            extra_row.len(),
        ] {
            let bad = &extra_row[..len];
            assert!(Models::decode(bad, &volume).is_err(), "packet length {len}");
            assert!(Models::icons(bad, 1).is_err(), "packet length {len}");
        }
        models.states[0].level = 8;
        assert!(Models::decode(&models.encode().unwrap(), &volume).is_err());
        models.states[0].level = 0;
        models.states[0].end = 2;
        assert!(Models::decode(&models.encode().unwrap(), &volume).is_err());
        models.states[0].end = 1;
        models.faces[0][0][0] = f32::NAN;
        assert!(Models::decode(&models.encode().unwrap(), &volume).is_err());
    }
}
