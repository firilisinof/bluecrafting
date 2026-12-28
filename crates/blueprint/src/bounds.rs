use serde::{Deserialize, Serialize};

use crate::WORLD_LIMIT;

pub const MAX_BLOCKS: u64 = 64_000_000;
pub const MAX_CHUNKS: u64 = 4096;
pub const BOTTOM: i32 = -64;
pub const TOP: i32 = 319;
pub type Position = [i32; 3];

// endpoints are inclusive, in the source world's X, Y, Z order
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    pub min: Position,
    pub max: Position,
}

impl Bounds {
    pub fn from_corners([x, z]: [i32; 2], [u, v]: [i32; 2], bottom: i32, top: i32) -> Self {
        Self {
            min: [x.min(u), bottom, z.min(v)],
            max: [x.max(u), top, z.max(v)],
        }
    }

    pub fn validate(self) -> Result<Self, &'static str> {
        if self.min[1] < BOTTOM || self.max[1] > TOP || self.min[1] > self.max[1] {
            return Err("Use heights from -64 to 319. Bottom cannot be above Top.");
        }
        if [0, 2].into_iter().any(|i| {
            self.min[i] < -WORLD_LIMIT || self.max[i] > WORLD_LIMIT || self.min[i] > self.max[i]
        }) {
            return Err("Keep both corners inside the world border.");
        }
        let [w, h, d] = self.size();
        if u64::from(w) * u64::from(h) * u64::from(d) > MAX_BLOCKS {
            return Err("Select at most 64 million blocks. Reduce the footprint or height.");
        }
        let [x, _, z] = self.section_counts();
        if u64::from(x) * u64::from(z) > MAX_CHUNKS {
            return Err("This spans more than 4,096 chunks. Reduce the footprint.");
        }
        Ok(self)
    }

    pub fn size(self) -> [u32; 3] {
        std::array::from_fn(|i| self.min[i].abs_diff(self.max[i]).saturating_add(1))
    }

    pub fn section_counts(self) -> [u32; 3] {
        std::array::from_fn(|i| {
            self.min[i]
                .div_euclid(16)
                .abs_diff(self.max[i].div_euclid(16))
                + 1
        })
    }

    // positions are local to a validated crop and advance by X, Z, then Y
    pub fn volume(self) -> u32 {
        self.size().into_iter().product()
    }

    pub fn key(self, point: Position) -> Option<u32> {
        self.contains(point).then(|| self.offset(point))
    }

    pub fn offset(self, [x, y, z]: Position) -> u32 {
        let [w, _, d] = self.size();
        let [a, b, c] = self.min;
        (x - a) as u32 + w * ((z - c) as u32 + d * (y - b) as u32)
    }

    pub fn point(self, key: u32) -> Position {
        let [w, _, d] = self.size();
        let [a, b, c] = self.min;
        [
            a + (key % w) as i32,
            b + (key / w / d) as i32,
            c + (key / w % d) as i32,
        ]
    }

    pub fn sections(self) -> Bounds {
        Bounds {
            min: self.min.map(|n| n.div_euclid(16)),
            max: self.max.map(|n| n.div_euclid(16)),
        }
    }

    pub fn section(self, slot: u32) -> Bounds {
        let base = self.sections().point(slot).map(|p| p * 16);
        Bounds {
            min: std::array::from_fn(|i| self.min[i].max(base[i])),
            max: std::array::from_fn(|i| self.max[i].min(base[i] + 15)),
        }
    }

    pub fn contains(self, point: Position) -> bool {
        (0..3).all(|i| (self.min[i]..=self.max[i]).contains(&point[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_are_inclusive_across_zero_and_section_seams() {
        let f = Bounds::from_corners([-17, 0], [16, -16], -1, 16);
        assert_eq!(
            f.validate().unwrap(),
            Bounds::from_corners([16, -16], [-17, 0], -1, 16)
        );
        assert_eq!(f.size(), [34, 18, 17]);
        assert_eq!(f.section_counts(), [4, 3, 2]);
        assert!(f.contains(f.min) && f.contains(f.max));
        assert!(!f.contains([17, 0, 0]));
        assert_eq!(
            Bounds::from_corners([-1; 2], [-1; 2], -64, -64)
                .validate()
                .unwrap()
                .size(),
            [1; 3]
        );
        // Keep the crop small so neither size limit can hide a border error.
        for (edge, valid) in [
            (-WORLD_LIMIT - 1, false),
            (-WORLD_LIMIT, true),
            (WORLD_LIMIT, true),
            (WORLD_LIMIT + 1, false),
        ] {
            for corner in [[edge, 0], [0, edge]] {
                let cell = Bounds::from_corners(corner, corner, 0, 0);
                assert_eq!(cell.validate().is_ok(), valid, "{corner:?}");
                if valid {
                    assert_eq!(cell.section(0), cell);
                }
            }
        }
    }

    #[test]
    fn reject_unsafe_or_reversed_bounds_before_allocating() {
        for b in [
            Bounds::from_corners([i32::MIN; 2], [i32::MAX; 2], 0, 0),
            Bounds::from_corners([-WORLD_LIMIT; 2], [WORLD_LIMIT; 2], BOTTOM, TOP),
            Bounds::from_corners([0; 2], [0, 65536], 0, 0),
            Bounds::from_corners([0; 2], [0; 2], 1, 0),
            Bounds::from_corners([0; 2], [0; 2], -65, 319),
            Bounds::from_corners([0; 2], [0; 2], -64, 320),
            Bounds {
                min: [1; 3],
                max: [0, 1, 1],
            },
        ] {
            assert!(b.validate().is_err());
        }
        assert!(
            Bounds::from_corners([0; 2], [399, 599], 0, 199)
                .validate()
                .is_ok()
        );
    }
}
