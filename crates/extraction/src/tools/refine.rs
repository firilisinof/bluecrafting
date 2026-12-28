use super::{MAX_LIMIT, Targets, Wand, Work};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Combine {
    Add,
    Subtract,
}

fn check_limit(count: u32, limit: u32) -> Result<(), &'static str> {
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err("Use a block limit from 1 to 1,000,000.");
    }
    if count > limit {
        return Err("This would exceed the block limit. Raise it in Wand options.");
    }
    Ok(())
}

impl Targets {
    pub fn combine(&self, pick: &Self, op: Combine, limit: u32) -> Result<Self, &'static str> {
        if self.words.len() != pick.words.len() {
            return Err("Choose blocks in the same crop.");
        }
        let mut next = self.clone();
        let mut count = 0;
        for (word, &mask) in next.words.iter_mut().zip(&pick.words) {
            match op {
                Combine::Add => *word |= mask,
                Combine::Subtract => *word &= !mask,
            }
            count += word.count_ones();
        }
        if count == 0 {
            return Err("That would clear the whole preview. Choose Cancel to start over.");
        }
        if count == self.count {
            return Err(match op {
                Combine::Add => "Those blocks are already selected.",
                Combine::Subtract => "That pick misses the selection.",
            });
        }
        if op == Combine::Add {
            check_limit(count, limit)?;
        }
        next.count = count;
        next.truncated |= pick.truncated;
        Ok(next)
    }
}

impl Work<'_> {
    // grow from the previous outline only, including across a material seam
    pub fn grow(&self, targets: &Targets, wand: Wand) -> Result<Targets, &'static str> {
        check_limit(targets.count, wand.limit)?;
        let mut next = targets.clone();
        let b = self.volume.bounds;
        for key in targets.keys().filter(|&k| k < b.volume()) {
            let p = b.point(key);
            for (i, &enabled) in wand.directions.iter().enumerate() {
                if !enabled {
                    continue;
                }
                let mut q = p;
                q[i / 2] += if i % 2 == 0 { -1 } else { 1 };
                if let Some(other) = b.key(q)
                    && self.paint(&mut next, other)
                {
                    check_limit(next.count, wand.limit)?;
                }
            }
        }
        if next.count == targets.count {
            return Err("No matching neighbors to grow into.");
        }
        Ok(next)
    }

    // ignore axes with no neighbors on either side, retaining the inside of a
    // one-block wall or beam. a disconnected single block is all edge
    pub fn shrink(&self, targets: &Targets) -> Result<Targets, &'static str> {
        let b = self.volume.bounds;
        let mut next = Targets::new(self.volume);
        for key in targets.keys().filter(|&k| k < b.volume()) {
            let p = b.point(key);
            let mut inside = false;
            for axis in 0..3 {
                let [a, z] = [-1, 1].map(|step| {
                    let mut q = p;
                    q[axis] += step;
                    b.key(q).is_some_and(|k| targets.contains(k))
                });
                if a != z {
                    inside = false;
                    break;
                }
                inside |= a;
            }
            if inside {
                next.insert(key);
            }
        }
        if next.count == 0 {
            return Err("Shrinking would leave no blocks selected.");
        }
        Ok(next)
    }
}
