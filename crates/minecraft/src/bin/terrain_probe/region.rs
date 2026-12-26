use std::collections::BTreeMap;
use std::io::{Read, Seek};

use fastanvil::{Region, bits_per_block, expand_generic_1_16};
use fastnbt::LongArray;
use serde::Deserialize;

use super::Result;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct State {
    pub name: String,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Chunk {
    #[serde(rename = "DataVersion")]
    version: i32,
    sections: Vec<StoredSection>,
}

#[derive(Deserialize)]
struct StoredSection {
    #[serde(rename = "Y")]
    y: i8,
    block_states: Option<Blocks>,
}

#[derive(Deserialize)]
struct Blocks {
    palette: Vec<State>,
    data: Option<LongArray>,
}

// this probe targets one section of the scratch region, without accepting external saves
pub fn read_section(stream: impl Read + Seek, y: i8) -> Result<Section> {
    let mut region = Region::from_stream(stream)?;
    let bytes = region.read_chunk(0, 0)?.ok_or("missing chunk (0, 0)")?;
    let chunk: Chunk = fastnbt::from_bytes(&bytes)?;
    if chunk.version != 3953 {
        return Err(format!("expected Java 1.21 DataVersion 3953, got {}", chunk.version).into());
    }
    let blocks = chunk
        .sections
        .into_iter()
        .find(|section| section.y == y)
        .and_then(|section| section.block_states)
        .ok_or_else(|| format!("missing block states in section {y} of chunk (0, 0)"))?;
    Ok(Section {
        indices: blocks.unpack()?,
        palette: blocks.palette,
        bottom: i32::from(y) * 16,
    })
}

impl Blocks {
    fn unpack(&self) -> Result<Vec<u16>> {
        let n = self.palette.len();
        if !(1..=4096).contains(&n) {
            return Err(format!("invalid palette size {n}, expected 1 to 4096").into());
        }
        let Some(data) = &self.data else {
            if n == 1 {
                return Ok(vec![0; 4096]);
            }
            return Err(format!("missing packed indices for {n} states").into());
        };
        let bits = bits_per_block(n);
        let expected = 4096_usize.div_ceil(64 / bits);
        if data.len() != expected {
            return Err(format!("expected {expected} packed words, got {}", data.len()).into());
        }
        let mut indices = expand_generic_1_16(data, bits);
        indices.truncate(4096);
        if let Some(bad) = indices.iter().find(|&&i| usize::from(i) >= n) {
            return Err(format!("palette index {bad} outside 0..{n}").into());
        }
        Ok(indices)
    }
}

pub struct Section {
    pub bottom: i32,
    palette: Vec<State>,
    indices: Vec<u16>,
}

impl Section {
    pub fn at(&self, x: i32, y: i32, z: i32) -> Option<&State> {
        let y = y - self.bottom;
        if [x, y, z].iter().any(|i| !(0..16).contains(i)) {
            return None;
        }
        let index = self.indices[(256 * y + 16 * z + x) as usize];
        Some(&self.palette[usize::from(index)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(count: usize, words: Option<Vec<i64>>) -> Blocks {
        let palette = (0..count)
            .map(|n| State {
                name: format!("test:block_{n}"),
                properties: BTreeMap::new(),
            })
            .collect();
        Blocks {
            palette,
            data: words.map(LongArray::new),
        }
    }

    #[test]
    fn one_state_needs_no_data() {
        assert_eq!(blocks(1, None).unpack().unwrap(), vec![0; 4096]);
        assert!(blocks(0, None).unpack().is_err());
        assert!(blocks(2, None).unpack().is_err());
    }

    #[test]
    fn five_bit_indices_skip_padding_between_words() {
        let mut words = vec![0; 342];
        words[0] = 15 << 55;
        words[1] = 16;
        let cells = blocks(17, Some(words)).unpack().unwrap();
        assert_eq!(cells.len(), 4096);
        assert_eq!(&cells[11..14], &[15, 16, 0]);
    }

    #[test]
    fn corrupt_words_are_rejected() {
        let short = blocks(2, Some(vec![0; 255])).unpack().unwrap_err();
        assert!(
            short
                .to_string()
                .contains("expected 256 packed words, got 255")
        );
        let mut words = vec![0; 256];
        words[255] = 2 << 60;
        let invalid = blocks(2, Some(words)).unpack().unwrap_err();
        assert!(invalid.to_string().contains("palette index 2 outside 0..2"));
    }
}
