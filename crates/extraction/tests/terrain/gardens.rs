use super::{Bounds, Class, Selection, detect, support};

fn center(cell: impl Fn([i32; 3]) -> &'static str) -> Class {
    let v = support::volume(Bounds::from_corners([-5, -5], [5, 5], -2, 2), cell);
    let s = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
    s.class(v.bounds.offset([0, 0, 0]))
}

#[test]
fn planting_strips_need_both_a_level_path_and_a_built_border() {
    // a dirt strip runs to the path, with paving or a wall along its edge
    for border in [
        "none",
        "slab",
        "paving",
        "fence",
        "low wall",
        "wall",
        "opposite walls",
    ] {
        for surface in ["dirt_path", "grass_block", "sand"] {
            let actual = center(|[x, y, z]| match (x, y, z) {
                (_, ..=-1, _) => "stone",
                (0, 1, 0) if border == "slab" => "stone_brick_slab",
                (0, 1, 1) if border == "paving" => "stone_bricks",
                (0, 1, 1) if border == "fence" => "oak_fence",
                (0, 1, 1) if border == "low wall" => "cobblestone_wall",
                (0, 0, 1) if border == "wall" => "bricks",
                (0, 1, -3 | 3) if border == "opposite walls" => "bricks",
                (3, 0, 0) => surface,
                (_, 0, _) => "dirt",
                _ => "air",
            });
            let expected = if border != "none" && surface == "dirt_path" {
                Class::Uncertain
            } else {
                Class::Terrain
            };
            assert_eq!(actual, expected, "border {border}, surface {surface}");
        }
    }
}

#[test]
fn a_strip_stops_at_a_break_or_a_change_in_height() {
    for (p, material) in [
        ([1, 0, 0], "sand"),
        ([1, 0, 0], "air"),
        ([3, 1, 0], "dirt_path"),
    ] {
        let c = center(|pos| match pos {
            _ if pos == p => material,
            [_, ..=-1, _] => "stone",
            [0, 1, 0] => "stone_brick_slab",
            [3, 0, 0] if p[1] == 0 => "dirt_path",
            [_, 0, _] => "grass_block",
            _ => "air",
        });
        assert_eq!(c, Class::Terrain, "{p:?} {material}");
    }
}

#[test]
fn courtyard_retains_sand_and_path_but_a_lone_border_only_protects_the_path() {
    for surface in ["sand", "dirt_path", "moss_block"] {
        for border in ["none", "beside", "above", "enclosed"] {
            let actual = center(|[x, y, z]| match (x, y, z) {
                (_, ..=-1, _) => "stone",
                (0, 0, 0) => surface,
                (0, 0, 1) if border == "beside" => "stone_bricks",
                (0, 1, 0) if border == "above" => "bricks",
                (-3 | 3, 1, -3..=3) | (-2..=2, 1, -3 | 3) if border == "enclosed" => "bricks",
                (_, 0, _) => "dirt",
                _ => "air",
            });
            let protected = border == "enclosed" || (border != "none" && surface == "dirt_path");
            let expected = if protected {
                Class::Uncertain
            } else {
                Class::Terrain
            };
            assert_eq!(actual, expected, "border {border}, surface {surface}");
        }
    }
}

#[test]
fn an_exposed_moss_facing_needs_two_neighbors_or_masonry_directly_above() {
    // keep the facing on a wall and exclude the loose moss beside the path
    for (left, right, front, cap, walk, expected) in [
        ("bricks", "stone", "air", "air", true, Class::Uncertain),
        ("stone", "stone", "air", "air", true, Class::Uncertain),
        ("bricks", "sand", "air", "air", true, Class::Terrain),
        ("bricks", "stone", "dirt", "air", true, Class::Terrain),
        ("sand", "sand", "air", "bricks", true, Class::Uncertain),
        ("sand", "sand", "air", "air", true, Class::Terrain),
        ("stone", "stone", "air", "air", false, Class::Terrain),
    ] {
        let c = center(|pos| match pos {
            [_, ..=-1, _] => "stone",
            [0, 0, 0] => "moss_block",
            [-1, 0, 0] => left,
            [1, 0, 0] => right,
            [0, 0, -1] => front,
            [0, 1, 0] => cap,
            [2, 1, 0] if walk => "stone_bricks",
            [_, 0, _] => "sand",
            _ => "air",
        });
        assert_eq!(c, expected, "{left} {right} {front} {cap} walk={walk}");
    }
}

#[test]
fn stone_facing_next_to_soil_or_air_needs_a_nearby_structure() {
    // A row of three stones or a course above can continue the facing.
    for (end, cap, continuous) in [
        ("stone", "air", true),
        ("sand", "air", false),
        ("sand", "stone", true),
    ] {
        for front in ["dirt", "air", "sand"] {
            for walk in [true, false] {
                let c = center(|pos| match pos {
                    [_, ..=-1, _] => "sand",
                    [-1..=0, 0, 0] => "stone",
                    [1, 0, 0] => end,
                    [0, 1, 0] => cap,
                    [0, 0, -1] => front,
                    [2, 1, 0] if walk => "stone_bricks",
                    [_, 0, _] => "sand",
                    _ => "air",
                });
                let expected = if continuous && walk && front != "sand" {
                    Class::Uncertain
                } else {
                    Class::Terrain
                };
                assert_eq!(c, expected, "{end} {cap} {front} walk={walk}");
            }
        }
    }
}

#[test]
fn a_shallow_footing_on_dirt_continues_up_or_sideways_into_masonry() {
    for (above, beside, expected) in [
        ("sand", "sand", Class::Terrain),
        ("sand", "bricks", Class::Uncertain),
        ("sand", "stone", Class::Uncertain),
        ("stone", "sand", Class::Uncertain),
    ] {
        let c = center(|pos| match pos {
            [0, -1, 0] => "dirt",
            [0, 0, 0] => "stone",
            [0, 1, 0] => above,
            [1, 0, 0] => beside,
            [_, ..=1, _] => "sand",
            _ => "air",
        });
        assert_eq!(c, expected, "{above} {beside}");
    }
}

#[test]
fn a_second_wall_protects_a_stone_between_two_buried_rooms() {
    for second in [false, true] {
        let c = center(|pos| match pos {
            [1, 0, 0] => "bricks",
            [-1, 0, 0] if second => "bricks",
            [-1, 0, 0] => "sand",
            [_, ..=1, _] => "stone",
            _ => "air",
        });
        let expected = if second {
            Class::Uncertain
        } else {
            Class::Terrain
        };
        assert_eq!(c, expected, "second wall={second}");
    }
}

#[test]
fn a_thin_stone_face_continues_up_beside_two_openings_or_one_wall() {
    for (cap, front, edge, expected) in [
        ("stone", "air", "air", Class::Uncertain),
        ("sand", "air", "air", Class::Terrain),
        ("stone", "air", "sand", Class::Terrain),
        ("stone", "bricks", "sand", Class::Uncertain),
        ("sand", "bricks", "sand", Class::Terrain),
    ] {
        let c = center(|pos| match pos {
            [0, 0, 0] => "stone",
            [0, 1, 0] => cap,
            [1, 0, 0] => front,
            [0, 0, 1] => edge,
            [_, ..=1, _] => "sand",
            _ => "air",
        });
        assert_eq!(c, expected, "{cap} {front} {edge}");
    }
}

#[test]
fn a_thin_stone_facing_beside_a_wall_stays_when_soil_breaks_the_bed() {
    // At ground level three courses of stone join the bed. The top two
    // courses alone could be a facing on the wall.
    let b = Bounds::from_corners([-3, -3], [3, 3], -3, 1);
    for (third, wall, expected) in [
        ("stone", true, Class::Terrain),
        ("dirt", false, Class::Terrain),
        ("dirt", true, Class::Uncertain),
    ] {
        let v = support::volume(b, |p| match p {
            [0, 0, 1] if wall => "bricks",
            [0, -2, 0] => third,
            [_, ..=0, _] => "stone",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(
            s.class(b.offset([0, 0, 0])),
            expected,
            "third course {third}, wall {wall}"
        );
    }
}

#[test]
fn the_rock_under_a_floor_needs_a_full_corner_and_four_supported_sides() {
    // At the corner of a 2 × 2 floor, two sides continue under brick
    // and the other two meet the hillside.
    for (corner, side, cover, expected) in [
        ("bricks", "stone", "stone", Class::Terrain),
        ("bricks", "stone", "bricks", Class::Terrain),
        ("air", "stone", "stone", Class::Uncertain),
        ("bricks", "stone", "air", Class::Uncertain),
        ("bricks", "dirt", "bricks", Class::Uncertain),
    ] {
        let c = center(|pos| match pos {
            [1, 1, 1] => corner,
            [0..=1, 1, 0..=1] => "bricks",
            [0, 0, -1] => side,
            [0, 1, -1] => cover,
            [-1, 1, 0] => "stone",
            [_, ..=0, _] => "stone",
            _ => "air",
        });
        assert_eq!(c, expected, "corner={corner}, side={side}, cover={cover}");
    }
}
