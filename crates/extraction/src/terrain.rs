mod components;
mod continuity;
mod heights;
mod kind;
mod structure;

use blueprint::{Class, Selection, Volume};
pub use heights::suggest_heights;
use kind::{Kind, kind};

struct Ground {
    cells: Vec<Kind>,
    depth: Vec<u16>,
    width: usize,
    length: usize,
}

impl Ground {
    fn plane(&self) -> usize {
        self.depth.len()
    }

    fn wall(&self, column: usize, level: usize) -> bool {
        let below = column + (level - 1) * self.plane();
        self.cells[below].wall()
            || self
                .cells
                .get(below + self.plane())
                .is_some_and(|k| k.wall())
    }

    // find continuous spans of floor between walls at the floor or the level above it
    fn bridge(&self, start: usize, step: usize, len: usize, floor: &mut [u8], axis: u8) {
        let mut i = 0;
        while i < len {
            let at = |i| start + i * step;
            let height = self.depth[at(i)];
            if height == 0
                || self.cells[at(i)] == Kind::Outside
                || self.wall(at(i), height as usize)
            {
                i += 1;
                continue;
            }
            let left = i;
            i += 1;
            while i < len
                && self.depth[at(i)] == height
                && self.cells[at(i)] != Kind::Outside
                && !self.wall(at(i), height as usize)
            {
                i += 1;
            }
            if left > 0
                && i < len
                && self.wall(at(left - 1), height as usize)
                && self.wall(at(i), height as usize)
            {
                for j in left..i {
                    floor[at(j)] |= axis;
                }
            }
        }
    }

    // follow a short, level strip of soil into a courtyard path
    fn meets_path(&self, key: usize) -> bool {
        for direction in 0..4 {
            let mut k = key;
            for _ in 0..4 {
                let Some(next) = self.sides(k)[direction] else {
                    break;
                };
                match self.cells[next] {
                    Kind::Path => return true,
                    Kind::Earth => k = next,
                    _ => break,
                }
            }
        }
        false
    }

    fn classify(&self, key: usize, floor: &[u8], near: &[u16], solid: bool) -> Class {
        use Kind::*;
        let plane = self.plane();
        let col = key % plane;
        let y = key / plane;
        let depth = usize::from(self.depth[col]);
        if solid || y >= depth {
            return Class::Uncertain;
        }
        let cover = depth - y;
        let top = cover == 1;
        let above = self.cells.get(key + plane).copied().unwrap_or(Air);
        let below = key.checked_sub(plane).map_or(Outside, |p| self.cells[p]);
        let sides = || self.sides(key).into_iter().flatten();
        let enclosed = top && floor[col] == 3;
        let protected = match self.cells[key] {
            // retain planted beds surrounded on both axes, including the end of a path
            Earth => {
                enclosed && !above.wall()
                    || top
                        && (floor[col] != 0
                            || above == Paving
                            || sides().any(|k| {
                                self.cells[k].wall() || self.cells.get(k + plane) == Some(&Paving)
                            }))
                        && self.meets_path(key)
            }
            Path => enclosed || above.wall() || sides().any(|n| self.cells[n].wall()),
            Ground => enclosed && !above.wall(),
            Stone | Moss => {
                let mut walls = 0;
                let mut stone = 0;
                let mut open = 0;
                let mut soil = false;
                let mut bed = 0;
                for n in sides() {
                    let c = self.cells[n];
                    walls += u8::from(c.wall());
                    stone += u8::from(matches!(c, Stone | Upright));
                    open += u8::from(c.open());
                    soil |= c == Earth;
                    bed += u8::from(c == Stone && self.depth[n % plane] as usize >= depth);
                }
                // exposed facing and shallow footings can continue down a slope
                let edge = cover <= 4 && y + 3 >= near[col] as usize && (open > 0 || soil);
                let below_floor =
                    top && above.placed() && (y == 0 || below == Stone) && self.under_floor(key);
                if self.cells[key] == Moss {
                    enclosed && !above.wall()
                        || edge && open > 0 && (walls + stone >= 2 || above.wall())
                } else if below_floor
                    || depth >= 4
                        && bed >= 2
                        && below == Stone
                        && key
                            .checked_sub(2 * plane)
                            .is_some_and(|k| self.cells[k] == Stone)
                        && !above.wall()
                        && walls < 2
                        && (!top || floor[col] == 0)
                {
                    // a level bed of rock continues into the hillside beside a buried wall
                    false
                } else {
                    above.wall()
                        || walls >= 2
                        || top && (floor[col] != 0 || walls > 0 || below == Upright)
                        || edge
                            && (above == Stone || stone >= 2)
                            && !matches!(above, Earth | Moss | Ground | Path)
                        || cover <= 4
                            && below == Earth
                            && (above == Stone || stone > 0 || walls > 0)
                        || above == Stone && (open >= 2 || cover <= 3 && walls > 0)
                }
            }
            _ => true,
        };
        if protected {
            Class::Uncertain
        } else {
            Class::Terrain
        }
    }
}

// compute a proposal without ever changing the original, including during cancellation
pub fn detect<E>(
    volume: &Volume,
    previous: &Selection,
    mut progress: impl FnMut(u8) -> Result<(), E>,
) -> Result<Selection, E> {
    progress(0)?;
    let [width, height, length] = volume.bounds.size().map(|n| n as usize);
    let plane = width * length;
    let size = plane * height;
    let mut ground = Ground {
        cells: vec![Kind::Outside; size],
        depth: vec![0; plane],
        width,
        length,
    };
    let palette: Vec<_> = volume.palette.iter().map(kind).collect();
    let mut seen = 0;
    let mut solid = true;
    let mut placed = 0;
    // section rows arrive bottom first in each column, even across section boundaries
    volume.try_visit_rows(None, |start, count, row| {
        let key = start as usize;
        let y = key / plane;
        for i in 0..count {
            let k = key + i;
            let role = palette[row[if row.len() == 1 { 0 } else { i }] as usize];
            if !previous.outside(k as u32) {
                ground.cells[k] = role;
                solid &= role.natural();
                placed += usize::from(role.placed());
                let depth = &mut ground.depth[k % plane];
                if role.natural() && usize::from(*depth) == y {
                    *depth += 1;
                }
            }
        }
        if seen / 32768 != (seen + count) / 32768 {
            progress((20 * seen / size) as u8)?;
        }
        seen += count;
        Ok(())
    })?;
    ground.anchor_ground(&mut progress)?;
    let near = ground.structure(&mut progress)?;
    progress(40)?;
    let mut floor = vec![0u8; plane];
    for z in 0..length {
        if z % 128 == 0 {
            progress(40 + (5 * z / length) as u8)?;
        }
        ground.bridge(z * width, 1, width, &mut floor, 1);
    }
    for x in 0..width {
        if x % 128 == 0 {
            progress(45 + (5 * x / width) as u8)?;
        }
        ground.bridge(x, width, length, &mut floor, 2);
    }
    let mut proposal = if previous.bytes().is_empty() {
        Selection::new(volume)
    } else {
        previous.clone()
    };
    for (i, &cell) in ground.cells.iter().enumerate() {
        if i % 32768 == 0 {
            progress(50 + (26 * i / size) as u8)?;
        }
        let class = match cell {
            Kind::Outside => continue,
            Kind::Air => Class::Unassessed,
            k if k.placed() => Class::Construction,
            k if k.natural() => ground.classify(i, &floor, &near, solid),
            _ => Class::Uncertain,
        };
        proposal.set_suggestion(i as u32, class, false);
    }
    ground.connect(&mut proposal, &near, false, &mut progress)?;
    if palette.iter().any(|c| c.fluid()) {
        ground.fluids(&mut proposal, &mut progress)?;
    }
    ground.connect(&mut proposal, &near, true, &mut progress)?;
    ground.fragments(&mut proposal, placed, &mut progress)?;
    ground.attached_stone(&mut proposal, &near, &mut progress)?;
    for (i, d) in volume.decorations.iter().enumerate() {
        let key = volume.decoration_key(i);
        if !d.attached() && !previous.outside(key) {
            proposal.set_suggestion(key, Class::Construction, false);
        }
    }
    progress(100)?;
    Ok(proposal)
}
