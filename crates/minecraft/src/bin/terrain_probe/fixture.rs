use std::io::Cursor;

use fastanvil::Region;
use fastnbt::{LongArray, nbt};

use super::Result;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Label {
    Air,
    Cliff,
    Ground,
    Foundation,
    Basement,
    Wall,
}

impl Label {
    pub fn is_terrain(self) -> bool {
        matches!(self, Self::Cliff | Self::Ground)
    }
}

// adjacent cliff and foundation use the same stone, as does the buried floor
fn sample(x: i32, y: i32, z: i32) -> (u8, Label) {
    use Label::*;
    if (4..10).contains(&x) && (4..10).contains(&z) {
        let edge = x == 4 || x == 9 || z == 4 || z == 9;
        match y {
            -14 => return (1, Basement),
            -13..=-11 if edge => return (2, Basement),
            -13..=-11 => return (0, Air),
            -10..=-9 => return (1, Foundation),
            -8..=-6 if edge => return (2, Wall),
            -5 if z == 4 => return (3, Wall),
            _ => {}
        }
    }
    match (x, y) {
        (0..=3, ..=-5) => (1, Cliff),
        (_, ..=-11) => (1, Ground),
        _ => (0, Air),
    }
}

pub fn labeled_cells() -> impl Iterator<Item = (i32, i32, i32, Label)> {
    (0..16).flat_map(|x| {
        (-16..0).flat_map(move |y| (0..16).map(move |z| (x, y, z, sample(x, y, z).1)))
    })
}

pub fn scratch_region() -> Result<Vec<u8>> {
    // one row per 64-bit word for a four-bit palette, x changes fastest
    let mut words = Vec::new();
    for y in -16..0 {
        for z in 0..16 {
            let mut word = 0i64;
            for x in 0..16 {
                word |= i64::from(sample(x, y, z).0) << (x * 4);
            }
            words.push(word);
        }
    }
    let chunk = nbt!({
        "DataVersion": 3953,
        "xPos": 0, "yPos": -4, "zPos": 0,
        "Status": "minecraft:full",
        "sections": [{
            "Y": -1i8,
            "biomes": {"palette": ["minecraft:plains"]},
            "block_states": {
                "palette": [
                    {"Name": "minecraft:air"},
                    {"Name": "minecraft:stone"},
                    {"Name": "minecraft:stone_bricks"},
                    {"Name": "minecraft:stone_brick_stairs", "Properties": {
                        "facing": "north", "shape": "straight", "half": "top", "waterlogged": "false"
                    }}
                ],
                "data": LongArray::new(words)
            }
        }]
    });
    let mut region = Region::create(Cursor::new(Vec::new()))?;
    region.write_chunk(0, 0, &fastnbt::to_bytes(&chunk)?)?;
    Ok(region.into_inner()?.into_inner())
}
