use super::{Ground, Kind};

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
                        .is_some_and(|k| self.cells[k].open());
        }
        false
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
            if self.cells[key] == Kind::Built {
                start[col] = start[col].min(y as u16);
            }
        }
        // protect the neighborhood of manufactured blocks from the cave and tree passes
        let mut near = start.clone();
        for (i, &height) in start.iter().enumerate() {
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

    pub fn foundation(&self, key: usize) -> bool {
        let above = key + self.plane();
        self.cells.get(above) == Some(&Kind::Upright)
            || self.cells[key] == Kind::Earth
                && above < self.cells.len()
                && self
                    .sides(above)
                    .into_iter()
                    .flatten()
                    .any(|k| self.cells[k].wall())
    }
}
