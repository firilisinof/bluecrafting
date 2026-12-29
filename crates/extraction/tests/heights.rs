mod support;

use blueprint::{BOTTOM, Bounds, Decoration, State, TOP, Volume};
use extraction::suggest_heights;
use support::volume;

fn sample(bounds: Bounds, block: fn(i32, i32, i32) -> &'static str) -> Volume {
    support::volume(bounds, |[x, y, z]| block(x, y, z))
}

fn footprint() -> Bounds {
    Bounds::from_corners([-5, -5], [5, 5], 0, 0)
}

#[test]
fn grade_ignores_ravines_and_an_unrelated_underground_room() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (0, 0, _) => "stone_bricks",
            (0, 1..=4, _) => "air",
            (_, 8, _) => "sculk_sensor",
            (4, 25..=63, _) => "air",
            (_, ..=60, _) => "stone",
            (_, 61..=62, _) => "dirt",
            (_, 63, _) => "grass_block",
            (-2..=2, 64..=68, -2..=2) => "oak_planks",
            (-3..=3, 69, -3..=3) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([63, 69]));
}

#[test]
fn basement_walls_keep_their_stone_floor_across_tile_and_section_boundaries() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (-1..=1, -8..=13, -1..=1) if x != 0 || z != 0 => "stone_bricks",
            (0, -8..=13, 0) => "air",
            (_, ..=4, _) => "stone",
            (_, 5, _) if x < 0 => "grass_block",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-9, 13]));
}

#[test]
fn tight_stone_room_keeps_its_floor_and_roof() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (-4..=4, 82..=88, -4..=4) => "air",
            (_, ..=89, _) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([81, 89]));
}

#[test]
fn only_polygon_columns_and_anchored_decorations_extend_the_heights() {
    let shape = [[-5, -5], [5, -5], [-5, 5]];
    let range = suggest_heights(footprint(), &shape, |b| {
        let mut v = sample(b, |x, y, z| match (x, y, z) {
            (2, BOTTOM..=TOP, 2) => "gold_block",
            (_, ..=70, _) => "dirt",
            (0, 110, 0) => "oak_planks",
            _ => "air",
        });
        for (x, z, level) in [(0, 0, 120), (1, 1, 199)] {
            if b.contains([x, level, z]) {
                v.decorations.push(Decoration {
                    id: "art".into(),
                    kind: "minecraft:painting".into(),
                    position: [x as f64 + 0.5, level as f64, z as f64 + 0.5],
                    anchor: [x, level, z],
                    rotation: [0.; 2],
                    details: Default::default(),
                });
            }
        }
        Ok(v)
    });
    assert_eq!(range, Ok([110, 120]));
}

#[test]
fn lone_blocks_and_empty_or_invalid_footprints() {
    let one = Bounds::from_corners([1, 1], [1, 1], 0, 0);
    for expected in [BOTTOM, TOP] {
        assert_eq!(
            suggest_heights(one, &[], |b| {
                let mut v = sample(b, |_, _, _| "air");
                v.palette.push(State {
                    name: "minecraft:stone".into(),
                    properties: Default::default(),
                });
                let id = b.sections().offset([0, expected.div_euclid(16), 0]);
                let i = b.section(id).offset([1, expected, 1]);
                v.sections[id as usize][i as usize] = 1;
                Ok(v)
            }),
            Ok([expected, expected])
        );
    }
    assert!(
        suggest_heights(one, &[], |b| Ok(sample(b, |_, _, _| "air")))
            .unwrap_err()
            .contains("No blocks")
    );
    let huge = Bounds::from_corners([0, 0], [65536, 0], 0, 0);
    assert!(
        suggest_heights(huge, &[], |_| panic!())
            .unwrap_err()
            .contains("4,096")
    );
    assert!(suggest_heights(one, &[[0, 0]], |_| panic!()).is_err());
    let wide = Bounds::from_corners([0, 0], [1023, 1023], 0, 0);
    assert_eq!(
        suggest_heights(wide, &[], |b| {
            assert_eq!(b.size(), [128, 384, 128]);
            Err("Cancelled".into())
        }),
        Err("Cancelled".into())
    );
}

#[test]
fn an_unrelated_room_cannot_continue_a_basement_at_the_same_level() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (1, 0..=14, 0) | (1..=4, 0, 0) | (4, -4..=0, 0) => "bricks",
            (-4, -22..=0, 0) => "cobblestone",
            (_, ..=9, _) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-5, 14]));
}

#[test]
fn no_ground_in_a_void_keeps_isolated_layers() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |_, y, _| match y {
            -2 | 4 => "oak_planks",
            1 => "bedrock",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-2, 4]));
}

#[test]
fn only_stone_under_the_connected_basement_extends_the_crop() {
    // the wall steps sideways at the bottom. a separate room ends at the same height
    for (stone_x, bottom) in [(-4, 0), (4, -1), (2, -1)] {
        let range = suggest_heights(footprint(), &[], |b| {
            Ok(support::volume(b, |[x, y, z]| match (x, y, z) {
                (4, 1..=7, 0) | (2..=4, 0, 0) | (-4, 0..=2, 0) => "bricks",
                (_, -1, 0) if x == stone_x => "stone",
                (_, ..=6, _) => "dirt",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([bottom, 7]), "stone under x = {stone_x}");
    }
}

#[test]
fn the_lower_fifth_counts_supported_columns_once() {
    // the first of five columns sets grade, but the second of six does
    for (width, expected) in [(1, 0), (5, 0), (6, 1), (10, 1), (11, 2)] {
        let footprint = Bounds::from_corners([0, 0], [width - 1, 0], 0, 0);
        let range = suggest_heights(footprint, &[], |b| {
            Ok(volume(b, |[x, y, _]| match y - x {
                -10..=-7 => "stone",
                -3..=-1 => "dirt",
                0 => "farmland",
                3..=5 => "stone",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([expected, width + 4]), "{width} columns");
    }
}

#[test]
fn follow_a_one_block_step_and_then_a_floor_in_each_direction() {
    let area = Bounds::from_corners([-5, -5], [5, 5], 0, 0);
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        for entry in [6, 7] {
            let range = suggest_heights(area, &[], |b| {
                Ok(volume(b, |[x, y, z]| {
                    let along = x * dx + z * dz;
                    let on_line = x * dz == z * dx;
                    match (along, y) {
                        (0, level) if on_line && level == entry => "bricks",
                        (1..=4, 5) | (4, -2..=4) if on_line => "oak_planks",
                        (4, -3) if on_line => "stone",
                        (_, -8..=6) => "dirt",
                        _ => "air",
                    }
                }))
            });
            assert_eq!(range, Ok([-3, entry]), "{dx}, {dz} at {entry}");
        }
    }
}

#[test]
fn the_last_column_does_not_step_into_the_first_on_the_next_row() {
    let area = Bounds::from_corners([0, 0], [8, 2], 0, 0);
    for (entry, room) in [([0, 1], [8, 0]), ([8, 1], [0, 2])] {
        let range = suggest_heights(area, &[], |b| {
            Ok(volume(b, |[x, y, z]| match [x, z] {
                p if p == entry && y == 6 => "bricks",
                p if p == room && (-4..=5).contains(&y) => "cobblestone",
                _ if y <= 6 => "dirt",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([6, 6]), "entry at {entry:?}");
    }
}

#[test]
fn negative_tile_seams_are_clipped_to_the_footprint() {
    let bounds = Bounds::from_corners([-129, -1], [0, 0], 0, 0);
    let mut reads = Vec::new();
    let range = suggest_heights(bounds, &[], |b| {
        reads.push(b);
        Ok(volume(b, |position| match position {
            [-129, -2, -1] | [0, 3, 0] => "oak_planks",
            _ => "air",
        }))
    });
    let mut tiles = Vec::new();
    for z in [-1, 0] {
        for [west, east] in [[-129, -129], [-128, -1], [0, 0]] {
            tiles.push(Bounds::from_corners([west, z], [east, z], BOTTOM, TOP));
        }
    }
    assert_eq!(reads, tiles);
    assert_eq!(range, Ok([-2, 3]));
    let wrong = Bounds::from_corners([1, 1], [1, 1], BOTTOM, TOP);
    assert!(
        suggest_heights(bounds, &[], |_| Ok(volume(wrong, |_| "stone")))
            .unwrap_err()
            .contains("outline changed")
    );
}

#[test]
fn tree_heights_count_towards_the_top_and_leave_the_soil_at_grade() {
    let b = Bounds::from_corners([0, 0], [0, 0], 0, 0);
    let result = suggest_heights(b, &[], |tile| {
        Ok(volume(tile, |[_, y, _]| match y {
            -3..=0 => "dirt",
            1..=4 => "oak_log",
            5 => "oak_leaves",
            _ => "air",
        }))
    });
    assert_eq!(result, Ok([0, 5]));
}

#[test]
fn a_wall_can_start_at_the_world_ceiling_or_end_at_the_world_floor() {
    let area = Bounds::from_corners([2, 4], [4, 6], 0, 0);
    for grade in [BOTTOM + 6, TOP] {
        let range = suggest_heights(area, &[], |b| {
            Ok(volume(b, |[x, y, z]| {
                if x == 3 && z == 5 && (grade - 6..=grade).contains(&y) {
                    "bricks"
                } else if y <= grade {
                    "dirt"
                } else {
                    "air"
                }
            }))
        });
        assert_eq!(range, Ok([grade - 6, grade]), "grade {grade}");
    }
}

#[test]
fn a_cave_feature_cannot_join_a_surface_wall_to_a_separate_room() {
    let area = Bounds::from_corners([1, 1], [5, 5], 0, 0);
    for (bridge, expected) in [
        ("air", 4),
        ("stone", 4),
        ("sculk_sensor", 4),
        ("bubble_column", 4),
        ("large_amethyst_bud", 4),
        ("cobblestone", -1),
    ] {
        let range = suggest_heights(area, &[], |b| {
            Ok(volume(b, |p| match p {
                // Another wall on the same level as the gap is too far to connect.
                [1, 3, 1] | [3, 0..=2 | 4, 3] => "bricks",
                [3, 3, 3] => bridge,
                [3, -1, 3] => "stone",
                [_, ..=4, _] => "dirt",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([expected, 4]), "{bridge}");
    }
}

#[test]
fn a_polygon_never_reads_a_tile_wholly_outside_the_outline() {
    let area = Bounds::from_corners([-2, -2], [1, 1], 0, 0);
    let shape = [[-2, -2], [1, -2], [-2, 1]];
    let mut reads = Vec::new();
    let range = suggest_heights(area, &shape, |b| {
        reads.push(b);
        Ok(volume(b, |p| match p {
            [1, 2, -2] | [-2, 7, 1] => "bricks",
            [1, 15, -1] => "stone",
            _ => "air",
        }))
    });
    let tiles = [([-2, -2], [-1, -1]), ([0, -2], [1, -1]), ([-2, 0], [-1, 1])]
        .map(|(a, b)| Bounds::from_corners(a, b, BOTTOM, TOP));
    assert_eq!(reads, tiles);
    assert_eq!(range, Ok([2, 7]));
}

#[test]
fn a_basement_can_reach_either_end_of_an_eight_by_eight_footprint() {
    // one row beyond the southwest corner would start a second word of columns
    let area = Bounds::from_corners([0, 0], [7, 7], 0, 0);
    for edge in [0, 7] {
        let range = suggest_heights(area, &[], |b| {
            Ok(volume(b, |[x, y, z]| match (x, y) {
                (0, -2..=0) if z == edge => "bricks",
                (0, -3) if z == edge => "stone",
                (_, ..=0) => "dirt",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([-3, 0]), "row {edge}");
    }
}

#[test]
fn a_distant_building_cannot_connect_a_buried_wall_to_grade() {
    let area = Bounds::from_corners([0, 0], [6, 6], 0, 0);
    for (entrance, bottom) in [(false, 0), (true, -2)] {
        let range = suggest_heights(area, &[], |b| {
            Ok(volume(b, |p| match p {
                [0, 0 | 1, 0] | [3..=4, -2..=-1, 3] => "bricks",
                [3, 0, 3] if entrance => "bricks",
                [_, ..=0, _] => "dirt",
                _ => "air",
            }))
        });
        assert_eq!(range, Ok([bottom, 1]), "entrance {entrance}");
    }
}
