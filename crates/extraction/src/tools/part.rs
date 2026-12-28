use std::collections::{BTreeSet, VecDeque};

use blueprint::{Position, State};

use super::{Targets, Wand, Work, family, solid};

const X: Position = [1, 0, 0];
const Y: Position = [0, 1, 0];
const Z: Position = [0, 0, 1];

fn add(a: Position, b: Position) -> Position {
    std::array::from_fn(|i| a[i] + b[i])
}

fn neg(a: Position) -> Position {
    a.map(|v| -v)
}

fn allowed(delta: Position, wand: Wand) -> bool {
    delta
        .iter()
        .enumerate()
        .all(|(i, &v)| v == 0 || wand.directions[2 * i + usize::from(v > 0)])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Open,
    Soil,
    Rock,
    Built,
}

fn surface(state: &State) -> Surface {
    match state.id() {
        "dirt" | "rooted_dirt" | "coarse_dirt" | "podzol" | "grass_block" | "mud" | "mycelium"
        | "moss_block" | "pale_moss_block" | "sand" | "red_sand" | "gravel" | "clay"
        | "snow_block" => Surface::Soil,
        "stone" | "granite" | "diorite" | "andesite" | "calcite" | "tuff" | "deepslate"
        | "basalt" | "smooth_basalt" | "dripstone_block" | "sulfur" | "cinnabar" => Surface::Rock,
        _ if solid(state) => Surface::Built,
        _ => Surface::Open,
    }
}

struct Block {
    shape: Surface,
    accepted: bool,
    related: bool,
    post: bool,
}

struct Faces<'a> {
    work: &'a Work<'a>,
    palette: Vec<Block>,
    patch: Option<Surface>,
}

impl Faces<'_> {
    fn at(&self, p: Position) -> Option<&Block> {
        let w = self.work;
        let key = w.volume.bounds.key(p)?;
        if !w.bounds.contains(p) || !w.visible(key) {
            return None;
        }
        let block = &self.palette[w.cells[key as usize] as usize];
        (block.shape != Surface::Open).then_some(block)
    }

    fn exposed(&self, p: Position, normal: Position) -> bool {
        self.at(p).is_some_and(|b| {
            b.accepted
                && self
                    .patch
                    .map_or(b.shape != Surface::Soil, |shape| b.shape == shape)
        }) && self.at(add(p, normal)).is_none()
    }

    // allow a step of relief in ground and rock, but keep dressed walls planar
    fn patch_at(&self, p: Position, shape: Surface) -> Option<Surface> {
        if shape == Surface::Soil {
            return Some(shape);
        }
        if shape != Surface::Rock {
            return None;
        }
        for y in -2..=2 {
            for z in -2..=2 {
                for x in -2..=2 {
                    if self
                        .at(add(p, [x, y, z]))
                        .is_some_and(|b| b.shape == Surface::Built)
                    {
                        return None;
                    }
                }
            }
        }
        Some(shape)
    }
}

#[derive(Clone, Copy)]
struct Plane {
    normal: Position,
    u: Position,
    v: Position,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Span {
    Panel,
    Beam(Position),
    Small,
}

impl Plane {
    fn directions(self) -> [Position; 4] {
        [self.u, neg(self.u), self.v, neg(self.v)]
    }

    // count the connected face and its filled squares in an 11 by 11 window
    // this favors a broad wall over a long ledge through the same block
    fn score(self, faces: &Faces, start: Position) -> (usize, Span) {
        const SIDE: usize = 11;
        let mut seen = [[false; SIDE]; SIDE];
        let mut queue = VecDeque::from([(start, SIDE / 2, SIDE / 2)]);
        seen[SIDE / 2][SIDE / 2] = true;
        let mut count = 0;
        let mut squares = 0;
        let mut along_u = true;
        let mut along_v = true;
        let mut low = start[1];
        let mut high = low;
        while let Some((p, a, b)) = queue.pop_front() {
            count += 1;
            along_u &= b == SIDE / 2;
            along_v &= a == SIDE / 2;
            low = low.min(p[1]);
            high = high.max(p[1]);
            for (step, da, db) in [
                (self.u, 1, 0),
                (neg(self.u), -1, 0),
                (self.v, 0, 1),
                (neg(self.v), 0, -1),
            ] {
                let i = a.wrapping_add_signed(da);
                let j = b.wrapping_add_signed(db);
                let next = add(p, step);
                if i < SIDE && j < SIDE && !seen[i][j] && faces.exposed(next, self.normal) {
                    seen[i][j] = true;
                    queue.push_back((next, i, j));
                }
            }
        }
        for rows in seen.windows(2) {
            for col in 1..SIDE {
                if rows.iter().all(|row| row[col] && row[col - 1]) {
                    squares += 1;
                }
            }
        }
        if self.normal == Y && self.u[1] != 0 && (high - low < 2 || squares == 0) {
            return (0, Span::Small);
        }
        let span = if squares >= 3 {
            Span::Panel
        } else if count >= 4 && (along_u || along_v) {
            Span::Beam(if along_u { self.u } else { self.v })
        } else {
            Span::Small
        };
        (count + 4 * squares, span)
    }

    // a one-block fringe belongs to a face, but cannot bridge it to another wing
    fn supported(self, faces: &Faces, p: Position) -> bool {
        let here = |q| faces.exposed(q, self.normal);
        [self.u, neg(self.u)].into_iter().any(|a| {
            here(add(p, a))
                && [self.v, neg(self.v)]
                    .into_iter()
                    .any(|b| here(add(p, b)) && here(add(add(p, a), b)))
        })
    }

    fn follow(self, faces: &Faces, start: Position, span: Span, wand: Wand) -> Targets {
        let vol = faces.work.volume;
        let mut targets = Targets::new(vol);
        targets.insert(vol.bounds.offset(start));
        let mut queue = VecDeque::from([start]);
        let axis = self.normal.iter().position(|&n| n != 0).unwrap();
        let relief = faces.patch.is_some();
        let depths = [[0; 3], self.normal, neg(self.normal)];
        while let Some(p) = queue.pop_front() {
            if !relief && p != start {
                match span {
                    Span::Panel if !self.supported(faces, p) => continue,
                    Span::Beam(_) if self.supported(faces, p) => continue,
                    _ => {}
                }
            }
            for step in self.directions() {
                if !relief
                    && let Span::Beam(axis) = span
                    && step != axis
                    && step != neg(axis)
                {
                    continue;
                }
                for &depth in &depths[..if relief { 3 } else { 1 }] {
                    let delta = add(step, depth);
                    let q = add(p, delta);
                    if !allowed(delta, wand)
                        || (relief && q[axis].abs_diff(start[axis]) > 1)
                        || !faces.exposed(q, self.normal)
                    {
                        continue;
                    }
                    let key = vol.bounds.offset(q);
                    if !targets.contains(key) {
                        if targets.count == wand.limit {
                            targets.truncated = true;
                            return targets;
                        }
                        targets.insert(key);
                        queue.push_back(q);
                    }
                    break;
                }
            }
        }
        targets
    }
}

// narrow pinnacles taper on multiple sides, often meeting along block edges
// abandon this probe if it runs into a larger roof or a long ridge
fn pinnacle(faces: &Faces, start: Position, broad: bool, wand: Wand) -> Option<Targets> {
    if faces.at(add(start, neg(Y))).is_none()
        || [X, neg(X), Z, neg(Z)]
            .iter()
            .filter(|&&dir| faces.at(add(start, dir)).is_some())
            .count()
            > usize::from(!broad)
    {
        return None;
    }
    let mut list = vec![start];
    let mut seen = BTreeSet::from([start]);
    let mut head = 0;
    let mut min = start;
    let mut max = start;
    while let Some(&p) = list.get(head) {
        head += 1;
        for x in -1i32..=1 {
            for y in -1i32..=1 {
                for z in -1i32..=1 {
                    let delta = [x, y, z];
                    let q = add(p, delta);
                    if x.abs() + y.abs() + z.abs() > 2
                        || !allowed(delta, wand)
                        || seen.contains(&q)
                        || !faces.at(q).is_some_and(|b| b.accepted && b.related)
                    {
                        continue;
                    }
                    for axis in 0..3 {
                        min[axis] = min[axis].min(q[axis]);
                        max[axis] = max[axis].max(q[axis]);
                    }
                    if list.len() >= 256
                        || max[1] - min[1] > 16
                        || [0, 2].iter().any(|&i| max[i] - min[i] >= 5)
                    {
                        return None;
                    }
                    seen.insert(q);
                    list.push(q);
                }
            }
        }
    }
    let (bottom, top) = (min[1], max[1]);
    if top - bottom < 2 {
        return None;
    }
    if allowed(Y, wand) {
        for i in 0..list.len() {
            let mut q = list[i];
            if q[1] == top {
                loop {
                    q = add(q, Y);
                    if !faces.at(q).is_some_and(|b| b.accepted && b.post) {
                        break;
                    }
                    if q[1] - bottom > 16 || list.len() >= 256 {
                        return None;
                    }
                    list.push(q);
                }
            }
        }
    }
    let vol = faces.work.volume;
    let mut targets = Targets::new(vol);
    targets.truncated = list.len() > wand.limit as usize;
    for p in list.into_iter().take(wand.limit as usize) {
        targets.insert(vol.bounds.offset(p));
    }
    Some(targets)
}

pub(super) fn select(work: &Work, seed: u32, wand: Wand, hit: Option<Position>) -> Targets {
    let v = work.volume;
    let start = v.bounds.point(seed);
    let state = &v.palette[work.cells[seed as usize] as usize];
    let group = family(state);
    let palette = v
        .palette
        .iter()
        .map(|s| Block {
            shape: surface(s),
            accepted: work.accepts(&s.name),
            related: family(s) == group,
            post: s.id().ends_with("_wall")
                || s.id().ends_with("_fence")
                || matches!(
                    s.id(),
                    "iron_bars" | "lightning_rod" | "chain" | "iron_chain"
                ),
        })
        .collect();
    let mut faces = Faces {
        work,
        palette,
        patch: None,
    };
    faces.patch = faces.patch_at(start, surface(state));
    let mut best = None;
    let mut strength = (false, 0);
    let mut span = Span::Small;
    let mut consider = |plane: Plane| {
        if !faces.exposed(start, plane.normal) {
            return;
        }
        let (score, shape) = plane.score(&faces, start);
        // a real face pick disambiguates corners, unless only a tiny edge is exposed
        let riser = plane.normal == Y && plane.u[1] == 1 && hit == Some(add(neg(plane.u), Y));
        let rank = ((hit == Some(plane.normal) || riser) && score >= 5, score);
        if rank > strength {
            best = Some(plane);
            strength = rank;
            span = shape;
        }
    };
    for (n, u, v) in [(Y, X, Z), (X, Y, Z), (Z, X, Y)] {
        for normal in [n, neg(n)] {
            consider(Plane { normal, u, v });
        }
    }
    if faces.patch.is_none() {
        for (along, v) in [(X, Z), (Z, X)] {
            for up in [along, neg(along)] {
                consider(Plane {
                    normal: Y,
                    u: add(up, Y),
                    v,
                });
            }
        }
        if let Some(cap) = pinnacle(&faces, start, span == Span::Panel, wand) {
            return cap;
        }
    }
    if let Some(plane) = best {
        return plane.follow(&faces, start, span, wand);
    }
    // a partial block can be picked through the gap in an adjacent model
    let mut single = Targets::new(v);
    single.insert(seed);
    single
}
