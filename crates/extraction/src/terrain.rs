use blueprint::{Class, Selection, State, Volume};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Outside,
    Air,
    Ground,
    Built,
    Ambiguous,
}

// a material can supply evidence of ground, never a decision by itself
fn kind(state: &State) -> Kind {
    if state.air() {
        return Kind::Air;
    }
    let id = state.id();
    match id {
        "bedrock" | "stone" | "deepslate" | "tuff" | "granite" | "diorite" | "andesite"
        | "calcite" | "dirt" | "grass_block" | "coarse_dirt" | "rooted_dirt" | "podzol"
        | "mycelium" | "mud" | "clay" | "gravel" | "sand" | "red_sand" | "sandstone"
        | "red_sandstone" | "dripstone_block" | "snow_block" | "terracotta" => Kind::Ground,
        _ if id.ends_with("_ore") => Kind::Ground,
        "water" | "lava" | "snow" | "short_grass" | "tall_grass" | "fern" | "large_fern"
        | "bamboo" | "vine" | "seagrass" | "tall_seagrass" | "moss_block" | "moss_carpet"
        | "sugar_cane" | "lily_pad" | "kelp" | "kelp_plant" | "ice" | "packed_ice" => {
            Kind::Ambiguous
        }
        _ if id.ends_with("_leaves")
            || id.ends_with("_sapling")
            || id.ends_with("_log") && !id.starts_with("stripped_") =>
        {
            Kind::Ambiguous
        }
        _ => Kind::Built,
    }
}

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
        self.cells[below] == Kind::Built
            || self.cells.get(below + self.plane()) == Some(&Kind::Built)
    }

    // find continuous spans of floor between walls at the floor or the level above it
    fn bridge(&self, start: usize, step: usize, len: usize, floor: &mut [bool]) {
        let mut i = 0;
        while i < len {
            let at = |i| start + i * step;
            let height = self.depth[at(i)];
            if height == 0 || self.wall(at(i), height as usize) {
                i += 1;
                continue;
            }
            let left = i;
            i += 1;
            while i < len && self.depth[at(i)] == height && !self.wall(at(i), height as usize) {
                i += 1;
            }
            if left > 0
                && i < len
                && self.wall(at(left - 1), height as usize)
                && self.wall(at(i), height as usize)
            {
                for j in left..i {
                    floor[at(j)] = true;
                }
            }
        }
    }

    fn classify(&self, key: usize, floor: &[bool], solid: bool) -> Class {
        let plane = self.plane();
        let col = key % plane;
        let y = key / plane;
        let depth = usize::from(self.depth[col]);
        // keep isolated pieces, spans over air and masonry, and ambiguous solid crops
        if solid || depth < 2 || y >= depth {
            return Class::Uncertain;
        }
        let top = y + 1 == depth;
        if top && (floor[col] || self.wall(col, depth)) {
            return Class::Uncertain;
        }
        let x = col % self.width;
        let z = col / self.width;
        let mut ground = 0;
        let mut walls = 0;
        let mut visit = |adjacent: usize| {
            ground += usize::from(usize::from(self.depth[adjacent]) >= y.max(1));
            walls += usize::from(self.cells[adjacent + y * plane] == Kind::Built);
        };
        if x > 0 {
            visit(col - 1)
        }
        if x + 1 < self.width {
            visit(col + 1)
        }
        if z > 0 {
            visit(col - self.width)
        }
        if z + 1 < self.length {
            visit(col + self.width)
        }
        if ground < 2 || walls >= 2 || (top && walls > 0) {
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
    // section rows arrive bottom first in each column, even across section boundaries
    volume.try_visit_rows(None, |start, count, row| {
        let key = start as usize;
        let y = key / plane;
        for i in 0..count {
            let k = key + i;
            if previous.outside(k as u32) {
                continue;
            }
            let role = palette[row[if row.len() == 1 { 0 } else { i }] as usize];
            ground.cells[k] = role;
            solid &= role == Kind::Ground;
            let depth = &mut ground.depth[k % plane];
            if role == Kind::Ground && usize::from(*depth) == y {
                *depth += 1;
            }
        }
        if seen / 32768 != (seen + count) / 32768 {
            progress((40 * seen / size) as u8)?;
        }
        seen += count;
        Ok(())
    })?;
    progress(40)?;
    let mut floor = vec![false; plane];
    for z in 0..length {
        if z % 128 == 0 {
            progress(40 + (5 * z / length) as u8)?;
        }
        ground.bridge(z * width, 1, width, &mut floor);
    }
    for x in 0..width {
        if x % 128 == 0 {
            progress(45 + (5 * x / width) as u8)?;
        }
        ground.bridge(x, width, length, &mut floor);
    }
    let mut proposal = if previous.bytes().is_empty() {
        Selection::new(volume)
    } else {
        previous.clone()
    };
    for (i, &cell) in ground.cells.iter().enumerate() {
        if i % 32768 == 0 {
            progress(50 + (49 * i / size) as u8)?;
        }
        let class = match cell {
            Kind::Outside => continue,
            Kind::Air => Class::Unassessed,
            Kind::Built => Class::Construction,
            Kind::Ground => ground.classify(i, &floor, solid),
            Kind::Ambiguous => Class::Uncertain,
        };
        proposal.set_suggestion(i as u32, class, false);
    }
    for (i, d) in volume.decorations.iter().enumerate() {
        let key = volume.decoration_key(i);
        if !d.attached() && !previous.outside(key) {
            proposal.set_suggestion(key, Class::Construction, false);
        }
    }
    progress(100)?;
    Ok(proposal)
}
