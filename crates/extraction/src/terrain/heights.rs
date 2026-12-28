// read the full height in small tiles so a wide, shallow crop need not fit at full depth
use blueprint::{BOTTOM, Bounds, State, TOP, Volume};

use super::{Kind, kind};
use crate::polygon::{self, Point};

const LEVELS: usize = (TOP - BOTTOM + 1) as usize;
const TILE: i32 = 128;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    Empty,
    Ground,
    Rock,
    Built,
    Other,
}

fn block(state: &State) -> Block {
    // paths follow grade. geodes, sculk and ore veins are not basement evidence
    match state.id() {
        "farmland" | "magma_block" | "raw_iron_block" | "raw_copper_block" | "sculk"
        | "infested_stone" | "infested_deepslate" => Block::Ground,
        "bubble_column" | "sculk_vein" | "sculk_sensor" | "sculk_catalyst" | "sculk_shrieker"
        | "amethyst_cluster" => Block::Other,
        id if id.ends_with("_amethyst_bud") => Block::Other,
        _ => match kind(state) {
            Kind::Air => Block::Empty,
            Kind::Stone => Block::Rock,
            Kind::Earth | Kind::Moss | Kind::Ground | Kind::Path => Block::Ground,
            Kind::Built | Kind::Paving => Block::Built,
            _ => Block::Other,
        },
    }
}

#[derive(Default)]
struct Column {
    depth: usize,
    ground: Option<usize>,
    rock: bool,
}

#[derive(Default)]
struct Level {
    occupied: u32,
    built: Vec<u64>,
    footings: Vec<u64>,
    grade: u32,
}

// one bit per column, allocated only at heights with structural evidence
fn mark(bits: &mut Vec<u64>, column: usize, area: usize) {
    if bits.is_empty() {
        bits.resize(area.div_ceil(64), 0);
    }
    bits[column / 64] |= 1 << (column % 64);
}

fn has(bits: &[u64], column: usize) -> bool {
    !bits.is_empty() && bits[column / 64] & (1 << (column % 64)) != 0
}

fn take(bits: &mut [u64], column: usize) -> bool {
    let marked = has(bits, column);
    if marked {
        bits[column / 64] &= !(1 << (column % 64));
    }
    marked
}

impl Level {
    fn follow(&mut self, width: usize, plane: usize, above: &[usize]) -> Vec<usize> {
        let mut next = Vec::new();
        if self.built.is_empty() {
            return next;
        }
        // step down by one block, then follow that wall or floor sideways
        let mut push = |column: usize, next: &mut Vec<usize>| {
            if take(&mut self.built, column) {
                next.push(column);
            }
        };
        let mut i = 0;
        while i < above.len() + next.len() {
            let at = if i < above.len() {
                above[i]
            } else {
                next[i - above.len()]
            };
            i += 1;
            push(at, &mut next);
            if !at.is_multiple_of(width) {
                push(at - 1, &mut next);
            }
            if at % width + 1 < width {
                push(at + 1, &mut next);
            }
            if at >= width {
                push(at - width, &mut next);
            }
            if at + width < plane {
                push(at + width, &mut next);
            }
        }
        next
    }
}

struct Survey {
    levels: [Level; LEVELS],
    bounds: Bounds,
}

impl Survey {
    fn add(&mut self, tile: &Volume, inside: &[Option<usize>]) {
        let area = self.bounds.volume() as usize;
        let palette: Vec<_> = tile.palette.iter().map(block).collect();
        let plane = inside.len();
        let mut columns = (0..plane).map(|_| Column::default()).collect::<Vec<_>>();
        // rows for any one column arrive from the bottom up, including across chunk sections
        tile.visit_rows(|key, width, row| {
            let start = key as usize % plane;
            let y = key as usize / plane;
            let level = &mut self.levels[y];
            for i in 0..width {
                let Some(column) = inside[start + i] else {
                    continue;
                };
                let b = palette[row[if row.len() == 1 { 0 } else { i }] as usize];
                let col = &mut columns[start + i];
                level.occupied += u32::from(b != Block::Empty);
                if b == Block::Built {
                    mark(&mut level.built, column, area);
                    if col.rock {
                        mark(&mut level.footings, column, area);
                    }
                }
                col.rock = b == Block::Rock;
                if col.rock || b == Block::Ground {
                    col.depth += 1;
                    // a single stone roof or a ledge over a cave is a poor surface sample
                    if col.depth >= 4 {
                        col.ground = Some(y);
                    }
                } else {
                    col.depth = 0;
                }
            }
        });
        for col in columns {
            if let Some(y) = col.ground {
                self.levels[y].grade += 1;
            }
        }
        for detail in tile.decorations.iter().filter(|d| !d.attached()) {
            if let Some(column) = inside[tile.bounds.offset(detail.anchor) as usize % plane] {
                let level = &mut self.levels[detail.anchor[1].abs_diff(BOTTOM) as usize];
                level.occupied += 1;
                mark(&mut level.built, column, area);
            }
        }
    }

    fn finish(&mut self) -> Option<[i32; 2]> {
        let levels = &mut self.levels;
        let first = levels.iter().position(|l| l.occupied != 0)?;
        let top = levels.iter().rposition(|l| l.occupied != 0)?;
        // sample the lower fifth of supported surfaces to keep downhill entrances
        // without following an isolated ravine to its bottom
        let mut skip = levels
            .iter()
            .map(|l| l.grade)
            .sum::<u32>()
            .saturating_sub(1)
            / 5;
        let grade = levels.iter().position(|l| {
            if l.grade > skip {
                return true;
            }
            skip -= l.grade;
            false
        });
        let mut bottom = grade.unwrap_or(first);
        // do not connect unrelated underground rooms just because they share an elevation
        let plane = self.bounds.volume() as usize;
        let width = self.bounds.size()[0] as usize;
        if bottom > first && !levels[bottom - 1].built.is_empty() {
            let mut active: Vec<usize> = (0..plane)
                .filter(|&col| {
                    has(&levels[bottom].built, col)
                        || bottom < top && has(&levels[bottom + 1].built, col)
                })
                .collect();
            while !active.is_empty() && bottom > first {
                let next = levels[bottom - 1].follow(width, plane, &active);
                if next.is_empty() {
                    break;
                }
                active = next;
                bottom -= 1;
            }
            if bottom > first
                && bottom < grade.unwrap_or(first)
                && active.iter().any(|&col| has(&levels[bottom].footings, col))
            {
                bottom -= 1;
            }
        }
        // keep isolated decorations and gaps in a void build without a ground sample
        if grade == Some(bottom)
            && let Some(base) = (bottom..=top).find(|&y| !levels[y].built.is_empty())
            && let Some(gap) = (bottom..base).rfind(|&y| levels[y].occupied == 0)
        {
            bottom = gap + 1;
        }
        Some([bottom, top].map(|y| BOTTOM + y as i32))
    }
}

pub fn suggest_heights(
    footprint: Bounds,
    polygon: &[Point],
    mut read: impl FnMut(Bounds) -> Result<Volume, String>,
) -> Result<[i32; 2], String> {
    let [x, _, z] = footprint.min;
    let [a, _, b] = footprint.max;
    let bounds = Bounds {
        min: [x, 0, z],
        max: [a, 0, b],
    }
    .validate()?;
    let mask = if polygon.is_empty() {
        vec![true; bounds.volume() as usize]
    } else {
        polygon::mask(bounds, polygon)?
    };
    let mut survey = Survey {
        levels: std::array::from_fn(|_| Level::default()),
        bounds,
    };
    let mut north = z;
    while north <= b {
        let south = b.min(north.div_euclid(TILE) * TILE + TILE - 1);
        let mut west = x;
        while west <= a {
            let east = a.min(west.div_euclid(TILE) * TILE + TILE - 1);
            let area = Bounds::from_corners([west, north], [east, south], BOTTOM, TOP);
            let mut inside = Vec::new();
            for row in north..=south {
                let start = bounds.offset([west, 0, row]) as usize;
                inside
                    .extend((start..start + area.size()[0] as usize).map(|i| mask[i].then_some(i)));
            }
            if inside.iter().any(Option::is_some) {
                let tile = read(area)?;
                if tile.bounds != area {
                    return Err("The outline changed. Select it again.".into());
                }
                survey.add(&tile, &inside);
            }
            west = east + 1;
        }
        north = south + 1;
    }
    survey
        .finish()
        .ok_or_else(|| "No blocks inside this outline. Move it or enter heights.".into())
}

#[cfg(test)]
mod tests {
    use super::{has, mark, take};

    #[test]
    fn a_height_scan_keeps_marked_columns_distinct_across_word_boundaries() {
        let mut bits = Vec::new();
        assert!(!has(&bits, 0));
        assert!(!take(&mut bits, 0));
        let columns = [1, 63, 64, 129];
        for column in columns {
            mark(&mut bits, column, 130);
        }
        for column in 0..130 {
            assert_eq!(
                has(&bits, column),
                columns.contains(&column),
                "column {column}"
            );
        }
        for column in 0..130 {
            assert_eq!(
                take(&mut bits, column),
                columns.contains(&column),
                "column {column}"
            );
            assert!(!take(&mut bits, column), "repeated column {column}");
        }
    }
}
