use std::collections::VecDeque;

use blueprint::{Class, Selection};

use super::{Ground, Kind};

impl Ground {
    // a cave can split a column under a whole hillside. bridges and platforms need
    // stronger evidence than a single connection to the cliff
    fn mass(&self, key: usize, near: &[u16]) -> bool {
        let plane = self.plane();
        let col = key % plane;
        let y = key / plane;
        if !self.cells[key].natural() || y < self.depth[col] as usize || y + 3 >= near[col] as usize
        {
            return false;
        }
        let mut thickness = 1;
        for up in [false, true] {
            for n in 1..=3 {
                let k = if up {
                    key + n * plane
                } else {
                    key.wrapping_sub(n * plane)
                };
                if !self.cells.get(k).is_some_and(|c| c.natural()) {
                    break;
                }
                thickness += 1;
                if thickness >= 4 {
                    break;
                }
            }
            if thickness >= 4 {
                break;
            }
        }
        thickness >= 4
            && self
                .sides(key)
                .into_iter()
                .flatten()
                .filter(|&k| self.cells[k].natural())
                .take(2)
                .count()
                >= 2
    }

    fn follows(&self, key: usize, from: usize, near: &[u16]) -> bool {
        let plane = self.plane();
        match self.cells[key] {
            Kind::Meadow => key == from + plane,
            Kind::Plant if key == from + plane => {
                !self.neighbors(key).any(|i| self.cells[i].wall())
            }
            Kind::Cover => !self.neighbors(key).any(|i| self.cells[i].wall()),
            Kind::Wood => {
                key == from + plane
                    && (key / plane + 2 < near[key % plane] as usize
                        || self.cells[from] == Kind::Wood)
                    && (self.cells[from].natural() || self.cells[from] == Kind::Wood)
            }
            Kind::Leaf => {
                matches!(self.cells[from], Kind::Leaf | Kind::Wood)
                    && !self.neighbors(key).any(|p| self.cells[p].wall())
                    || key / plane + 2 < near[key % plane] as usize && key == from + plane
            }
            _ => false,
        }
    }

    pub fn connect<E>(
        &self,
        proposal: &mut Selection,
        near: &[u16],
        vegetation: bool,
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut queue = VecDeque::new();
        let mut visits = 0;
        let terrain = |s: &Selection, k: usize| {
            self.cells[k] != Kind::Outside && s.class(k as u32) == Class::Terrain
        };
        for (key, cell) in self.cells.iter().enumerate() {
            let percent = if vegetation { 86 } else { 76 } + (6 * key / self.cells.len()) as u8;
            if key % 32768 == 0 {
                progress(percent)?;
            }
            if proposal.class(key as u32) != Class::Uncertain {
                continue;
            }
            if vegetation {
                if !matches!(
                    cell,
                    Kind::Meadow | Kind::Plant | Kind::Wood | Kind::Leaf | Kind::Cover
                ) || !self
                    .neighbors(key)
                    .any(|n| terrain(proposal, n) && self.follows(key, n, near))
                {
                    continue;
                }
            } else if !self.mass(key, near) || !self.neighbors(key).any(|n| terrain(proposal, n)) {
                continue;
            }
            // only grow from confirmed terrain, never from a disconnected floating structure
            proposal.set_suggestion(key as u32, Class::Terrain, false);
            queue.push_back(key);
            while let Some(k) = queue.pop_front() {
                visits += 1;
                if visits % 32768 == 0 {
                    progress(percent)?;
                }
                for n in self.neighbors(k) {
                    if proposal.class(n as u32) == Class::Uncertain
                        && if vegetation {
                            self.follows(n, k, near)
                        } else {
                            self.mass(n, near)
                        }
                    {
                        proposal.set_suggestion(n as u32, Class::Terrain, false);
                        queue.push_back(n);
                    }
                }
            }
        }
        Ok(())
    }
}
