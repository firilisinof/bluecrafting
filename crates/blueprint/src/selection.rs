use serde::{Deserialize, Serialize};

use crate::{Bounds, Volume};

// one byte per block or free decoration. attached details share their block's key
const CLASS: u8 = 3;
const OUTSIDE: u8 = 4;
const EXCLUDE: u8 = 8;
const INCLUDE: u8 = 16;
const MANUAL: u8 = EXCLUDE | INCLUDE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Class {
    Unassessed,
    Construction,
    Terrain,
    Uncertain,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectionStatus {
    Running(u8),
    Ready,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection(Vec<u8>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occupied {
    pub bounds: Bounds,
    pub count: u32,
}

impl Selection {
    pub fn new(volume: &Volume) -> Self {
        Self(vec![0; Self::len_for(volume)])
    }

    fn len_for(volume: &Volume) -> usize {
        volume.bounds.volume() as usize + volume.decorations.len()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    pub fn same_footprint(&self, other: &Selection) -> bool {
        self.0.len() == other.0.len()
            && self
                .0
                .iter()
                .zip(&other.0)
                .all(|(a, b)| (a ^ b) & OUTSIDE == 0)
    }

    // manual decisions can be newer than the snapshot used by the native worker
    pub fn apply_suggestions(&mut self, proposal: &Selection) -> Result<bool, &'static str> {
        if !self.same_footprint(proposal) {
            return Err("The footprint changed. Detect terrain again.");
        }
        let mut changed = false;
        for (byte, new) in self.0.iter_mut().zip(&proposal.0) {
            let next = *byte & !CLASS | (new & CLASS);
            changed |= next != *byte;
            *byte = next;
        }
        Ok(changed)
    }

    pub fn clear_suggestions(&mut self) {
        for byte in &mut self.0 {
            *byte &= !CLASS;
        }
    }

    pub fn assessed(&self) -> bool {
        self.0.iter().any(|b| b & CLASS != 0)
    }

    pub fn decode(bytes: Vec<u8>, volume: &Volume) -> Result<Self, &'static str> {
        if bytes.len() != Self::len_for(volume)
            || bytes.iter().any(|b| b & !31 != 0 || b & MANUAL == MANUAL)
            || volume
                .decorations
                .iter()
                .enumerate()
                .any(|(i, d)| d.attached() && bytes[volume.bounds.volume() as usize + i] != 0)
        {
            return Err("Invalid selection data.");
        }
        let selection = Self(bytes);
        volume.try_visit_rows(None, |start, width, row| {
            let slice = &selection.0[start as usize..][..width];
            for (i, &value) in slice.iter().enumerate() {
                if value & MANUAL != 0
                    && volume.palette[row[if row.len() == 1 { 0 } else { i }] as usize].air()
                {
                    return Err("Cannot edit empty space.");
                }
            }
            Ok(())
        })?;
        Ok(selection)
    }

    #[inline]
    fn byte(&self, key: u32) -> u8 {
        self.0.get(key as usize).copied().unwrap_or_default()
    }

    #[inline]
    pub fn included(&self, key: u32) -> bool {
        let v = self.byte(key);
        v & INCLUDE != 0 || (v & (EXCLUDE | OUTSIDE) == 0 && v & CLASS != Class::Terrain as u8)
    }

    pub fn class(&self, key: u32) -> Class {
        match self.byte(key) & CLASS {
            1 => Class::Construction,
            2 => Class::Terrain,
            3 => Class::Uncertain,
            _ => Class::Unassessed,
        }
    }

    pub fn outside(&self, key: u32) -> bool {
        self.byte(key) & OUTSIDE != 0
    }

    pub fn set_suggestion(&mut self, key: u32, class: Class, outside: bool) {
        let v = &mut self.0[key as usize];
        *v = (*v & MANUAL) | class as u8 | if outside { OUTSIDE } else { 0 };
    }

    pub fn decision(&self, key: u32) -> Option<bool> {
        match self.byte(key) & MANUAL {
            EXCLUDE => Some(false),
            INCLUDE => Some(true),
            _ => None,
        }
    }

    pub fn set_override(&mut self, key: u32, decision: Option<bool>) {
        let v = &mut self.0[key as usize];
        *v = (*v & !MANUAL)
            | match decision {
                Some(true) => INCLUDE,
                Some(false) => EXCLUDE,
                None => 0,
            };
    }

    // scan rows once, converting only the two occupied endpoints to coordinates
    pub fn occupied(&self, volume: &Volume) -> Option<Occupied> {
        let mut min = [i32::MAX; 3];
        let mut max = [i32::MIN; 3];
        let mut count = 0;
        let mut extend = |point: [i32; 3]| {
            for i in 0..3 {
                min[i] = min[i].min(point[i]);
                max[i] = max[i].max(point[i]);
            }
        };
        let solid = volume.palette.iter().map(|s| !s.air()).collect::<Vec<_>>();
        volume.visit_rows(|key, width, row| {
            if row.len() == 1 && !solid[row[0] as usize] {
                return;
            }
            let mut first = width;
            let mut last = 0;
            for i in 0..width {
                if solid[row[if row.len() == 1 { 0 } else { i }] as usize]
                    && self.included(key + i as u32)
                {
                    count += 1;
                    first = first.min(i);
                    last = i;
                }
            }
            if first < width {
                extend(volume.bounds.point(key + first as u32));
                extend(volume.bounds.point(key + last as u32));
            }
        });
        for (i, d) in volume.decorations.iter().enumerate() {
            if !d.attached() && self.included(volume.decoration_key(i)) {
                count += 1;
                extend(d.anchor)
            }
        }
        (count > 0).then_some(Occupied {
            bounds: Bounds { min, max },
            count,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub id: String,
    pub token: String,
    pub name: String,
    pub size: [u32; 3],
}

pub const STALE_BUILD: &str = "This build changed or was deleted. Reopen it from the library.";
pub const THUMBNAIL: [u32; 2] = [512, 320];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub saved: Saved,
    pub thumbnail: bool,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveRequest {
    #[serde(default)]
    pub copy: bool,
    pub name: String,
    pub selection: u32,
    pub token: Option<String>,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rename {
    pub name: String,
    pub token: String,
    pub job: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpenBuild {
    pub version: crate::JavaVersion,
    pub job: String,
    pub saved: Saved,
    pub source: String,
}

pub fn title(name: &str) -> Result<&str, &'static str> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 100 || trimmed.chars().any(char::is_control)
    {
        Err("Use a name with 1 to 100 characters on one line.")
    } else {
        Ok(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Decoration, State};

    #[test]
    fn title_counts_characters_after_trimming() {
        let name = "塔é".repeat(50);
        assert_eq!(title(&format!("  {name}  ")), Ok(name.as_str()));
        assert!(title(&format!("{name}a")).is_err());
    }

    #[test]
    fn independent_masks_survive_round_trip_and_clear() {
        let mut s = Selection(vec![0; 2]);
        s.set_suggestion(0, Class::Terrain, false);
        s.set_suggestion(1, Class::Uncertain, true);
        assert!(!s.included(0) && !s.included(1));
        s.set_override(0, Some(true));
        s.set_override(1, Some(true));
        s.set_suggestion(0, Class::Construction, false);
        s.set_suggestion(0, Class::Terrain, false);
        assert!(s.included(0) && s.included(1));
        s.set_override(0, None);
        assert!(!s.included(0));
        s.set_override(1, None);
        assert!(!s.included(1));
        assert_eq!(s.class(1), Class::Uncertain);
    }

    #[test]
    fn dimensions_ignore_empty_edges_and_track_free_decorations() {
        let v = Volume {
            bounds: Bounds {
                min: [0, 0, 0],
                max: [4, 1, 2],
            },
            palette: ["air", "stone"]
                .map(|id| State {
                    name: format!("minecraft:{id}"),
                    properties: Default::default(),
                })
                .to_vec(),
            decorations: vec![Decoration {
                id: "1".into(),
                kind: "minecraft:item_frame".into(),
                anchor: [4, 1, 2],
                position: [4., 1., 2.],
                rotation: [0.; 2],
                details: Default::default(),
            }],
            sections: vec![(0..30).map(|k| u16::from(k == 1 || k == 3)).collect()],
        };
        let mut s = Selection::new(&v);
        assert_eq!(v.nonempty_count(), 3);
        assert_eq!(v.nonempty_count(), s.occupied(&v).unwrap().count);
        assert_eq!(s.occupied(&v).unwrap().bounds.size(), [4, 2, 3]);
        s.set_override(v.decoration_key(0), Some(false));
        assert_eq!(s.occupied(&v).unwrap().bounds.size(), [3, 1, 1]);
        s.set_override(1, Some(false));
        s.set_override(3, Some(false));
        assert!(s.occupied(&v).is_none());
        assert_eq!(Selection::decode(s.bytes().to_vec(), &v).unwrap(), s);
        for bad in [vec![0; 30], vec![24; 31], vec![128; 31], vec![8; 31]] {
            assert!(Selection::decode(bad, &v).is_err())
        }
    }
}
