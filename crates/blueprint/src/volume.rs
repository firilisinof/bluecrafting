use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{Bounds, Decoration, Position, State};

pub const METADATA_LIMIT: usize = 16 * 1024 * 1024;
pub const DECORATION_LIMIT: usize = 65_536;

// each 16³ section is clipped at the crop boundary, singleton runs stay packed
#[derive(Debug, PartialEq)]
pub struct Volume {
    pub bounds: Bounds,
    pub palette: Vec<State>,
    pub decorations: Vec<Decoration>,
    pub sections: Vec<Vec<u16>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum CropStatus {
    Reading(u8),
    Ready,
    Failed(String),
    Cancelled,
}

#[derive(Deserialize)]
struct Header {
    bounds: Bounds,
    palette: Vec<State>,
    decorations: Vec<Decoration>,
}

impl Volume {
    pub fn at(&self, position: Position) -> Option<&State> {
        if !self.bounds.contains(position) {
            return None;
        }
        let slot = self
            .bounds
            .sections()
            .offset(position.map(|n| n.div_euclid(16)));
        let section = &self.sections[slot as usize];
        let index = if section.len() == 1 {
            0
        } else {
            self.bounds.section(slot).offset(position) as usize
        };
        Some(&self.palette[section[index] as usize])
    }

    pub fn decoration_key(&self, index: usize) -> u32 {
        let d = &self.decorations[index];
        if d.attached() {
            self.bounds.offset(d.anchor)
        } else {
            self.bounds.volume() + index as u32
        }
    }

    pub fn anchor(&self, key: u32) -> Option<Position> {
        if key < self.bounds.volume() {
            Some(self.bounds.point(key))
        } else {
            self.decorations
                .get((key - self.bounds.volume()) as usize)
                .map(|d| d.anchor)
        }
    }

    pub fn identifier(&self, key: u32) -> Option<&str> {
        if key < self.bounds.volume() {
            self.at(self.bounds.point(key)).map(|s| s.name.as_str())
        } else {
            self.decorations
                .get((key - self.bounds.volume()) as usize)
                .map(|d| d.kind.as_str())
        }
    }

    pub fn visit_rows(&self, mut row: impl FnMut(u32, usize, &[u16])) {
        let _: Result<(), std::convert::Infallible> = self.try_visit_rows(None, |k, w, r| {
            row(k, w, r);
            Ok(())
        });
    }

    pub fn try_visit_rows<E>(
        &self,
        layer: Option<u32>,
        mut row: impl FnMut(u32, usize, &[u16]) -> Result<(), E>,
    ) -> Result<(), E> {
        if layer.is_some_and(|n| n >= self.bounds.size()[1]) {
            return Ok(());
        }
        let height = layer.map(|n| self.bounds.min[1] + n as i32);
        for (i, cells) in self.sections.iter().enumerate() {
            let b = self.bounds.section(i as u32);
            let start_y = height.unwrap_or(b.min[1]);
            if !(b.min[1]..=b.max[1]).contains(&start_y) {
                continue;
            }
            let [w, _, d] = b.size();
            let width = w as usize;
            let mut j = (start_y.abs_diff(b.min[1]) * w * d) as usize;
            for y in start_y..=height.unwrap_or(b.max[1]) {
                for z in b.min[2]..=b.max[2] {
                    let start = self.bounds.offset([b.min[0], y, z]);
                    row(
                        start,
                        width,
                        if cells.len() == 1 {
                            cells
                        } else {
                            &cells[j..j + width]
                        },
                    )?;
                    j += width;
                }
            }
        }
        Ok(())
    }

    // count the original crop before applying any selection, without expanding uniform sections
    pub fn nonempty_count(&self) -> u32 {
        let solid = self.palette.iter().map(|s| !s.air()).collect::<Vec<_>>();
        let mut count = self.decorations.iter().filter(|d| !d.attached()).count() as u32;
        for (i, section) in self.sections.iter().enumerate() {
            if let [slot] = section.as_slice() {
                if solid[*slot as usize] {
                    count += self.bounds.section(i as u32).volume();
                }
            } else {
                count += section.iter().filter(|&&slot| solid[slot as usize]).count() as u32;
            }
        }
        count
    }

    // transient local working set for random access during meshing, picking and editing
    pub fn expand(&self) -> Vec<u16> {
        let mut out = vec![0; self.bounds.volume() as usize];
        self.visit_rows(|key, width, row| {
            let slice = &mut out[key as usize..][..width];
            match row {
                [0] => {}
                [slot] => slice.fill(*slot),
                _ => slice.copy_from_slice(row),
            }
        });
        out
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        self.bounds.validate()?;
        if self.palette.is_empty()
            || self.palette.len() > 65536
            || self.palette[0].name != "minecraft:air"
            || self.palette.iter().any(|s| s.name.is_empty())
        {
            return Err("Invalid block palette.");
        }
        let mut ids = HashSet::new();
        if self.decorations.len() > DECORATION_LIMIT
            || self.decorations.iter().any(|d| {
                d.id.is_empty()
                    || !ids.insert(&d.id)
                    || !self.bounds.contains(d.anchor)
                    || !d.position.iter().all(|n| n.is_finite())
                    || !d.rotation.iter().all(|n| n.is_finite())
            })
        {
            return Err("Invalid or repeated decoration in this crop.");
        }
        if self.sections.len() != self.bounds.sections().volume() as usize {
            return Err("A section of the crop is missing.");
        }
        for (i, section) in self.sections.iter().enumerate() {
            if (section.len() != 1
                && section.len() != self.bounds.section(i as u32).volume() as usize)
                || section.iter().any(|&v| v as usize >= self.palette.len())
            {
                return Err("A block is missing or has an invalid palette index.");
            }
        }
        Ok(())
    }

    // a bounded JSON header followed by little-endian lengths and palette indices
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        #[derive(Serialize)]
        struct Metadata<'a> {
            bounds: Bounds,
            palette: &'a [State],
            decorations: &'a [Decoration],
        }
        self.validate()?;
        let mut result = vec![0; 4];
        let header = Metadata {
            bounds: self.bounds,
            palette: &self.palette,
            decorations: &self.decorations,
        };
        serde_json::to_writer(&mut result, &header).map_err(|_| "Cannot encode this palette.")?;
        let len = result.len() - 4;
        if len > METADATA_LIMIT {
            return Err("Too many block or decoration details. Choose a smaller crop.");
        }
        result[..4].copy_from_slice(&(len as u32).to_le_bytes());
        result.reserve(self.sections.iter().map(|s| 2 + 2 * s.len()).sum());
        for section in &self.sections {
            result.extend((section.len() as u16).to_le_bytes());
            for index in section {
                result.extend(index.to_le_bytes());
            }
        }
        Ok(result)
    }

    pub fn decode(mut bytes: &[u8]) -> Result<Self, &'static str> {
        const BAD: &str = "The crop is incomplete or unreadable. Try again.";
        let len = u32::from_le_bytes(bytes.split_off(..4).ok_or(BAD)?.try_into().unwrap()) as usize;
        if len > METADATA_LIMIT {
            return Err(BAD);
        }
        let header: Header =
            serde_json::from_slice(bytes.split_off(..len).ok_or(BAD)?).map_err(|_| BAD)?;
        let bounds = header.bounds.validate()?;
        let slots = bounds.sections().volume();
        let mut sections = Vec::with_capacity(slots as usize);
        for slot in 0..slots {
            let len =
                u16::from_le_bytes(bytes.split_off(..2).ok_or(BAD)?.try_into().unwrap()) as usize;
            if len != 1 && len != bounds.section(slot).volume() as usize {
                return Err(BAD);
            }
            let raw = bytes.split_off(..len * 2).ok_or(BAD)?;
            let indices = raw
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_le_bytes)
                .collect();
            sections.push(indices);
        }
        if !bytes.is_empty() {
            return Err(BAD);
        }
        let result = Self {
            bounds,
            palette: header.palette,
            decorations: header.decorations,
            sections,
        };
        result.validate()?;
        Ok(result)
    }
}
