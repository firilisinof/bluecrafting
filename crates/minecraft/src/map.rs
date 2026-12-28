use anyhow::{Result, ensure};
use blueprint::{EMPTY, TILE, TILE_AREA, UNGENERATED, WORLD_LIMIT};

use crate::{Chunk, Source, colors::map_color};

impl Source {
    // one RGBA plane, followed by little-endian i16 surface elevations
    pub fn tile(
        &self,
        world: usize,
        tx: i32,
        tz: i32,
        check: impl Fn() -> Result<()>,
    ) -> Result<Vec<u8>> {
        ensure!(
            [tx, tz]
                .iter()
                .all(|n| n.unsigned_abs() <= (WORLD_LIMIT / TILE + 128) as u32),
            "tile outside map bounds"
        );
        let mut heights = [UNGENERATED; TILE_AREA];
        let mut pixels = vec![0; TILE_AREA * 6];
        for z in 0..TILE / 16 {
            for x in 0..TILE / 16 {
                check()?;
                if let Some(chunk) =
                    self.chunk(world, tx * (TILE / 16) + x, tz * (TILE / 16) + z, false)?
                {
                    let offset = ((z * TILE + x) * 16) as usize;
                    surface(&chunk, offset, &mut heights, &mut pixels);
                }
            }
        }
        for (i, &height) in heights.iter().enumerate() {
            let at = TILE_AREA * 4 + i * 2;
            pixels[at..at + 2].copy_from_slice(&height.to_le_bytes());
            if height == UNGENERATED {
                continue;
            }
            if height == EMPTY {
                pixels[4 * i..4 * i + 4].copy_from_slice(&[217, 222, 228, 255]);
                continue;
            }
            let north = if i < TILE as usize {
                height
            } else {
                heights[i - TILE as usize]
            };
            let west = if i.is_multiple_of(TILE as usize) {
                height
            } else {
                heights[i - 1]
            };
            let relief = |h: i16| {
                if h <= EMPTY {
                    0
                } else {
                    (height - h).clamp(-3, 3)
                }
            };
            let light = relief(north) * 12 + relief(west) * 6 + ((height - 74) / 4).clamp(-20, 25);
            for c in &mut pixels[4 * i..4 * i + 3] {
                *c = (i16::from(*c) + light).clamp(0, 255) as u8;
            }
        }
        Ok(pixels)
    }
}

fn surface(chunk: &Chunk, offset: usize, heights: &mut [i16], pixels: &mut [u8]) {
    let mut remaining = 256;
    for (&sy, section) in chunk.sections.iter().rev() {
        let palette: Vec<_> = section
            .palette
            .iter()
            .map(|state| {
                if state.air() || matches!(state.id(), "light" | "barrier" | "structure_void") {
                    None
                } else {
                    Some(map_color(state.id()))
                }
            })
            .collect();
        if palette.iter().all(Option::is_none) {
            continue;
        }
        for column in 0..256 {
            let i = offset + (column / 16) * TILE as usize + column % 16;
            if heights[i] != UNGENERATED {
                continue;
            }
            for y in (0..16).rev() {
                if let Some([r, g, b]) = palette[section.palette_index(y * 256 + column)] {
                    heights[i] = (sy * 16) as i16 + y as i16;
                    pixels[4 * i..4 * i + 4].copy_from_slice(&[r, g, b, 255]);
                    remaining -= 1;
                    break;
                }
            }
        }
        if remaining == 0 {
            return;
        }
    }
    for column in 0..256 {
        let i = offset + (column / 16) * TILE as usize + column % 16;
        if heights[i] == UNGENERATED {
            heights[i] = EMPTY;
        }
    }
}
