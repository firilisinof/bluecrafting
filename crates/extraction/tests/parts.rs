#[path = "parts/faces.rs"]
mod faces;
#[path = "parts/platforms.rs"]
mod platforms;
#[path = "parts/roofs.rs"]
mod roofs;
mod support;

use blueprint::{Bounds, Class, Position, Selection, Volume};
use extraction::{
    history::Edit,
    tools::{Combine, Match, Targets, Wand, Work},
};
use support::volume;

fn work<'a>(v: &'a Volume, cells: &'a [u16], s: &'a Selection) -> Work<'a> {
    Work {
        volume: v,
        cells,
        selection: s,
        bounds: v.bounds,
        revealed: false,
        filter: "",
    }
}

#[track_caller]
fn check(w: &Work, targets: &Targets, expected: impl Fn(Position) -> bool) {
    let b = w.volume.bounds;
    for k in 0..b.volume() {
        let p = b.point(k);
        assert_eq!(targets.contains(k), expected(p), "at {p:?}");
    }
    assert!(!targets.truncated());
}

#[track_caller]
fn check_pick(
    v: &Volume,
    start: Position,
    face: Option<Position>,
    expected: impl Fn(Position) -> bool,
) {
    let cells = v.expand();
    let selection = Selection::new(v);
    let w = work(v, &cells, &selection);
    let picked = w
        .wand_face(v.bounds.offset(start), Wand::default(), face)
        .unwrap();
    check(&w, &picked, expected);
}

#[test]
fn mixed_facade_stops_at_a_corner_thin_link_and_hidden_backing() {
    let b = Bounds::from_corners([-5, -1], [10, 5], 0, 7);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (-2, 2, 2) => "glass",
        (-3..=1, 3, 2) => "bricks",
        (-4..=2 | 6..=9, 1..=5, 1..=2) | (2, 1..=5, 0) => "stone",
        (3..=5, 3, 2) => "iron_bars",
        _ => "air",
    });
    let cells = v.expand();
    let mut s = Selection::new(&v);
    s.set_suggestion(b.offset([0, 2, 2]), Class::Terrain, false);
    let mut w = work(&v, &cells, &s);
    let seed = b.offset([-1, 3, 2]);
    let front = |[x, y, z]: Position| {
        z == 2 && (1..=5).contains(&y) && ((-4..=2).contains(&x) || x == 3 && y == 3)
    };
    check(&w, &w.wand(seed, Wand::default()).unwrap(), |p| {
        front(p) && p != [0, 2, 2]
    });
    w.revealed = true;
    check(&w, &w.wand(seed, Wand::default()).unwrap(), front);
    w.bounds.min[0] = -2;
    let mut options = Wand::default();
    options.directions[3] = false;
    check(&w, &w.wand(seed, options).unwrap(), |p| {
        front(p) && p[0] >= -2 && p[1] <= 3
    });
    w.filter = "minecraft:bricks";
    check(&w, &w.wand(seed, options).unwrap(), |[x, y, z]| {
        (-2..=1).contains(&x) && y == 3 && z == 2
    });
    assert!(w.wand(b.offset([-2, 2, 2]), options).is_err());
    options.limit = 4;
    assert!(!w.wand(seed, options).unwrap().truncated());
    options.limit = 3;
    let small = w.wand(seed, options).unwrap();
    assert!(small.truncated());
    assert_eq!(small.count(), 3);
    assert!(small.contains(seed));
}

#[test]
fn pitched_roof_follows_both_materials_without_crossing_the_ridge() {
    let b = Bounds::from_corners([-7, -5], [7, 5], 0, 9);
    let v = volume(b, |[x, y, z]| {
        if y == 7 - x.abs() && z.abs() < 5 {
            if z == 0 { "copper_block" } else { "bricks" }
        } else if y == 0 {
            "grass_block"
        } else {
            "air"
        }
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    for side in [-1, 1] {
        let seed = b.offset([side * 4, 3, 0]);
        for up in [true, false] {
            let mut opts = Wand::default();
            opts.directions[3] = up;
            for normal in [None, Some([0, 1, 0]), Some([side, 0, 0])] {
                check(
                    &w,
                    &w.wand_face(seed, opts, normal).unwrap(),
                    |[x, y, z]| side * x >= 0 && y == 7 - x.abs() && z.abs() < 5 && (up || y <= 3),
                );
            }
        }
    }
}

#[test]
fn field_follows_one_step_of_relief_and_stops_before_a_wall_or_deeper_shelf() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 6);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (4, 1..=5, _) => "bricks",
        (_, 0, _) => "stone",
        (..=-4, 1..=4, _) => "dirt",
        (..=-2, 1..=3, _) => "podzol",
        (_, 1..=2, 0) => "coarse_dirt",
        (_, 1..=2, _) => "grass_block",
        (_, 3, 1) => "short_grass",
        _ => "air",
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let seed = b.offset([0, 2, 0]);
    check(&w, &w.wand(seed, Wand::default()).unwrap(), |[x, y, _]| {
        (-3..=3).contains(&x) && y == if x <= -2 { 3 } else { 2 }
    });
    let mut options = Wand::default();
    options.directions[3] = false;
    check(&w, &w.wand(seed, options).unwrap(), |[x, y, _]| {
        (-1..=3).contains(&x) && y == 2
    });
}

#[test]
fn a_tapered_spire_keeps_its_posts_but_leaves_the_roof_below() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 12);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (_, 0, _) => "bricks",
        (0, 6, 0) => "dark_oak_fence",
        (0, 7, 0) => "iron_bars",
        (0, 1..=5, 0) | (1, 1..=3, 0) | (2, 1, 0) | (-1, 1..=3, 0) | (-2, 1, 0) => "stone_bricks",
        _ => "air",
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let seed = b.offset([0, 5, 0]);
    let t = w.wand(seed, Wand::default()).unwrap();
    check(&w, &t, |p| p[1] > 0 && cells[b.offset(p) as usize] != 0);
}

#[test]
fn edits_combine_disjoint_picks_then_apply_and_undo_once() {
    let b = Bounds::from_corners([-5, -5], [5, 5], -1, 1);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (-2..=2, 0, -2..=2) => {
            if x == z {
                "cobblestone"
            } else {
                "oak_planks"
            }
        }
        (4, 0, -1..=1) => "glass",
        _ => "air",
    });
    let cells = v.expand();
    let mut s = Selection::new(&v);
    s.set_override(b.offset([0, 0, 1]), Some(true));
    let before = s.bytes().to_owned();
    let w = work(&v, &cells, &s);
    let floor = w.wand(b.offset([0, 0, 0]), Wand::default()).unwrap();
    let glass = w.wand(b.offset([4, 0, 0]), Wand::default()).unwrap();
    let center = w
        .wand(
            b.offset([0, 0, 0]),
            Wand {
                mode: Match::Block,
                ..Default::default()
            },
        )
        .unwrap();
    check(&w, &floor, |[x, y, z]| {
        y == 0 && x.abs() <= 2 && z.abs() <= 2
    });
    let inside = w.shrink(&floor).unwrap();
    check(&w, &inside, |[x, y, z]| {
        y == 0 && x.abs() < 2 && z.abs() < 2
    });
    assert!(w.shrink(&center).is_err());
    assert!(
        w.grow(
            &inside,
            Wand {
                limit: 20,
                ..Default::default()
            }
        )
        .is_err()
    );
    let grown = w.grow(&inside, Wand::default()).unwrap();
    assert_eq!(grown.count(), 21);
    assert_eq!(w.shrink(&grown).unwrap().words(), inside.words());
    assert_eq!(w.shrink(&glass).unwrap().count(), 1);
    assert!(floor.combine(&glass, Combine::Add, 27).is_err());
    assert!(floor.combine(&floor, Combine::Subtract, 28).is_err());
    assert!(floor.combine(&glass, Combine::Subtract, 28).is_err());
    let both = floor.combine(&glass, Combine::Add, 28).unwrap();
    assert_eq!(both.count(), 28);
    let final_set = both.combine(&center, Combine::Subtract, 28).unwrap();
    assert_eq!(final_set.count(), 27);
    assert_eq!(s.bytes(), before);
    let edit = Edit::new(&s, &final_set, Some(false)).unwrap();
    edit.apply(&mut s, true);
    assert_eq!(s.occupied(&v).unwrap().count, 1);
    assert!(s.included(b.offset([0, 0, 0])));
    edit.apply(&mut s, false);
    assert_eq!(s.bytes(), before);
}

#[test]
fn growth_respects_sections_visibility_directions_and_materials() {
    let b = Bounds::from_corners([-2, -2], [2, 2], -2, 2);
    let v = volume(b, |p| if p == [1, 0, 0] { "glass" } else { "stone" });
    let cells = v.expand();
    let mut s = Selection::new(&v);
    s.set_override(b.offset([0, 0, -1]), Some(false));
    let mut w = work(&v, &cells, &s);
    w.bounds.min[1] = 0;
    w.filter = "minecraft:stone";
    let seed = w
        .wand(
            b.offset([0, 0, 0]),
            Wand {
                mode: Match::Block,
                ..Default::default()
            },
        )
        .unwrap();
    let mut opts = Wand::default();
    opts.directions[3] = false;
    check(&w, &w.grow(&seed, opts).unwrap(), |p| {
        matches!(p, [0, 0, 0] | [-1, 0, 0] | [0, 0, 1])
    });
    w.revealed = true;
    w.filter = "";
    check(&w, &w.grow(&seed, opts).unwrap(), |[x, y, z]| {
        y == 0 && x.abs() + z.abs() <= 1
    });
}

#[test]
fn the_clicked_face_distinguishes_two_walls_at_the_same_corner() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 6);
    let v = volume(b, |[x, y, z]| {
        if y <= 5 && (x == 0 && z <= 0 || z == 0 && x <= 0) {
            "bricks"
        } else {
            "air"
        }
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    for axis in [0, 2] {
        let mut normal = [0; 3];
        normal[axis] = 1;
        let t = w
            .wand_face(b.offset([0, 2, 0]), Wand::default(), Some(normal))
            .unwrap();
        check(&w, &t, |p| p[axis] == 0 && p[2 - axis] <= 0 && p[1] <= 5);
    }
}

#[test]
fn exposed_pillar_stops_at_the_first_full_band() {
    let b = Bounds::from_corners([-5, -1], [5, 1], 0, 12);
    let v = volume(b, |[x, y, z]| {
        if z == 0 && (x == 0 || y <= 3) {
            "bricks"
        } else {
            "air"
        }
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let t = w
        .wand_face(b.offset([0, 10, 0]), Wand::default(), Some([0, 0, 1]))
        .unwrap();
    check(&w, &t, |[x, y, z]| x == 0 && z == 0 && y >= 3);
}

#[test]
fn an_edge_connected_spire_keeps_its_posts_and_ignores_corner_contacts() {
    let b = Bounds::from_corners([-3, -3], [3, 3], 0, 7);
    let stone = |[x, y, z]: Position| match y {
        2..=5 => x == 0 && z == 0,
        0..=1 => (x == 0 || z == 0) && x.abs() + z.abs() == 2 - y,
        _ => false,
    };
    let v = volume(b, |p| match p {
        [0, 6, 0] => "oak_fence",
        [0, 7, 0] => "iron_bars",
        [1, 6, 1] => "stone_bricks",
        [_, 1, _] if stone(p) => "mossy_stone_bricks",
        _ if stone(p) => "stone_bricks",
        _ => "air",
    });
    let cells = v.expand();
    let mut s = Selection::new(&v);
    let seed = b.offset([0, 5, 0]);
    let w = work(&v, &cells, &s);
    let shape = |p: Position| stone(p) || matches!(p, [0, 6..=7, 0]);
    let mut options = Wand {
        limit: 14,
        ..Default::default()
    };
    let full = w.wand(seed, options).unwrap();
    check(&w, &full, shape);
    assert_eq!(full.count(), 14);
    options.limit = 13;
    let clipped = w.wand(seed, options).unwrap();
    assert!(clipped.truncated());
    assert_eq!(clipped.count(), 13);
    assert!(clipped.keys().all(|k| full.contains(k)));
    options.directions[3] = false;
    check(&w, &w.wand(seed, options).unwrap(), stone);
    options.directions[3] = true;
    options.directions[1] = false;
    check(&w, &w.wand(seed, options).unwrap(), |p| {
        shape(p) && p[0] <= 0
    });
    s.set_suggestion(b.offset([1, 1, 0]), Class::Terrain, false);
    let mut w = work(&v, &cells, &s);
    check(&w, &w.wand(seed, Wand::default()).unwrap(), |p| {
        shape(p) && p[0] <= 0
    });
    w.revealed = true;
    w.filter = "minecraft:stone_bricks";
    check(&w, &w.wand(seed, Wand::default()).unwrap(), |p| {
        stone(p) && p[1] >= 2
    });
}

#[test]
fn nearby_construction_flattens_a_rock_pick_but_soil_still_follows_its_terraces() {
    let b = Bounds::from_corners([-4, -4], [4, 4], -2, 4);
    for bed in ["stone", "dirt"] {
        for beam in [[0, 2, 2], [0, -2, -2], [0, 3, 2]] {
            let top = |x: i32| if x.abs() > 1 { 1 } else { 0 };
            let v = volume(b, |p| {
                if p == beam {
                    "bricks"
                } else if p[1] <= top(p[0]) {
                    bed
                } else {
                    "air"
                }
            });
            let cells = v.expand();
            let s = Selection::new(&v);
            let w = work(&v, &cells, &s);
            let seed = b.offset([0, 0, 0]);
            let found = w.wand_face(seed, Wand::default(), Some([0, 1, 0])).unwrap();
            let flat = bed == "stone" && beam[1].abs() == 2;
            check(&w, &found, |[x, y, _]| y == top(x) && (!flat || y == 0));
        }
    }
}

#[test]
fn adding_a_truncated_pick_keeps_the_warning_and_counts_the_overlap_once() {
    let b = Bounds::from_corners([0, 0], [39, 0], 0, 0);
    let v = volume(b, |_| "bricks");
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let group = w.rectangle([0, 0, 0], [32, 0, 0]).unwrap();
    // select the last nine blocks. the tenth match is outside the limit
    let tail = w
        .wand(
            39,
            Wand {
                mode: Match::Material,
                limit: 9,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(tail.truncated());
    for (a, b) in [(&tail, &group), (&group, &tail)] {
        for limit in [0, 39, 1_000_001] {
            assert!(a.combine(b, Combine::Add, limit).is_err());
        }
        let all = a.combine(b, Combine::Add, 40).unwrap();
        assert_eq!(all.count(), 40);
        assert!(all.truncated());
        assert_eq!(all.keys().collect::<Vec<_>>(), (0..40).collect::<Vec<_>>());
        assert!(all.combine(a, Combine::Add, 40).is_err());
    }
    let rest = group.combine(&tail, Combine::Subtract, 40).unwrap();
    assert_eq!(rest.count(), 31);
    assert!(rest.truncated());
    assert_eq!(rest.keys().collect::<Vec<_>>(), (0..31).collect::<Vec<_>>());
    assert_eq!(group.count(), 33);
    assert!(!group.truncated());
    assert_eq!(tail.count(), 9);
    let other = volume(Bounds::from_corners([0, 0], [0, 0], 0, 0), |_| "bricks");
    assert!(
        group
            .combine(&Targets::new(&other), Combine::Add, 40)
            .unwrap_err()
            .contains("same crop")
    );
}

#[test]
fn grow_and_shrink_one_block_beams_in_each_direction() {
    let b = Bounds::from_corners([-2, -2], [2, 2], -2, 2);
    let v = volume(b, |_| "bricks");
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let origin = [0, 0, 0];
    let seed = w.rectangle(origin, origin).unwrap();
    for (dir, step) in [
        [-1, 0, 0],
        [1, 0, 0],
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
    ]
    .into_iter()
    .enumerate()
    {
        let options = Wand {
            directions: std::array::from_fn(|i| i == dir),
            limit: 3,
            ..Default::default()
        };
        let pair = w.grow(&seed, options).unwrap();
        assert_eq!(pair.count(), 2);
        assert!(pair.contains(b.offset(step)));
        assert!(w.shrink(&pair).is_err());
        let beam = w.grow(&pair, options).unwrap();
        assert_eq!(beam.count(), 3);
        assert!(beam.contains(b.offset(step.map(|n| 2 * n))));
        assert!(
            w.grow(&beam, options)
                .unwrap_err()
                .contains("No matching neighbors")
        );
        let center = w.shrink(&beam).unwrap();
        assert_eq!(center.keys().collect::<Vec<_>>(), [b.offset(step)]);
    }
}
