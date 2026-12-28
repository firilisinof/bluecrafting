use std::collections::VecDeque;

use blueprint::{Class, Selection};

use super::{Ground, Kind};

// connected components can cross every section of a crop
struct Seen(Vec<u64>);

impl Seen {
    fn new(size: usize) -> Self {
        Self(vec![0; size.div_ceil(64)])
    }

    fn first(&mut self, k: usize) -> bool {
        let word = &mut self.0[k / 64];
        let bit = 1 << (k % 64);
        let first = *word & bit == 0;
        *word |= bit;
        first
    }
}

impl Ground {
    // a platform entirely surrounded by air can sit on the bottom slice of a tight crop
    // require a connection through natural ground to the actual edge of the footprint
    pub(super) fn anchor_ground<E>(
        &mut self,
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        let plane = self.plane();
        if self.depth.iter().all(|&d| d != 0) {
            return Ok(());
        }
        let mut reached = vec![false; plane];
        let mut queue = VecDeque::new();
        for (k, seen) in reached.iter_mut().enumerate() {
            if k % 32768 == 0 {
                progress(20)?;
            }
            if self.cells[k].natural()
                && self
                    .sides(k)
                    .into_iter()
                    .any(|n| n.is_none_or(|p| self.cells[p] == Kind::Outside))
            {
                *seen = true;
                queue.push_back(k);
            }
        }
        let mut visits = 0;
        while let Some(k) = queue.pop_front() {
            visits += 1;
            if visits % 32768 == 0 {
                progress(20)?;
            }
            for n in self.sides(k).into_iter().flatten() {
                if !reached[n] && self.cells[n].natural() {
                    reached[n] = true;
                    queue.push_back(n);
                }
            }
        }
        for (d, connected) in self.depth.iter_mut().zip(reached) {
            if !connected {
                *d = 0;
            }
        }
        Ok(())
    }

    // start at the surface and follow a pool down into its bed
    // do not climb a fountain or fall, even if it pours straight into a river
    pub(super) fn fluids<E>(
        &self,
        proposal: &mut Selection,
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut seen = Seen::new(self.cells.len());
        let mut layer = Vec::new();
        let plane = self.plane();
        for (start, &kind) in self.cells.iter().enumerate().rev() {
            let percent = 82 + (4 * (self.cells.len() - 1 - start) / self.cells.len()) as u8;
            if start % 32768 == 0 {
                progress(percent)?;
            }
            if !kind.fluid() || !seen.first(start) {
                continue;
            }
            layer.clear();
            layer.push(start);
            let mut cursor = 0;
            let mut submerged = 0;
            let mut banks = 0;
            let mut walls = 0;
            let mut edges = [false; 4];
            let mut min = [self.width, self.length];
            let mut max = [0; 2];
            while cursor < layer.len() {
                let key = layer[cursor];
                cursor += 1;
                if cursor % 32768 == 0 {
                    progress(percent)?;
                }
                let above = key + plane;
                if self.cells.get(above) == Some(&Kind::Water)
                    && proposal.class(above as u32) == Class::Terrain
                {
                    submerged += 1;
                }
                for (i, v) in [key % self.width, key / self.width % self.length]
                    .into_iter()
                    .enumerate()
                {
                    min[i] = min[i].min(v);
                    max[i] = max[i].max(v);
                }
                for (i, n) in self.sides(key).into_iter().enumerate() {
                    let Some(n) = n else {
                        edges[i] = true;
                        continue;
                    };
                    let other = self.cells[n];
                    if other == kind && seen.first(n) {
                        layer.push(n);
                    } else if other == Kind::Outside {
                        edges[i] = true;
                    } else if other.wall() {
                        walls += 1;
                    } else if other.natural() && proposal.class(n as u32) == Class::Terrain {
                        banks += 1;
                    }
                }
            }
            let crosses = edges[0] && edges[1] && max[0] - min[0] >= 5
                || edges[2] && edges[3] && max[1] - min[1] >= 5;
            let channel = crosses && banks >= 4 && banks > walls;
            let inlet =
                edges.contains(&true) && layer.len() >= 6 && banks >= 4 && banks > 2 * walls;
            let bed = submerged * 2 >= layer.len() && (walls == 0 || banks > walls);
            if channel || kind == Kind::Water && (inlet || bed) {
                for &k in &layer {
                    proposal.set_suggestion(k as u32, Class::Terrain, false);
                }
            }
        }
        Ok(())
    }

    // keep the decision independent of manual overrides and of the scan direction
    pub(super) fn fragments<E>(
        &self,
        proposal: &mut Selection,
        placed: usize,
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        const SMALL: usize = 32;
        // never infer that a small standalone build is an outlying fragment
        if placed < SMALL * 2 {
            return Ok(());
        }
        let mut seen = Seen::new(self.cells.len());
        let mut queue = VecDeque::new();
        let mut part = Vec::with_capacity(SMALL);
        let mut visited = 0;
        let active = |k: usize, s: &Selection| {
            self.cells[k] != Kind::Outside
                && matches!(s.class(k as u32), Class::Construction | Class::Uncertain)
        };
        for start in 0..self.cells.len() {
            let percent = 92 + (4 * start / self.cells.len()) as u8;
            if start % 32768 == 0 {
                progress(percent)?;
            }
            if !active(start, proposal) || !seen.first(start) {
                continue;
            }
            part.clear();
            queue.push_back(start);
            let mut count = 0;
            while let Some(k) = queue.pop_front() {
                visited += 1;
                count += 1;
                if visited % 32768 == 0 {
                    progress(percent)?;
                }
                if count <= SMALL {
                    part.push(k);
                }
                for n in self.neighbors(k) {
                    if active(n, proposal) && seen.first(n) {
                        queue.push_back(n);
                    }
                }
            }
            if count <= SMALL && self.is_fragment(&part, proposal) {
                for &k in &part {
                    proposal.set_suggestion(k as u32, Class::Terrain, false);
                }
            }
        }
        Ok(())
    }

    fn is_fragment(&self, part: &[usize], proposal: &Selection) -> bool {
        use Kind::*;
        let mut edge = false;
        let mut grounded = false;
        let mut foliage = false;
        let mut paving = false;
        let mut path = false;
        let mut natural = false;
        for &k in part {
            let c = self.cells[k];
            if matches!(c, Built | Ambiguous | Wood | Water | Lava) {
                return false;
            }
            edge |= self
                .sides(k)
                .into_iter()
                .any(|n| n.is_none_or(|a| self.cells[a] == Outside));
            grounded |= k < self.plane() && self.depth[k] > 0
                || self.neighbors(k).any(|n| {
                    self.cells[n] != Outside && proposal.class(n as u32) == Class::Terrain
                });
            path |= c == Path
                || self
                    .sides(k)
                    .into_iter()
                    .flatten()
                    .any(|i| self.cells[i] == Path);
            foliage |= matches!(c, Leaf | Hedge);
            paving |= c == Paving;
            natural |= c.natural() || matches!(c, Upright | Meadow);
        }
        // clipped tree canopies, loose ground and the ends of approach paths
        let on_soil = |&key: &usize| {
            self.cells[key] == Paving
                && key
                    .checked_sub(self.plane())
                    .is_some_and(|k| self.cells[k] == Earth)
        };
        edge && (foliage || part.iter().all(on_soil))
            || grounded && natural && (edge || !paving && part.len() <= 8 || paving && path)
    }

    // follow elevated stone from a piece of masonry beside or above it
    // a pier below an isolated stone walkway is insufficient evidence
    pub(super) fn attached_stone<E>(
        &self,
        proposal: &mut Selection,
        near: &[u16],
        progress: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        let plane = self.plane();
        let raised = |p: usize| {
            matches!(self.cells[p], Kind::Stone | Kind::Upright)
                && p / plane > self.depth[p % plane] as usize
                && p / plane + 3 >= near[p % plane] as usize
        };
        let mut queue = VecDeque::new();
        let mut visited = 0;
        for start in 0..self.cells.len() {
            let percent = 96 + (4 * start / self.cells.len()) as u8;
            if start % 32768 == 0 {
                progress(percent)?;
            }
            if !raised(start) || proposal.class(start as u32) != Class::Uncertain {
                continue;
            }
            let above = (start + plane < self.cells.len()).then_some(start + plane);
            let anchored = self
                .sides(start)
                .into_iter()
                .flatten()
                .chain(above)
                .any(|k| {
                    self.cells[k].placed()
                        && proposal.class(k as u32) == Class::Construction
                        && self.neighbors(k).any(|p| self.cells[p].placed())
                });
            if !anchored {
                continue;
            }
            proposal.set_suggestion(start as u32, Class::Construction, false);
            queue.push_back(start);
            while let Some(k) = queue.pop_front() {
                visited += 1;
                if visited % 32768 == 0 {
                    progress(percent)?;
                }
                for n in self.neighbors(k) {
                    if raised(n) && proposal.class(n as u32) == Class::Uncertain {
                        proposal.set_suggestion(n as u32, Class::Construction, false);
                        queue.push_back(n);
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Seen;

    #[test]
    fn a_flood_fill_accepts_each_cell_only_once_across_word_boundaries() {
        let mut seen = Seen::new(130);
        let boundary = [129, 64, 63, 1];
        for cell in boundary {
            assert!(seen.first(cell));
        }
        for cell in 0..130 {
            assert_eq!(seen.first(cell), !boundary.contains(&cell), "cell {cell}");
            assert!(!seen.first(cell), "repeated cell {cell}");
        }
    }
}
