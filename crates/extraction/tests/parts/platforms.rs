use super::{Bounds, Selection, Volume, Wand, Work, check, roofs::roof, volume, work};

fn check_deck(v: &Volume, top: i32, edge: i32) {
    let b = v.bounds;
    let cells = v.expand();
    let selection = Selection::new(v);
    let w = work(v, &cells, &selection);
    for x in -edge..=edge {
        for z in -edge..=edge {
            let found = w
                .wand_face(b.offset([x, top, z]), Wand::default(), Some([0, 1, 0]))
                .unwrap();
            check(&w, &found, |[x, y, z]| {
                y == top && x.abs().max(z.abs()) <= edge
            });
        }
    }
}

#[test]
fn flat_decks_include_their_borders_even_when_raised() {
    // a log or a closed hatch can be part of a deck even if it is not a roof tile
    for (name, properties) in [
        ("oak_log", &[("axis", "x")][..]),
        ("oak_log", &[("axis", "y")]),
        ("stripped_oak_log", &[("axis", "z")]),
        ("oak_wood", &[("axis", "z")]),
        ("stripped_oak_wood", &[("axis", "y")]),
        ("oak_leaves", &[("persistent", "true")]),
        ("oak_door", &[("half", "lower"), ("open", "false")]),
        ("oak_fence_gate", &[("open", "false")]),
        ("iron_trapdoor", &[("half", "top"), ("open", "false")]),
        ("oak_trapdoor", &[("half", "top"), ("open", "false")]),
        ("glass_pane", &[]),
        ("oak_fence", &[]),
        ("iron_bars", &[]),
        ("oak_slab", &[("type", "top")]),
        ("oak_slab", &[("type", "bottom")]),
        ("oak_planks", &[]),
        ("stone_bricks", &[]),
        ("glass", &[]),
    ] {
        for raised in [false, true] {
            let b = Bounds::from_corners([-5, -5], [5, 5], 0, 3);
            let mut v = volume(b, |[x, y, z]| {
                let d = x.abs().max(z.abs());
                match y {
                    0 if raised => "stone",
                    1 if !raised => "air",
                    1 | 2 if d == 4 => name,
                    1 | 2 if d < 4 => "oak_planks",
                    _ => "air",
                }
            });
            let border = v.palette.iter_mut().find(|s| s.id() == name).unwrap();
            for &(key, value) in properties {
                border.properties.insert(key.into(), value.into());
            }
            v.validate().unwrap();
            check_deck(&v, 2, 4);
        }
    }
}

#[test]
fn signs_on_the_rim_stay_separate_from_the_planks() {
    let b = Bounds::from_corners([-4, -4], [4, 4], 0, 0);
    let mut v = volume(b, |[x, _, z]| {
        if x.abs().max(z.abs()) == 4 {
            "oak_sign"
        } else {
            "oak_planks"
        }
    });
    let sign = v.palette.iter_mut().find(|s| s.id() == "oak_sign").unwrap();
    sign.properties.insert("rotation".into(), "0".into());
    v.validate().unwrap();
    check_deck(&v, 0, 3);
    let cells = v.expand();
    let selection = Selection::new(&v);
    let w = work(&v, &cells, &selection);
    let found = w
        .wand_face(b.offset([4, 0, 0]), Wand::default(), Some([0, 1, 0]))
        .unwrap();
    check(&w, &found, |[x, _, z]| x.abs().max(z.abs()) == 4);
}

#[test]
fn beams_and_a_closed_hatch_do_not_split_the_floor() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 0);
    for (beams, grid, hatch) in [
        (true, false, false),
        (false, false, true),
        (true, true, true),
    ] {
        let mut v = volume(b, |[x, _, z]| {
            if hatch && x == 0 && z == 0 {
                "oak_trapdoor"
            } else if beams && x.rem_euclid(3) == 1 || grid && z.rem_euclid(3) == 1 {
                "oak_log"
            } else {
                "oak_planks"
            }
        });
        for state in &mut v.palette {
            match state.id() {
                "oak_trapdoor" => {
                    state.properties.insert("half".into(), "top".into());
                    state.properties.insert("open".into(), "false".into());
                }
                "oak_log" => {
                    state.properties.insert("axis".into(), "z".into());
                }
                _ => {}
            }
        }
        v.validate().unwrap();
        check_deck(&v, 0, 5);
    }
}

#[test]
fn the_log_rim_of_a_roof_terrace_belongs_to_the_flat_top() {
    let b = Bounds::from_corners([-7, -7], [7, 7], 0, 6);
    let mut v = roof(b, |[x, y, z]| {
        let radius = x.abs().max(z.abs());
        match radius {
            0..=2 if y == 4 => "spruce_planks",
            3 if y == 4 => "spruce_log",
            4.. if y == 7 - radius => "tread",
            _ => "air",
        }
    });
    let log = v
        .palette
        .iter_mut()
        .find(|s| s.id() == "spruce_log")
        .unwrap();
    log.properties.insert("axis".into(), "y".into());
    v.validate().unwrap();
    check_deck(&v, 4, 3);
}

#[test]
fn a_flat_crown_covering_one_quarter_of_the_sample_is_a_platform() {
    let b = Bounds::from_corners([-4, -4], [4, 4], 0, 6);
    let crown = |x, z| (-2..=1).contains(&x) && (-2..=2).contains(&z);
    let top = |x: i32, z: i32| {
        if crown(x, z) {
            4
        } else if x.abs().max(z.abs()) <= 3 {
            3
        } else {
            2
        }
    };
    // the crown has 20 positions. removing one outer corner leaves 80 tiles
    for (corner, edge, platform) in [
        (true, "spruce_planks", false),
        (false, "spruce_planks", true),
        (false, "tread", true),
        (false, "inverted", true),
        (false, "lower", false),
        (false, "upper", true),
    ] {
        let v = roof(b, |[x, y, z]| match (x, z) {
            (4, 4) if !corner => "air",
            (1, 2) if y == 4 => edge,
            _ if y == top(x, z) => "spruce_planks",
            _ => "air",
        });
        let cells = v.expand();
        let s = Selection::new(&v);
        let w = work(&v, &cells, &s);
        for x in -2..=1 {
            for z in -2..=2 {
                let found = w
                    .wand_face(b.offset([x, 4, z]), Wand::default(), Some([0, 1, 0]))
                    .unwrap();
                let count = if platform {
                    20
                } else if corner {
                    81
                } else {
                    80
                };
                assert_eq!(found.count(), count, "corner {corner}, edge {edge}");
                check(&w, &found, |[x, y, z]| {
                    y == top(x, z) && (corner || [x, z] != [4, 4]) && (!platform || crown(x, z))
                });
            }
        }
    }
}

fn terrace(
    width: i32,
    length: i32,
    steps: i32,
    step: &'static str,
    hole: impl Fn(i32, i32) -> bool,
) -> Volume {
    let b = Bounds::from_corners(
        [-steps, -steps],
        [width + steps - 1, length + steps - 1],
        0,
        steps + 1,
    );
    roof(b, |[x, y, z]| {
        let d = 0.max(-x).max(-z).max(x + 1 - width).max(z + 1 - length);
        if d == 0 && !hole(x, z) && y <= steps {
            "spruce_planks"
        } else if d > 0 && y == steps - d {
            step
        } else {
            "air"
        }
    })
}

#[test]
fn the_middle_and_every_edge_use_the_same_quarter_of_the_roof() {
    // one row for each orientation. with four steps a 7x7 top covers less
    // than a quarter of 15x15. 8x8 is exactly a quarter of 16x16
    for (width, length, steps, platform) in [
        (3, 7, 2, true),
        (7, 3, 2, true),
        (4, 6, 2, true),
        (6, 4, 2, true),
        (4, 7, 2, true),
        (7, 4, 2, true),
        (5, 5, 2, true),
        (6, 6, 2, true),
        (7, 7, 2, true),
        (7, 7, 4, false),
        (8, 8, 4, true),
        (12, 12, 4, true),
        // 60 of 13x17, even though the full 13x20 would be too large
        (5, 12, 4, true),
        (12, 5, 4, true),
        // keeping all 17 columns in view gives 51 top tiles out of 187
        (17, 3, 4, true),
        (3, 17, 4, true),
    ] {
        let v = terrace(width, length, steps, "spruce_planks", |_, _| false);
        let b = v.bounds;
        let cells = v.expand();
        let s = Selection::new(&v);
        let w = work(&v, &cells, &s);
        for x in 0..width {
            for z in 0..length {
                let found = w
                    .wand_face(b.offset([x, steps, z]), Wand::default(), Some([0, 1, 0]))
                    .unwrap();
                // below a quarter, preserve the four picks that already gave the flat top
                let already_level = matches!((x, z), (1 | 5, 1 | 5));
                check(&w, &found, |[x, y, z]| {
                    if platform || already_level {
                        y == steps && (0..width).contains(&x) && (0..length).contains(&z)
                    } else {
                        // on the small dome each lower course is a square ring
                        let radius = (x - 3).abs().max((z - 3).abs());
                        y == 4 - (radius - 3).max(0)
                    }
                });
            }
        }
    }
}

#[test]
fn disabling_down_keeps_the_level_edge_of_a_terrace() {
    let v = terrace(3, 7, 2, "spruce_planks", |_, _| false);
    let cells = v.expand();
    let s = Selection::new(&v);
    let w = work(&v, &cells, &s);
    let mut options = Wand::default();
    options.directions[2] = false;
    for edge in [0, 2] {
        // the slope cannot descend, so keep its seven level planks
        let seed = v.bounds.offset([edge, 2, 3]);
        let picked = w.wand_face(seed, options, Some([0, 1, 0])).unwrap();
        check(&w, &picked, |[x, y, z]| {
            x == edge && y == 2 && (0..7).contains(&z)
        });
    }
}

#[test]
fn a_pick_on_the_stairs_stays_on_its_slope() {
    let v = terrace(6, 6, 3, "tread", |_, _| false);
    let b = v.bounds;
    let s = Selection::new(&v);
    let cells = v.expand();
    let w = work(&v, &cells, &s);
    // one edge of the platform and three courses, each two tiles wider
    for x in 0..6 {
        let found = w
            .wand_face(b.offset([x, 2, -1]), Wand::default(), Some([0, 1, 0]))
            .unwrap();
        check(&w, &found, |[x, y, z]| {
            z <= 0 && y == 3 + z && (z..=5 - z).contains(&x)
        });
    }
}

#[test]
fn a_platform_follows_the_exposed_deck_and_obeys_the_wand_options() {
    let b = Bounds::from_corners([-4, -4], [4, 4], 0, 6);
    let crown = |x, z: i32| (-2..=1).contains(&x) && z.abs() <= 3;
    let top = |x: i32, z| {
        if crown(x, z) {
            4
        } else if x.abs() == 4 {
            2
        } else {
            3
        }
    };
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (0, 4, 1) => "glass",
        (0, 5, 1) => "oak_leaves",
        _ if y == top(x, z) => "spruce_planks",
        _ => "air",
    });
    let cells = v.expand();
    let s = Selection::new(&v);
    let mut w = work(&v, &cells, &s);
    for x in -2..=1 {
        for z in -3..=3 {
            let found = w
                .wand_face(b.offset([x, 4, z]), Wand::default(), Some([0, 1, 0]))
                .unwrap();
            let picked_glass = [x, z] == [0, 1];
            check(&w, &found, |[x, y, z]| {
                y == 4 && crown(x, z) && (picked_glass || [x, z] != [0, 1])
            });
        }
    }
    let seed = b.offset([0, 4, 0]);
    let pick = |w: &Work, options| w.wand_face(seed, options, Some([0, 1, 0])).unwrap();
    let mut options = Wand::default();
    let limited = pick(
        &w,
        Wand {
            limit: 20,
            ..options
        },
    );
    assert_eq!(limited.count(), 20);
    assert!(limited.truncated());
    options.directions[0] = false;
    // without a westward step the search cannot go around the covered skylight.
    // the single tile beside it is a fringe, not a bridge to the other side
    check(&w, &pick(&w, options), |[x, y, z]| {
        y == 4 && x >= 0 && crown(x, z) && z <= x
    });
    w.filter = "minecraft:spruce_planks";
    check(&w, &pick(&w, Wand::default()), |[x, y, z]| {
        y == 4 && crown(x, z) && [x, z] != [0, 1]
    });
}

#[test]
fn the_center_can_lie_in_a_hole_or_outside_an_l_shaped_platform() {
    for end in [7, 11] {
        let hole = |x, z| (4..=end).contains(&x) && (4..=end).contains(&z);
        let top = |x, z| (0..12).contains(&x) && (0..12).contains(&z) && !hole(x, z);
        let v = terrace(12, 12, 4, "spruce_planks", hole);
        let b = v.bounds;
        let s = Selection::new(&v);
        let cells = v.expand();
        let mut w = work(&v, &cells, &s);
        let mut cut = b;
        cut.max[0] = 6;
        for section in [b, cut] {
            w.bounds = section;
            for x in 0..=section.max[0].min(11) {
                for z in 0..12 {
                    if !top(x, z) {
                        continue;
                    }
                    let found = w
                        .wand_face(b.offset([x, 4, z]), Wand::default(), Some([0, 1, 0]))
                        .unwrap();
                    check(&w, &found, |[x, y, z]| {
                        y == 4 && x <= section.max[0] && top(x, z)
                    });
                }
            }
        }
    }
}
#[test]
fn a_large_roof_still_obeys_the_preview_limit() {
    let v = terrace(65, 65, 4, "spruce_planks", |_, _| false);
    let b = v.bounds;
    let s = Selection::new(&v);
    let cells = v.expand();
    let w = work(&v, &cells, &s);
    for seed in [[0, 4, 0], [64, 4, 0], [0, 4, 64], [64, 4, 64], [32, 4, 32]] {
        for limit in [4096, 65 * 65] {
            let found = w
                .wand_face(
                    b.offset(seed),
                    Wand {
                        limit,
                        ..Wand::default()
                    },
                    Some([0, 1, 0]),
                )
                .unwrap();
            assert_eq!(found.count(), limit);
            assert_eq!(found.truncated(), limit < 65 * 65);
            assert!(found.keys().all(|k| b.point(k)[1] == 4));
        }
    }
}

#[test]
fn the_top_row_of_a_thick_wall_belongs_to_the_clicked_side() {
    for axis in [0, 2] {
        let b = Bounds::from_corners([-10, -10], [10, 10], 0, 8);
        for thickness in [2, 3] {
            let v = volume(b, |p| {
                if (0..thickness).contains(&p[axis]) && p[1] < 7 {
                    "stone_bricks"
                } else {
                    "air"
                }
            });
            let s = Selection::new(&v);
            let cells = v.expand();
            let w = work(&v, &cells, &s);
            for (edge, sign) in [(0, -1), (thickness - 1, 1)] {
                let mut hit = [0; 3];
                hit[axis] = sign;
                for y in [3, 6] {
                    let mut seed = [0, y, 0];
                    seed[axis] = edge;
                    for face in [Some(hit), Some([0, -1, 0]), None] {
                        let found = w.wand_face(b.offset(seed), Wand::default(), face).unwrap();
                        check(&w, &found, |p| p[1] < 7 && p[axis] == edge);
                    }
                }
            }
        }
    }
}

#[test]
fn a_riser_at_the_edge_of_a_flat_platform_still_picks_the_vertical_face() {
    let b = Bounds::from_corners([-10, 0], [10, 7], 0, 8);
    for edge in ["spruce_planks", "tread"] {
        let v = roof(b, |[x, y, z]| match (x, y, z) {
            (0, 6, 0) => edge,
            (_, 0..=6, _) => "spruce_planks",
            _ => "air",
        });
        let cells = v.expand();
        let s = Selection::new(&v);
        let w = work(&v, &cells, &s);
        let found = w
            .wand_face(b.offset([0, 6, 0]), Wand::default(), Some([0, 0, -1]))
            .unwrap();
        check(&w, &found, |[_, y, z]| y <= 6 && z == 0);
    }
}

#[test]
fn a_side_pick_on_the_platform_edge_includes_the_stair_courses() {
    let v = terrace(6, 6, 3, "tread", |_, _| false);
    let b = v.bounds;
    let s = Selection::new(&v);
    let cells = v.expand();
    let w = work(&v, &cells, &s);
    for x in 0..6 {
        let found = w
            .wand_face(b.offset([x, 3, 0]), Wand::default(), Some([0, 0, -1]))
            .unwrap();
        check(&w, &found, |[x, y, z]| {
            z <= 0 && y == 3 + z && (z..=5 - z).contains(&x)
        });
    }
}
