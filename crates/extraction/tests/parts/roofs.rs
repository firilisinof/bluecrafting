use super::{Bounds, Class, Position, Selection, Volume, Wand, check, volume, work};

pub(super) fn roof(b: Bounds, block: impl Fn(Position) -> &'static str) -> Volume {
    let mut v = volume(b, block);
    for s in &mut v.palette {
        let (name, key, value) = match s.id() {
            "lower" => ("spruce_slab", "type", "bottom"),
            "upper" => ("spruce_slab", "type", "top"),
            "tread" => ("spruce_stairs", "half", "bottom"),
            "inverted" => ("spruce_stairs", "half", "top"),
            _ => continue,
        };
        s.name = format!("minecraft:{name}");
        s.properties.insert(key.into(), value.into());
    }
    v.validate().unwrap();
    v
}

#[test]
fn shallow_slopes_in_all_four_directions_stop_at_the_ridge_and_eaves() {
    for axis in [0, 2] {
        for mixed in [true, false] {
            let b = Bounds::from_corners([-8, -8], [8, 8], -6, 4);
            let tile = |p: Position| {
                p[axis].abs() <= 7 && p[2 - axis].abs() <= 4 && p[1] == 2 - (p[axis].abs() + 1) / 2
            };
            let v = roof(b, |p| {
                if tile(p) {
                    let top = p[axis] % 2 != 0;
                    match (mixed && p[2 - axis] == 1, top) {
                        (true, false) => "tread",
                        (true, true) => "inverted",
                        (false, false) => "lower",
                        (false, true) => "upper",
                    }
                } else if p[axis].abs() == 8 && p[1] == -2 {
                    "oak_trapdoor"
                } else if p[1] < -2 && p[axis].abs() == 6 {
                    "stone_bricks"
                } else {
                    "air"
                }
            });
            let cells = v.expand();
            let sel = Selection::new(&v);
            let w = work(&v, &cells, &sel);
            for side in [-1, 1] {
                for step in 1..=7 {
                    let mut p = [1, 2 - (step + 1) / 2, 1];
                    p[axis] = side * step;
                    let mut face = [0, 0, 0];
                    face[axis] = side;
                    for hit in [Some([0, 1, 0]), Some(face), None] {
                        let found = w.wand_face(b.offset(p), Wand::default(), hit).unwrap();
                        check(&w, &found, |q| tile(q) && q[axis] * side >= 0);
                    }
                }
            }
        }
    }
}

#[test]
fn steep_roof_includes_exposed_risers_from_the_top_or_the_side() {
    let b = Bounds::from_corners([-6, -5], [6, 5], -4, 10);
    for stacked in [false, true] {
        let tile = |[x, y, z]: Position| {
            let dy = 10 - 2 * x.abs() - y;
            x.abs() <= 5 && z.abs() <= 3 && (dy == 0 || stacked && dy == 1)
        };
        let v = roof(b, |p| {
            if tile(p) {
                if p[1] % 2 == 0 {
                    "tread"
                } else {
                    "spruce_planks"
                }
            } else if p[1] < -1 && p[0].abs() == 4 {
                "bricks"
            } else {
                "air"
            }
        });
        let cells = v.expand();
        let sel = Selection::new(&v);
        let w = work(&v, &cells, &sel);
        for side in [-1, 1] {
            for y in (if stacked { 3 } else { 4 })..=4 {
                for hit in [Some([side, 0, 0]), Some([0, 1, 0]), None] {
                    let seed = b.offset([3 * side, y, 0]);
                    check(&w, &w.wand_face(seed, Wand::default(), hit).unwrap(), |p| {
                        tile(p) && p[0] * side >= 0
                    });
                }
            }
        }
    }
}

#[test]
fn dome_keeps_its_opening_and_respects_limits_directions_sections_and_hidden_tiles() {
    let b = Bounds::from_corners([-7, -7], [7, 7], -2, 8);
    let tile = |[x, y, z]: Position| {
        let r = x.abs().max(z.abs());
        r > 0 && r <= 5 && x.abs() + z.abs() <= 8 && y == 5 - r / 2
    };
    let v = roof(b, |p| {
        if tile(p) {
            if p[0].abs().max(p[2].abs()) % 2 != 0 {
                "lower"
            } else {
                "spruce_planks"
            }
        } else if p == [2, 5, 0] {
            "oak_leaves"
        } else if p[0].abs().max(p[2].abs()) == 6 && p[1] <= 2 {
            "bricks"
        } else {
            "air"
        }
    });
    let cells = v.expand();
    let mut sel = Selection::new(&v);
    let start = b.offset([1, 5, 0]);
    let hidden = b.offset([3, 4, 0]);
    sel.set_suggestion(hidden, Class::Terrain, false);
    let mut w = work(&v, &cells, &sel);
    let run = |opts| w.wand(start, opts).unwrap();
    check(&w, &run(Wand::default()), |p| {
        tile(p) && b.offset(p) != hidden
    });
    let mut opts = Wand {
        limit: 5,
        ..Wand::default()
    };
    let limited = run(opts);
    assert_eq!(limited.count(), 5);
    assert!(limited.truncated() && limited.contains(start));
    opts.limit = 4096;
    opts.directions[0] = false;
    assert!(run(opts).keys().all(|k| b.point(k)[0] >= 1));
    w.revealed = true;
    w.bounds.min[2] = -3;
    check(&w, &w.wand(start, Wand::default()).unwrap(), |p| {
        tile(p) && p[2] >= -3
    });
    w.filter = "minecraft:spruce_slab";
    assert!(
        w.wand(start, Wand::default())
            .unwrap()
            .keys()
            .all(|k| v.palette[cells[k as usize] as usize].id() == "spruce_slab")
    );
}

#[test]
fn fence_gates_leave_a_continuous_wall_without_joining_it() {
    let b = Bounds::from_corners([-2, -2], [3, 2], 0, 6);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (0..=1, 0..=6, 0) => "stone_bricks",
        (0, 3, 1) | (2, 3, 0) => "oak_fence_gate",
        _ => "air",
    });
    let cells = v.expand();
    let sel = Selection::new(&v);
    let w = work(&v, &cells, &sel);
    let t = w
        .wand_face(b.offset([1, 4, 0]), Wand::default(), Some([0, 0, 1]))
        .unwrap();
    check(&w, &t, |[x, _, z]| (0..=1).contains(&x) && z == 0);
}

#[test]
fn a_low_plinth_does_not_turn_the_floor_into_a_dome() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 2);
    let v = volume(b, |[x, y, z]| {
        if y == 0 || y == 1 && x.abs() <= 1 && z.abs() <= 1 {
            "bricks"
        } else {
            "air"
        }
    });
    let sel = Selection::new(&v);
    let cells = v.expand();
    let w = work(&v, &cells, &sel);
    for seed in [[0, 1, 0], [2, 0, 0]] {
        let t = w
            .wand_face(b.offset(seed), Wand::default(), Some([0, 1, 0]))
            .unwrap();
        check(&w, &t, |[x, y, z]| {
            seed[1] == y && (x.abs() <= 1 && z.abs() <= 1) == (y == 1)
        });
    }
}

#[test]
fn steps_on_four_sides_stay_separate_from_a_platform_indoors_and_out() {
    let b = Bounds::from_corners([-7, -7], [7, 7], 0, 11);
    for covered in [false, true] {
        for (top, step) in [
            ("lower", "tread"),
            ("spruce_planks", "inverted"),
            ("spruce_planks", "tread"),
        ] {
            let v = roof(b, |[x, y, z]| {
                let r = x.abs().max(z.abs());
                if covered && y == 11 {
                    "glass"
                } else if r <= 4 && y == 3 {
                    top
                } else if r <= 4 && y < 3 {
                    "spruce_planks"
                } else if (5..=7).contains(&r) && y == 7 - r {
                    step
                } else {
                    "air"
                }
            });
            let cells = v.expand();
            let sel = Selection::new(&v);
            let w = work(&v, &cells, &sel);
            for p in [[0, 3, 0], [4, 3, -4], [2, 3, 0], [-4, 3, 1]] {
                let selected = w
                    .wand_face(b.offset(p), Wand::default(), Some([0, 1, 0]))
                    .unwrap();
                check(&w, &selected, |[x, y, z]| {
                    y == 3 && x.abs().max(z.abs()) <= 4
                });
            }
        }
    }
}

#[test]
fn the_top_courses_of_a_long_low_gable_still_belong_to_their_slopes() {
    // one row of upper slabs and two rows of upright stairs share the top quarter
    for axis in [0, 2] {
        let b = Bounds::from_corners([-11, -11], [11, 11], 0, 6);
        let on_roof = |p: Position| p[axis].abs() <= 4 && p[1] == 4 - p[axis].abs() / 2;
        let v = roof(b, |p| {
            if !on_roof(p) {
                "air"
            } else if p[axis] % 2 == 0 {
                "upper"
            } else {
                "tread"
            }
        });
        let cells = v.expand();
        let s = Selection::new(&v);
        let w = work(&v, &cells, &s);
        for side in [-1, 1] {
            for along in [-10, 0, 10] {
                let mut seed = [0, 4, 0];
                seed[axis] = side;
                seed[2 - axis] = along;
                let found = w
                    .wand_face(b.offset(seed), Wand::default(), Some([0, 1, 0]))
                    .unwrap();
                check(&w, &found, |p| on_roof(p) && p[axis] * side >= 0);
            }
        }
    }
}

#[test]
fn the_narrow_ridge_of_an_oblong_hip_roof_keeps_the_two_long_slopes_separate() {
    for axis in [0, 2] {
        let b = Bounds::from_corners([-13, -13], [13, 13], 0, 6);
        let drop = |p: Position| p[axis].abs().max(p[2 - axis].abs() - 9);
        let v = volume(b, |p| {
            if drop(p) <= 4 && p[1] == 4 - drop(p) {
                "bricks"
            } else {
                "air"
            }
        });
        let cells = v.expand();
        let s = Selection::new(&v);
        let w = work(&v, &cells, &s);
        for side in [-1, 1] {
            let mut seed = [0, 3, 0];
            seed[axis] = side;
            let found = w
                .wand_face(b.offset(seed), Wand::default(), Some([0, 1, 0]))
                .unwrap();
            check(&w, &found, |p| {
                p[axis] * side == drop(p) && p[1] == 4 - drop(p)
            });
        }
    }
}

#[test]
fn a_stepped_hip_roof_keeps_the_clicked_slope_at_the_corner_and_end_eaves() {
    let b = Bounds::from_corners([-5, -5], [5, 9], -10, 0);
    let distance = |x: i32, z: i32| x.abs().max(-z).max(z - 4);
    let v = roof(b, |[x, y, z]| {
        let d = distance(x, z);
        if y != -(d / 2) {
            "air"
        } else if d % 2 == 0 {
            "spruce_planks"
        } else {
            "tread"
        }
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);

    // each course is two tiles wide. the corner meets a long slope,
    // the middle of either end meets the shorter triangular face
    for end in [-5, 9] {
        for x in [-5i32, 0, 5] {
            let found = w
                .wand_face(b.offset([x, -2, end]), Wand::default(), Some([0, 1, 0]))
                .unwrap();
            let side = x.signum();
            check(&w, &found, |[x, y, z]| {
                let along = if side != 0 {
                    x * side
                } else if end < 0 {
                    -z
                } else {
                    z - 4
                };
                along >= 0 && y == -(along / 2) && y == -(distance(x, z) / 2)
            });
        }
    }
}
