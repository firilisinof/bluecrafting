// polygon corners refer to block centers, with both edges and vertices included
use blueprint::{Bounds, Class, Selection, Volume};

pub type Point = [i32; 2];
pub const LIMIT: usize = 256;

pub fn corners(points: &[Point]) -> Option<[Point; 2]> {
    let first = *points.first()?;
    let (mut lo, mut hi) = (first, first);
    for p in points {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    Some([lo, hi])
}

fn side([x, z]: Point, [u, v]: Point, [a, b]: Point) -> i64 {
    i64::from(u - x) * i64::from(b - z) - i64::from(v - z) * i64::from(a - x)
}

fn between(a: Point, b: Point, p: Point) -> bool {
    (0..2).all(|i| (a[i].min(b[i])..=a[i].max(b[i])).contains(&p[i]))
}

fn cross(a: Point, b: Point, c: Point, d: Point) -> bool {
    let [p, q, r, s] = [side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b)];
    (p.signum() * q.signum() < 0 && r.signum() * s.signum() < 0)
        || (p == 0 && between(a, b, c))
        || (q == 0 && between(a, b, d))
        || (r == 0 && between(c, d, a))
        || (s == 0 && between(c, d, b))
}

pub fn validate(bounds: Bounds, points: &[Point]) -> Result<(), &'static str> {
    bounds.validate()?;
    let n = points.len();
    if n < 3 {
        return Err("Choose at least three corners.");
    }
    if n > LIMIT {
        return Err("Use at most 256 corners. Undo the last point.");
    }
    let [lo, hi] = corners(points).unwrap();
    if Bounds::from_corners(lo, hi, bounds.min[1], bounds.max[1]) != bounds {
        return Err("The outline does not match the crop.");
    }
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let c = points[(i + 2) % n];
        if a == b || side(a, b, c) == 0 && !between(a, c, b) {
            return Err("Choose distinct corners without doubling back.");
        }
        for j in i + 2..n {
            if j + 1 == n && i == 0 {
                continue;
            }
            if cross(a, b, points[j], points[(j + 1) % n]) {
                return Err("The outline crosses itself. Undo the last point.");
            }
        }
    }
    Ok(())
}

pub fn mask(bounds: Bounds, points: &[Point]) -> Result<Vec<bool>, &'static str> {
    validate(bounds, points)?;
    let [w, _, d] = bounds.size();
    let plane = w * d;
    let [x0, _, z0] = bounds.min;
    let mut inside = vec![false; plane as usize];
    let mut crossings = Vec::with_capacity(points.len());
    for z in z0..=bounds.max[2] {
        let row = (z - z0) as usize * w as usize;
        let mut fill = |a: i32, b: i32| {
            if a <= b {
                inside[row + (a - x0) as usize..=row + (b - x0) as usize].fill(true);
            }
        };
        crossings.clear();
        for (i, &p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            let ([x, a], [u, b]) = if p[1] <= q[1] { (p, q) } else { (q, p) };
            if z == a && a == b {
                fill(x.min(u), x.max(u));
            } else if z == b {
                // local maxima are skipped by the half-open crossing test below
                fill(u, u);
            } else if (a..b).contains(&z) {
                let den = i64::from(b - a);
                let num = i64::from(x - x0) * den + i64::from(u - x) * i64::from(z - a);
                crossings.push((num, den));
            }
        }
        crossings.sort_unstable_by(|&(a, b), &(c, d)| (a * d).cmp(&(c * b)));
        for &[(a, b), (c, d)] in crossings.as_chunks::<2>().0 {
            fill(x0 + ((a + b - 1) / b) as i32, x0 + (c / d) as i32);
        }
    }
    Ok(inside)
}

pub fn selection(volume: &Volume, points: &[Point]) -> Result<Selection, &'static str> {
    let bounds = volume.bounds;
    let inside = mask(bounds, points)?;
    let plane = inside.len() as u32;
    let mut s = Selection::new(volume);
    for start in (0..bounds.volume()).step_by(plane as usize) {
        for (i, &keep) in inside.iter().enumerate() {
            if !keep {
                s.set_suggestion(start + i as u32, Class::Unassessed, true);
            }
        }
    }
    for (i, d) in volume.decorations.iter().enumerate() {
        if !d.attached() && !inside[(bounds.offset(d.anchor) % plane) as usize] {
            s.set_suggestion(volume.decoration_key(i), Class::Unassessed, true);
        }
    }
    Ok(s)
}
