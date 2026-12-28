use super::{Bounds, Class, Selection, detect, support};

#[test]
fn an_overhang_needs_four_layers_and_two_horizontal_neighbors() {
    let b = Bounds::from_corners([0, 0], [6, 6], 0, 6);
    // a three-block shelf over a cave. its tip has just one neighbor without the elbow
    for (layers, elbow, beam, expected) in [
        (3, true, None, Class::Uncertain),
        (4, false, None, Class::Uncertain),
        (4, true, None, Class::Terrain),
        (4, true, Some(5), Class::Uncertain),
        (4, true, Some(6), Class::Terrain),
    ] {
        let v = support::volume(b, |[x, y, z]| match (x, z) {
            (0, _) if y <= 5 => "dirt",
            (1..=3, 3) if (2..2 + layers).contains(&y) => "dirt",
            (3, 2) if elbow && (2..2 + layers).contains(&y) => "dirt",
            (6, 3) if Some(y) == beam => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(
            s.class(b.offset([3, 2, 3])),
            expected,
            "layers {layers}, elbow {elbow}, beam {beam:?}"
        );
        if beam.is_none() && elbow {
            for y in 2..2 + layers {
                assert_eq!(
                    s.class(b.offset([2, y, 3])),
                    expected,
                    "layers {layers}, y {y}"
                );
            }
        }
    }
}

#[test]
fn soil_above_a_buried_ceiling_stops_at_a_path_or_retaining_wall() {
    let b = Bounds::from_corners([0, 0], [5, 5], 0, 6);
    // soil must reach the far edge of the ceiling from either bank, even against scan order
    for (bank, rows, border, expected) in [
        (0..=1, 2, "air", Class::Terrain),
        (4..=5, 2, "air", Class::Terrain),
        (0..=1, 1, "air", Class::Uncertain),
        (0..=1, 2, "dirt_path", Class::Uncertain),
        (0..=1, 2, "bricks", Class::Uncertain),
    ] {
        let v = support::volume(b, |[x, y, z]| match (x, y, z) {
            (_, 0..=5, _) if bank.contains(&x) => "dirt",
            (2..=3, 2, 2..=3) if z < 2 + rows => "bricks",
            (2, 3..=5, 2..=3) if border == "bricks" => "bricks",
            (2..=3, 3..=5, 2..=3) => "dirt",
            (4, 3..=5, 2..=3) if border == "dirt_path" => "dirt_path",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        let far = if bank.contains(&0) { 3 } else { 2 };
        assert_eq!(s.class(b.offset([far, 2, 2])), Class::Construction);
        for y in [3, 4] {
            assert_eq!(
                s.class(b.offset([far, y, 2])),
                expected,
                "bank {bank:?}, rows {rows}, border {border}, y {y}"
            );
        }
        assert_eq!(s.class(b.offset([far, 5, 2])), Class::Uncertain);
    }
}

#[test]
fn the_foot_of_a_cave_arch_rejoins_the_bank_above_the_gap() {
    let b = Bounds::from_corners([0, 0], [5, 4], 0, 6);
    for joined in [true, false] {
        let v = support::volume(b, |[x, y, z]| match (x, y, z) {
            (0, 0..=5, _) | (2..=3, 0..=5, 1..=2) => "dirt",
            (1, 2..=5, 1..=2) if joined => "dirt",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        let expected = if joined {
            Class::Terrain
        } else {
            Class::Uncertain
        };
        for y in 0..=5 {
            assert_eq!(
                s.class(b.offset([3, y, 2])),
                expected,
                "joined {joined}, height {y}"
            );
        }
    }
}

#[test]
fn soil_over_a_ceiling_reaches_the_first_column_above_a_basement() {
    // one layer of ground, a gap, then the brick ceiling and three layers of soil
    let b = Bounds::from_corners([0, 0], [3, 1], 0, 5);
    let v = support::volume(b, |[x, y, _]| match (x, y) {
        (2.., _) | (_, 0 | 3..=5) => "dirt",
        (_, 2) => "bricks",
        _ => "air",
    });
    let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    for (y, expected) in [
        (0, Class::Terrain),
        (2, Class::Construction),
        (3, Class::Terrain),
        (4, Class::Terrain),
        (5, Class::Uncertain),
    ] {
        assert_eq!(s.class(b.offset([0, y, 0])), expected, "y {y}");
    }
}

#[test]
fn the_bank_beside_a_pool_leaves_the_lily_pad_and_overhanging_leaves_alone() {
    let b = Bounds::from_corners([-2, -2], [2, 2], 0, 2);
    for id in ["lily_pad", "oak_leaves"] {
        let v = support::volume(b, |p| match p {
            [0, 0, 0] => "water",
            [0, 1, 0] => id,
            [_, 0..=1, _] => "dirt",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(b.offset([0, 0, 0])), Class::Uncertain);
        assert_eq!(s.class(b.offset([1, 1, 0])), Class::Terrain);
        assert_eq!(s.class(b.offset([0, 1, 0])), Class::Uncertain, "{id}");
    }
}

#[test]
fn leaves_on_the_ground_observe_the_same_clearance_as_trunks() {
    let b = Bounds::from_corners([-4, -4], [4, 4], 0, 4);
    for (height, expected) in [(3, Class::Uncertain), (4, Class::Terrain)] {
        let v = support::volume(b, |p| match p {
            [_, 0, _] => "dirt",
            [0, 1, 0] => "oak_leaves",
            [3, y, 0] if y == height => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(b.offset([0, 1, 0])), expected, "height {height}");
    }
}

#[test]
fn protect_trees_within_three_blocks_of_construction_on_both_axes() {
    let b = Bounds::from_corners([-5, -5], [5, 5], 0, 5);
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        for (along, across, height, expected) in [
            (3, 0, 3, Class::Uncertain),
            (2, 1, 3, Class::Uncertain),
            (3, 1, 3, Class::Terrain),
            (3, 0, 4, Class::Terrain),
        ] {
            let beam = [along * dx - across * dz, height, along * dz + across * dx];
            let v = support::volume(b, |p| match p {
                [_, 0, _] => "dirt",
                [0, 1..=3, 0] => "oak_log",
                [0, 4, 0] => "oak_leaves",
                _ if p == beam => "bricks",
                _ => "air",
            });
            let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
            for y in 1..=4 {
                assert_eq!(
                    s.class(b.offset([0, y, 0])),
                    expected,
                    "beam {beam:?}, tree y {y}"
                );
            }
        }
    }
}

#[test]
fn rooted_tulips_and_saplings_follow_soil_but_their_pots_stay() {
    let b = Bounds::from_corners([-3, -3], [3, 3], 0, 1);
    for (id, expected) in [
        ("oak_sapling", Class::Terrain),
        ("white_tulip", Class::Terrain),
        ("potted_oak_sapling", Class::Construction),
        ("potted_white_tulip", Class::Construction),
    ] {
        let v = support::volume(b, |p| match p {
            [_, 0, _] => "dirt",
            [0, 1, 0] => id,
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(b.offset([0, 1, 0])), expected, "{id}");
    }
}

fn property(v: &mut blueprint::Volume, block: &str, key: &str, value: &str) {
    let state = v
        .palette
        .iter_mut()
        .find(|state| state.id() == block)
        .unwrap();
    state.properties.insert(key.into(), value.into());
}

#[test]
fn a_natural_creaking_heart_keeps_the_pale_oak_trunk_connected() {
    let b = Bounds::from_corners([-2, -2], [2, 2], 0, 4);
    for (natural, heart, upper) in [
        ("true", Class::Terrain, Class::Terrain),
        ("false", Class::Construction, Class::Uncertain),
    ] {
        let mut v = support::volume(b, |p| match p {
            [_, 0, _] => "dirt",
            [0, 1 | 3, 0] => "pale_oak_log",
            [0, 2, 0] => "creaking_heart",
            _ => "air",
        });
        property(&mut v, "pale_oak_log", "axis", "y");
        property(&mut v, "creaking_heart", "natural", natural);
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(b.offset([0, 2, 0])), heart, "natural={natural}");
        assert_eq!(s.class(b.offset([0, 3, 0])), upper, "natural={natural}");
    }
}

#[test]
fn keep_horizontal_beams_stripped_logs_and_player_placed_leaves() {
    use Class::{Construction, Terrain, Uncertain};
    let b = Bounds::from_corners([-2, -2], [2, 2], 0, 3);
    for (wood, axis, persistent, trunk, leaf) in [
        ("oak_log", "y", "false", Terrain, Terrain),
        ("oak_log", "y", "true", Terrain, Uncertain),
        ("oak_log", "x", "false", Uncertain, Uncertain),
        ("stripped_oak_log", "y", "false", Construction, Uncertain),
        ("stripped_oak_log", "z", "false", Construction, Uncertain),
    ] {
        let mut v = support::volume(b, |p| match p {
            [_, 0, _] => "dirt",
            [0, 1, 0] => wood,
            [0, 2, 0] => "oak_leaves",
            _ => "air",
        });
        property(&mut v, wood, "axis", axis);
        property(&mut v, "oak_leaves", "persistent", persistent);
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for (y, expected) in [(1, trunk), (2, leaf)] {
            assert_eq!(
                s.class(b.offset([0, y, 0])),
                expected,
                "{wood} axis={axis} persistent={persistent}, y={y}"
            );
        }
    }
}

#[test]
fn ore_and_an_attached_amethyst_bud_follow_the_cave_wall() {
    let b = Bounds::from_corners([-3, -3], [3, 3], 0, 4);
    let mut v = support::volume(b, |p| match p {
        [_, 0, _] => "stone",
        [-2, 2, 0] => "deepslate_diamond_ore",
        [-1, 2, 0] => "budding_amethyst",
        [-3..=-1, 1..=3, _] => "deepslate",
        [0, 2, 0] => "small_amethyst_bud",
        _ => "air",
    });
    property(&mut v, "small_amethyst_bud", "facing", "east");
    let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    for x in -2..=0 {
        assert_eq!(s.class(b.offset([x, 2, 0])), Class::Terrain, "x {x}");
    }
}
