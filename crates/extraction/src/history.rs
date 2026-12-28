use std::collections::VecDeque;

use crate::tools::Targets;
use blueprint::Selection;

const BUDGET: usize = 32 * 1024 * 1024;
const MAX_STEPS: usize = 256;

// group sixteen keys by offset. two bits hold each old decision, zero means unchanged
pub struct Edit {
    groups: Box<[[u32; 2]]>,
    after: Option<bool>,
    count: usize,
}

impl Edit {
    pub fn new(selection: &Selection, targets: &Targets, after: Option<bool>) -> Option<Self> {
        let mut groups = Vec::<[u32; 2]>::new();
        let mut count = 0;
        for key in targets.keys() {
            let before = selection.decision(key);
            if before == after {
                continue;
            }
            let base = key & !15;
            if groups.last().is_none_or(|g| g[0] != base) {
                groups.push([base, 0]);
            }
            let old = match before {
                None => 1,
                Some(false) => 2,
                Some(true) => 3,
            };
            groups.last_mut().unwrap()[1] |= old << ((key - base) * 2);
            count += 1;
        }
        (count != 0).then(|| Self {
            groups: groups.into_boxed_slice(),
            after,
            count,
        })
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn bytes(&self) -> usize {
        size_of_val(&*self.groups)
    }

    fn changes(&self) -> impl Iterator<Item = (u32, Option<bool>)> + '_ {
        self.groups.iter().flat_map(|&[base, mut bits]| {
            std::iter::from_fn(move || {
                if bits == 0 {
                    return None;
                }
                let shift = bits.trailing_zeros() & !1;
                let prev = match (bits >> shift) & 3 {
                    1 => None,
                    2 => Some(false),
                    _ => Some(true),
                };
                bits &= !(3 << shift);
                Some((base + shift / 2, prev))
            })
        })
    }

    pub fn keys(&self) -> impl Iterator<Item = u32> + '_ {
        self.changes().map(|(key, _)| key)
    }

    // suggestions may have changed since the edit. compute the count delta against them now
    pub fn apply(&self, selection: &mut Selection, forward: bool) -> i32 {
        let mut delta = 0;
        for (key, before) in self.changes() {
            delta -= i32::from(selection.included(key));
            selection.set_override(key, if forward { self.after } else { before });
            delta += i32::from(selection.included(key));
        }
        delta
    }
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
}

impl History {
    pub fn bytes(&self) -> usize {
        self.undo.iter().chain(&self.redo).map(Edit::bytes).sum()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn record(&mut self, edit: Edit) {
        self.redo.clear();
        self.undo.push_back(edit);
        while self.undo.len() > 1 && (self.undo.len() > MAX_STEPS || self.bytes() > BUDGET) {
            self.undo.pop_front();
        }
    }

    pub fn step(&mut self, forward: bool) -> Option<&Edit> {
        if forward {
            self.undo.push_back(self.redo.pop()?);
            self.undo.back()
        } else {
            self.redo.push(self.undo.pop_back()?);
            self.redo.last()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blueprint::{Bounds, Class, Volume};

    fn sheet(width: i32, depth: i32, height: i32) -> Volume {
        Volume {
            bounds: Bounds::from_corners([1, 1], [width, depth], 1, height),
            palette: vec![],
            decorations: vec![],
            sections: vec![],
        }
    }

    #[test]
    fn mixed_overrides_cross_words_and_use_new_suggestions_after_undo() {
        let v = sheet(33, 2, 1);
        let mut selected = Selection::new(&v);
        let mut keys = Targets::new(&v);
        let positions = [0, 1, 3, 14, 15, 16, 19, 30, 31, 32, 63, 64, 65];
        for k in positions {
            assert!(keys.insert(k));
            assert!(!keys.insert(k));
        }
        assert_eq!(keys.count(), positions.len() as u32);
        for k in 0..v.bounds.volume() {
            assert_eq!(keys.contains(k), positions.contains(&k), "position {k}");
        }
        assert!(keys.keys().eq(positions));
        selected.set_override(0, Some(true));
        selected.set_override(31, Some(false));
        selected.set_override(63, Some(true));
        selected.set_suggestion(0, Class::Terrain, false);
        selected.set_suggestion(15, Class::Uncertain, true);
        let mut history = History::default();
        for action in [Some(false), Some(true), None] {
            let edit = Edit::new(&selected, &keys, action).unwrap();
            let current = (0..66).filter(|k| selected.included(*k)).count() as i32;
            let delta = edit.apply(&mut selected, true);
            assert_eq!(
                current + delta,
                (0..66).filter(|k| selected.included(*k)).count() as i32
            );
            assert!(Edit::new(&selected, &keys, action).is_none());
            history.record(edit);
        }
        assert!(!selected.included(0) && !selected.included(15));
        selected.set_suggestion(65, Class::Terrain, false);
        for _ in 0..3 {
            history.step(false).unwrap().apply(&mut selected, false);
        }
        for k in keys.keys() {
            assert_eq!(
                selected.decision(k),
                match k {
                    0 | 63 => Some(true),
                    31 => Some(false),
                    _ => None,
                }
            );
        }
        assert!(!selected.included(65));
        assert_eq!(selected.class(65), Class::Terrain);
        assert!(history.step(false).is_none());
        for _ in 0..3 {
            history.step(true).unwrap().apply(&mut selected, true);
        }
        assert!(keys.keys().all(|k| selected.decision(k).is_none()));
        history.step(false).unwrap().apply(&mut selected, false);
        history.record(Edit::new(&selected, &keys, Some(false)).unwrap());
        assert!(!history.can_redo());
    }

    #[test]
    fn dense_history_holds_whole_operations_within_the_byte_budget() {
        let v = sheet(512, 512, 32);
        let mut s = Selection::new(&v);
        let mut keys = Targets::new(&v);
        for k in 0..v.bounds.volume() {
            keys.insert(k);
        }
        let mut h = History::default();
        let n = keys.count() as i32;
        for step in 0..9 {
            let edit = Edit::new(&s, &keys, Some(step % 2 == 1)).unwrap();
            assert_eq!(edit.bytes(), 4 * 1024 * 1024);
            assert_eq!(edit.apply(&mut s, true), if step % 2 == 1 { n } else { -n });
            h.record(edit);
            assert!(h.bytes() <= BUDGET);
        }
        assert_eq!(h.undo.len(), 8);
        assert_eq!(h.step(false).unwrap().apply(&mut s, false), n);
        assert_eq!(h.step(true).unwrap().apply(&mut s, true), -n);
        assert_eq!(h.bytes(), BUDGET);
    }

    #[test]
    fn the_257th_stroke_evicts_only_the_oldest_of_256_small_edits() {
        let v = sheet(257, 1, 1);
        let mut s = Selection::new(&v);
        let mut history = History::default();
        for key in 0..=256 {
            let mut target = Targets::new(&v);
            target.insert(key);
            let edit = Edit::new(&s, &target, Some(false)).unwrap();
            assert_eq!(edit.apply(&mut s, true), -1);
            history.record(edit);
        }
        for key in (1..=256).rev() {
            assert_eq!(history.step(false).unwrap().apply(&mut s, false), 1);
            assert_eq!(s.decision(key), None);
        }
        assert!(history.step(false).is_none());
        assert_eq!(s.decision(0), Some(false));
        for key in 1..=256 {
            assert_eq!(history.step(true).unwrap().apply(&mut s, true), -1);
            assert_eq!(s.decision(key), Some(false));
        }
        assert!(history.step(true).is_none());
    }
}
