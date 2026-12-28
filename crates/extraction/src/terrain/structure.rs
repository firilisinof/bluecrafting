use super::{Ground, Kind};

#[derive(Clone, Copy)]
struct Opening {
    key: usize,
    distance: usize,
    covered: bool,
}

impl Opening {
    // require projections in two directions. a single one is often the
    // inside of a room or a lintel. allow a short pier flush with the deck
    fn bridge(gaps: &[Option<Self>; 4]) -> bool {
        let span = |pair: &[Option<Self>]| {
            pair.iter()
                .flatten()
                .filter(|g| g.covered && g.distance <= 4)
                .count()
        };
        let short = |pair: &[Option<Self>]| matches!(pair, [Some(a), Some(b)] if a.distance + b.distance <= 8);
        let (x, z) = gaps.split_at(2);
        match (span(x), span(z)) {
            (2, 0) => short(z),
            (0, 2) => short(x),
            (a, b) => a > 0 && b > 0,
        }
    }
}

impl Ground {
    pub fn sides(&self, key: usize) -> [Option<usize>; 4] {
        let x = key % self.width;
        let z = key / self.width % self.length;
        [
            (x != 0).then(|| key - 1),
            (x + 1 < self.width).then_some(key + 1),
            (z != 0).then(|| key - self.width),
            (z + 1 < self.length).then_some(key + self.width),
        ]
    }

    pub fn neighbors(&self, key: usize) -> impl Iterator<Item = usize> {
        self.sides(key)
            .into_iter()
            .chain([
                key.checked_sub(self.plane()),
                (key + self.plane() < self.cells.len()).then_some(key + self.plane()),
            ])
            .flatten()
    }

    // require exposed sides inside the footprint, an artificial crop edge is not a wall
    fn narrow(&self, key: usize) -> bool {
        if !matches!(self.cells[key], Kind::Stone | Kind::Upright) {
            return false;
        }
        let cells = self.sides(key);
        let sides = cells.map(|p| p.map_or(Kind::Outside, |i| self.cells[i]));
        let air = sides.map(Kind::open);
        let exposed = air.into_iter().filter(|v| *v).count();
        if exposed != 1 {
            return exposed >= 2;
        }
        // two parallel faces with just one or two blocks between them
        for (i, &open) in air.iter().enumerate() {
            if !open {
                continue;
            }
            let other = i ^ 1;
            return sides[other] == Kind::Earth
                || matches!(sides[other], Kind::Stone | Kind::Upright)
                    && cells[other]
                        .and_then(|k| self.sides(k)[other])
                        .is_some_and(|k| self.cells[k].open() || self.cells[k] == Kind::Earth);
        }
        false
    }

    // distinguish a broad floor or ceiling from an isolated block or beam
    pub(super) fn plate(&self, key: usize) -> bool {
        if !self.cells.get(key).is_some_and(|c| c.placed()) {
            return false;
        }
        let [west, east, north, south] = self.sides(key);
        [west, east].into_iter().flatten().any(|a| {
            self.cells[a].placed()
                && [north, south]
                    .into_iter()
                    .flatten()
                    .any(|b| self.cells[b].placed() && self.cells[a + b - key].placed())
        })
    }

    pub(super) fn under_floor(&self, key: usize) -> bool {
        let p = self.plane();
        self.plate(key + p)
            && self.sides(key).into_iter().all(|n| {
                n.is_some_and(|n| {
                    self.cells[n] == Kind::Stone
                        && (self.cells[n + p].placed() || self.depth[n % p] as usize > key / p + 1)
                })
            })
    }

    // look along the underside of an unbroken deck for the nearest opening
    fn opening(&self, mut key: usize, direction: usize) -> Option<Opening> {
        for distance in 1..=7 {
            key = self.sides(key)[direction]?;
            let covered = self.cells[key + self.plane()].rock();
            if self.cells[key].open() || self.cells[key].fluid() {
                // a one-cell opening between walls is often a door or window
                let covered = covered
                    && self.sides(key)[direction].is_some_and(|next| {
                        let neighbor = self.cells[next];
                        neighbor.open() || neighbor.fluid()
                    });
                return Some(Opening {
                    key,
                    distance,
                    covered,
                });
            }
            if !covered || !self.cells[key].rock() {
                break;
            }
        }
        None
    }

    // a pier can be solid rock all the way from the riverbed through the deck
    // use the gaps beside the pier to find where it meets the bed
    fn support(&mut self, col: usize) {
        let plane = self.plane();
        let height = self.depth[col] as usize;
        if height < 3 || !self.cells[col + (height - 1) * plane].rock() {
            return;
        }
        for level in (height.saturating_sub(5)..height - 1).rev() {
            let key = col + level * plane;
            if !self.cells[key].rock() {
                break;
            }
            let gaps = std::array::from_fn(|i| self.opening(key, i));
            if !Opening::bridge(&gaps) {
                continue;
            }
            let exposed = |drop: usize| {
                gaps.as_chunks::<2>().0.iter().all(|pair| {
                    pair.iter().flatten().any(|&n| {
                        let c = self.cells[n.key - drop * plane];
                        c.open() || c.fluid()
                    })
                })
            };
            let mut start = level;
            while start > 0
                && self.cells[col + (start - 1) * plane].rock()
                && exposed(level - start + 1)
            {
                start -= 1;
            }
            if height - start >= 3 {
                for y in start..height {
                    self.cells[col + y * plane] = Kind::Support;
                }
            }
            break;
        }
    }

    pub fn structure<E>(
        &mut self,
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<Vec<u16>, E> {
        let plane = self.plane();
        let mut start = vec![u16::MAX; plane];
        // a thin face continuing up or down resembles a wall even with no masonry palette
        for key in 0..self.cells.len() {
            if key % 32768 == 0 {
                progress(21 + (15 * key / self.cells.len()) as u8)?;
            }
            let col = key % plane;
            let y = key / plane;
            if self.cells[key] == Kind::Stone {
                let next = key + plane;
                let below = key.checked_sub(plane);
                let raised = below.is_some_and(|k| self.cells[k] == Kind::Earth)
                    && self.cells.get(next) == Some(&Kind::Stone)
                    && self
                        .sides(next)
                        .into_iter()
                        .flatten()
                        .any(|k| self.cells[k].open());
                if raised
                    || self.narrow(key)
                        && (below.is_some_and(|k| self.narrow(k))
                            || next < self.cells.len() && self.narrow(next))
                {
                    self.cells[key] = Kind::Upright;
                }
            }
            if self.cells[key].placed() {
                start[col] = start[col].min(y as u16);
            }
        }
        // protect the neighborhood of manufactured blocks from the cave and tree passes
        let mut near = start.clone();
        for (i, &height) in start.iter().enumerate() {
            if i % 32768 == 0 {
                progress(36 + (4 * i / plane) as u8)?;
            }
            self.support(i);
            if height == u16::MAX {
                continue;
            }
            let x = i % self.width;
            let z = i / self.width;
            for row in z.saturating_sub(3)..=(z + 3).min(self.length - 1) {
                let range = 3 - z.abs_diff(row);
                for col in x.saturating_sub(range)..=(x + range).min(self.width - 1) {
                    let v = &mut near[row * self.width + col];
                    *v = (*v).min(height);
                }
            }
        }
        Ok(near)
    }
}
