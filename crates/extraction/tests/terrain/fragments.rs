use super::{Bounds, Class, Selection, detect, support};

#[test]
fn clipped_foliage_is_a_fragment_at_64_placed_blocks_up_to_32_leaves() {
    for (placed, leaves, expected) in [
        (63, 32, Class::Uncertain),
        (64, 32, Class::Terrain),
        (64, 33, Class::Uncertain),
    ] {
        let b = Bounds::from_corners([0, 0], [34, 6], 0, 1);
        let v = support::volume(b, |[x, y, z]| match (y, z) {
            (1, 0) if x < leaves => "oak_leaves",
            (0, 5..=6) if x < 32 && x + 32 * (z - 5) < placed => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 0..leaves {
            assert_eq!(
                s.class(b.offset([x, 1, 0])),
                expected,
                "{leaves} leaves, {placed} placed"
            );
        }
        assert_eq!(s.class(b.offset([0, 0, 5])), Class::Construction);
    }
}

#[test]
fn clipped_leaves_stay_with_a_log_a_furnishing_or_a_pool_on_any_face() {
    let b = Bounds::from_corners([0, 0], [15, 11], 0, 3);
    // Only the campfire proves someone built here. The other blocks also occur in nature.
    for (neighbor, expected) in [
        ("oak_log", Class::Uncertain),
        ("campfire", Class::Construction),
        ("water", Class::Uncertain),
        ("lava", Class::Uncertain),
        ("ice", Class::Uncertain),
        ("packed_ice", Class::Uncertain),
        ("brittle_ice", Class::Uncertain),
        ("blue_ice", Class::Uncertain),
        ("frosted_ice", Class::Uncertain),
    ] {
        for p in [
            [0, 1, 1],
            [2, 1, 1],
            [1, 1, 2],
            [1, 0, 1],
            [1, 2, 1],
            [1, 1, 0],
        ] {
            let edge = if p == [1, 1, 0] { [0, 1, 1] } else { [1, 1, 0] };
            let v = support::volume(b, |pos| match pos {
                _ if pos == p => neighbor,
                _ if pos == edge || pos == [1, 1, 1] => "oak_leaves",
                [_, 0, 8..=11] => "bricks",
                _ => "air",
            });
            let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
            assert!(s.included(b.offset(p)), "{neighbor} at {p:?}");
            assert_eq!(s.class(b.offset(p)), expected, "{neighbor} at {p:?}");
            for pos in [edge, [1, 1, 1]] {
                assert_eq!(
                    s.class(b.offset(pos)),
                    Class::Uncertain,
                    "{neighbor} at {p:?}"
                );
            }
        }
    }
}

#[test]
fn a_loose_interior_patch_stops_at_eight_and_paving_needs_a_path() {
    for (length, last, path, removed) in [
        (8, "stone", false, true),
        (9, "stone", false, false),
        (8, "stone_slab", false, false),
        (9, "stone_slab", true, true),
    ] {
        let b = Bounds::from_corners([0, 0], [15, 11], 0, 2);
        let v = support::volume(b, |[x, y, z]| match (y, z) {
            (0, _) => "dirt",
            (1, 3) if x == length + 1 => last,
            (1, 3) if (2..length + 1).contains(&x) => "stone",
            (1, 4) if path && x == length + 1 => "dirt_path",
            (1, 8..=11) => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 2..length + 2 {
            let k = b.offset([x, 1, 3]);
            assert_eq!(
                s.included(k),
                !removed,
                "{length} ending in {last}, path={path}, x={x}"
            );
            if removed {
                assert_eq!(s.class(k), Class::Terrain);
            }
        }
    }
}

#[test]
fn clipped_pavers_are_removed_only_when_the_whole_run_sits_on_soil() {
    for (block, substrate, z, expected) in [
        ("stone_bricks", "dirt", 0, Class::Terrain),
        ("stone_bricks", "sand", 0, Class::Construction),
        ("stone_bricks", "dirt", 2, Class::Construction),
        ("brown_terracotta", "dirt", 0, Class::Terrain),
        ("brown_glazed_terracotta", "dirt", 0, Class::Construction),
    ] {
        let b = Bounds::from_corners([0, 0], [15, 11], 0, 1);
        let v = support::volume(b, |[x, y, row]| match (x, y, row) {
            (5, 0, r) if r == z => substrate,
            (_, 0, _) => "dirt",
            (4..=6, 1, r) if r == z => block,
            (_, 1, 8..=11) => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 4..=6 {
            assert_eq!(
                s.class(b.offset([x, 1, z])),
                expected,
                "{block} on {substrate} at z={z}"
            );
        }
    }
}

#[test]
fn a_stone_walkway_needs_a_run_of_wall_beside_or_above_it() {
    let b = Bounds::from_corners([-3, -2], [9, 2], 0, 4);
    for (first, second, expected) in [
        ([-1, 2, 0], [-1, 2, 1], Class::Construction),
        ([0, 3, 0], [0, 3, 1], Class::Construction),
        ([0, 1, 0], [1, 1, 0], Class::Uncertain),
        ([-1, 2, 0], [-1, 2, 0], Class::Uncertain),
        ([-1, 2, 0], [-2, 2, 1], Class::Uncertain),
    ] {
        let v = support::volume(b, |pos| match pos {
            [_, 0, _] => "dirt",
            [0..=8, 2, 0] => "stone",
            _ if pos == first || pos == second => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 0..=2 {
            assert_eq!(
                s.class(b.offset([x, 2, 0])),
                expected,
                "{first:?} {second:?} x={x}"
            );
        }
        assert_eq!(s.class(b.offset([8, 2, 0])), Class::Uncertain);
    }
}

#[test]
fn a_walkway_beside_masonry_needs_clearance_above_the_bottom() {
    let b = Bounds::from_corners([-3, -2], [9, 2], 0, 4);
    for (height, expected) in [(0, Class::Uncertain), (1, Class::Construction)] {
        let v = support::volume(b, |[x, y, z]| match (x, z) {
            (0..=7, 0) if y == height => "stone",
            (-1, 0..=1) if y == height => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 0..=2 {
            assert_eq!(s.class(b.offset([x, height, 0])), expected, "{x},{height}");
        }
        assert_eq!(s.class(b.offset([7, height, 0])), Class::Uncertain);
    }
}

#[test]
fn a_clipped_stone_pair_needs_contact_with_both_the_bottom_and_the_edge() {
    let b = Bounds::from_corners([0, 0], [15, 11], 0, 2);
    for (z, y, placed, expected) in [
        (0, 0, 64, Class::Terrain),
        (0, 0, 63, Class::Uncertain),
        (0, 1, 64, Class::Uncertain),
        (3, 0, 64, Class::Uncertain),
    ] {
        let v = support::volume(b, |[x, h, row]| match (x, h, row) {
            (5, _, r) if r == z && (y..=y + 1).contains(&h) => "stone",
            (x, 0, row @ 8..=11) if x + 16 * (row - 8) < placed => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for h in y..=y + 1 {
            assert_eq!(
                s.class(b.offset([5, h, z])),
                expected,
                "z={z}, base={y}, h={h}, placed={placed}"
            );
        }
    }
}
