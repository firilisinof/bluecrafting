use blueprint::{Bounds, Position, Selection};

use super::{Cell, Cell::*, detect, support};

fn check(bounds: Bounds, block: impl Fn(Position) -> Cell) {
    let v = support::volume(bounds, |p| match block(p) {
        Build(id) | Outside(id) => id,
        Air => "air",
    });
    let result = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
    for k in 0..bounds.volume() {
        let p = bounds.point(k);
        match block(p) {
            Build(id) => assert!(result.included(k), "lost {id} at {p:?}"),
            Outside(id) => assert!(!result.included(k), "extra {id} at {p:?}"),
            Air => {}
        }
    }
}

fn platform(wet: bool, thickness: i32, width: i32, length: i32, edges: u8) {
    let north = if edges & 1 == 0 { -4 } else { -length / 2 };
    let south = if edges & 2 == 0 {
        4
    } else {
        length - 1 - length / 2
    };
    let bounds = Bounds::from_corners([-11, -10], [11, 10], -5, 10);
    check(bounds, |[x, y, z]| {
        let deck = x.abs() <= 7 && (north..=south).contains(&z);
        let post = (0..width).contains(&(x + 1)) && (0..length).contains(&(z + length / 2));
        if deck && y == thickness + 3 && (z == north || z == south) {
            Build("andesite_wall")
        } else if post && (-2..=2).contains(&y) || deck && (3..=2 + thickness).contains(&y) {
            Build("stone")
        } else if y <= -3 {
            Outside("stone")
        } else if wet && y <= 0 {
            Outside(if x.abs() >= 9 { "dirt" } else { "water" })
        } else {
            Air
        }
    });
}

#[test]
fn deck_with_overhang_and_flush_ends_stops_at_the_bed() {
    for edges in 0..=3 {
        for wet in [false, true] {
            for thickness in [1, 4] {
                for (width, length) in [(1, 1), (2, 3), (3, 2), (4, 7)] {
                    platform(wet, thickness, width, length, edges);
                }
            }
        }
    }
}

#[test]
fn walls_with_doorways_still_hold_the_floor() {
    let bounds = Bounds::from_corners([-11, -10], [11, 10], -4, 9);
    for radius in [3, 5, 7] {
        for width in 0..=3 {
            check(bounds, |[x, y, z]| {
                let r = x.abs().max(z.abs());
                let gap = z == radius && y <= 2 && (0..width).contains(&(x + width / 2));
                if r <= radius && (y == 0 || y == 6) || r == radius && (1..6).contains(&y) && !gap {
                    Build("stone")
                } else if y < 0 {
                    Outside("stone")
                } else if y == 0 {
                    Outside("grass_block")
                } else {
                    Air
                }
            });
        }
    }
}

#[test]
fn buried_floors_leave_the_underlying_rock_behind() {
    for floor in ["stone", "stone_bricks", "oak_planks"] {
        for bed in [1, 2, 4, 8] {
            let b = Bounds::from_corners([-11, -10], [11, 10], -4 - bed, 10);
            check(b, |[x, y, z]| {
                let radius = x.abs().max(z.abs());
                match y {
                    -4 if radius <= 6 => Build(floor),
                    2 if radius <= 6 => Build("bricks"),
                    -3..=1 if radius == 6 => Build("stone_bricks"),
                    -3..=1 if radius < 6 => Air,
                    ..=-1 => Outside("stone"),
                    0..=3 => Outside("dirt"),
                    4 => Outside("grass_block"),
                    _ => Air,
                }
            });
        }
    }
}

#[test]
fn inlet_reaches_a_deeper_bed_past_seagrass_and_stops_under_a_fall() {
    let b = Bounds::from_corners([-8, -10], [8, 10], -5, 6);
    check(b, |[x, y, z]| match (x, y, z) {
        (0, 1..=4, 0) => Build("water"),
        (-2..=2, -3..=-1, -4..=2) => Outside("water"),
        (-1..=1, 0, -7) => Outside("seagrass"),
        (-1..=1, 0, ..=-5) | (-5..=5, 0, -4..=4) => Outside("water"),
        (_, ..=0, _) => Outside("dirt"),
        _ => Air,
    });
}
