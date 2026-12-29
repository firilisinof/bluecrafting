use super::{Bounds, Class, Selection, detect, support};

#[test]
fn keep_a_stone_pier_between_openings_down_to_the_bed() {
    // seven blocks across puts each opening four blocks from the middle
    let b = Bounds::from_corners([-7, -7], [7, 7], -3, 9);
    for gap in ["air", "water"] {
        for (radius, thick, expected) in [
            (3, 1, Class::Uncertain),
            (3, 4, Class::Uncertain),
            (3, 5, Class::Terrain),
            (4, 4, Class::Terrain),
        ] {
            let v = support::volume(b, |[x, y, z]| match y {
                ..=0 => "stone",
                1..=3 if x.abs() <= radius && z.abs() <= radius => "stone",
                1..=3 => gap,
                _ if y <= 3 + thick => "stone",
                _ => "air",
            });
            let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
            assert_eq!(s.class(b.offset([0, 0, 0])), Class::Terrain);
            for y in 1..=3 {
                assert_eq!(
                    s.class(b.offset([0, y, 0])),
                    expected,
                    "{gap} radius {radius} thickness {thick} y {y}"
                );
            }
        }
    }
}

#[test]
fn a_deck_over_two_opposite_openings_needs_a_short_pier_across_the_span() {
    let b = Bounds::from_corners([-7, -7], [7, 7], -3, 6);
    for swap in [false, true] {
        for (width, expected) in [(7, Class::Uncertain), (8, Class::Terrain)] {
            let v = support::volume(b, |[x, y, z]| {
                let (along, across) = if swap { (z, x) } else { (x, z) };
                match y {
                    ..=0 => "stone",
                    1..=3 if along.abs() <= 3 && (-3..-3 + width).contains(&across) => "stone",
                    4..=5 if (-3..-3 + width).contains(&across) => "stone",
                    _ => "air",
                }
            });
            let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
            assert_eq!(
                s.class(b.offset([0, 1, 0])),
                expected,
                "swap {swap} width {width}"
            );
        }
    }
}

#[test]
fn two_adjoining_openings_protect_the_pier_only_where_both_are_open() {
    // one-block recesses resemble doorways and do not continue a span
    let b = Bounds::from_corners([-6, -6], [6, 6], -3, 6);
    for a in [-1, 1] {
        for c in [-1, 1] {
            for length in [1, 2] {
                let v = support::volume(b, |[x, y, z]| match (a * x, y, c * z) {
                    (4..=5, 1..=3, 0) => "air",
                    (0, 2..=3, d) if (4..4 + length).contains(&d) => "water",
                    (_, ..=5, _) => "stone",
                    _ => "air",
                });
                let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
                assert_eq!(s.class(b.offset([0, 1, 0])), Class::Terrain);
                let expected = if length == 1 {
                    Class::Terrain
                } else {
                    Class::Uncertain
                };
                for y in 2..=3 {
                    assert_eq!(
                        s.class(b.offset([0, y, 0])),
                        expected,
                        "{a}, {c}, opening {length}, y {y}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_underside_of_a_stone_span_must_continue_to_both_openings() {
    // The stone to the east can break at the height of the gap or directly above it.
    let b = Bounds::from_corners([-6, -6], [6, 6], -3, 6);
    for (pier, deck, expected) in [
        ("stone", "stone", Class::Uncertain),
        ("stone", "air", Class::Terrain),
        ("dirt", "stone", Class::Terrain),
    ] {
        let v = support::volume(b, |p| match p {
            [2, 3, 0] => pier,
            [2, 4, 0] => deck,
            [4..=5, 1..=3, 0] => "air",
            [0, 1..=3, 4..=5] => "water",
            [_, ..=5, _] => "stone",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for y in 1..=3 {
            assert_eq!(
                s.class(b.offset([0, y, 0])),
                expected,
                "{pier} {deck} y={y}"
            );
        }
    }
}

#[test]
fn keep_a_two_block_pier_and_its_deck_when_the_bed_is_cropped_off() {
    // The bottom slice stays connected to the hill on the north and west.
    let b = Bounds::from_corners([-6, -6], [6, 6], 1, 4);
    for (open, expected) in [(true, Class::Uncertain), (false, Class::Terrain)] {
        let v = support::volume(b, |[x, y, z]| match y {
            4 => "air",
            1..=2 if open && (x > 3 || z > 3) => "water",
            _ => "stone",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for y in 1..=3 {
            assert_eq!(s.class(b.offset([0, y, 0])), expected, "open={open} y={y}");
        }
    }
}

#[test]
fn a_stone_pier_stops_at_the_clay_bed_even_when_the_water_is_deeper() {
    let b = Bounds::from_corners([-6, -6], [6, 6], 0, 5);
    // a one-block deck needs at least two blocks of stone below it
    for (deck, expected) in [(3, Class::Terrain), (4, Class::Uncertain)] {
        for water in [1, 2] {
            let v = support::volume(b, |[x, y, z]| {
                if y > deck {
                    "air"
                } else if (water..deck).contains(&y) && x.abs().max(z.abs()) > 3 {
                    "water"
                } else if y < 2 {
                    "clay"
                } else {
                    "stone"
                }
            });
            let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
            let at = |y| s.class(b.offset([0, y, 0]));
            for y in 0..2 {
                assert_eq!(at(y), Class::Terrain, "deck {deck}, water {water}, y {y}");
            }
            for y in 2..=deck {
                assert_eq!(at(y), expected, "deck {deck}, water {water}, y {y}");
            }
        }
    }
}
