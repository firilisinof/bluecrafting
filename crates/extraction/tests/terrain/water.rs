use super::{Bounds, Class, Selection, detect, support};

#[test]
fn crossing_channel_needs_six_cells_and_more_bank_faces_than_walls() {
    // each occupied square beside the channel shares exactly one face with it
    for (length, banks, walls, expected) in [
        (5, 4, 0, Class::Uncertain),
        (6, 3, 0, Class::Uncertain),
        (6, 4, 4, Class::Uncertain),
        (6, 4, 3, Class::Terrain),
    ] {
        for fluid in ["water", "lava"] {
            for along_x in [true, false] {
                let xz = |i, z| if along_x { [i, z] } else { [z, i] };
                let b = Bounds::from_corners(xz(0, -1), xz(length - 1, 1), 0, 0);
                let v = support::volume(b, |[x, _, z]| match xz(x, z) {
                    [_, 0] => fluid,
                    [i, -1] if i < banks => "dirt",
                    [i, 1] if i < walls => "bricks",
                    _ => "air",
                });
                let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
                for i in 0..length {
                    let [x, z] = xz(i, 0);
                    assert_eq!(
                        s.class(b.offset([x, 0, z])),
                        expected,
                        "{fluid}, length {length}, banks {banks}, walls {walls}, along x {along_x}"
                    );
                }
            }
        }
    }
}

#[test]
fn one_sided_inlets_count_submerged_plants_and_need_over_twice_as_many_banks() {
    for (length, banks, walls, edge, water, expected) in [
        (6, 4, 1, true, true, Class::Terrain),
        (6, 4, 2, true, true, Class::Uncertain),
        (6, 6, 3, true, true, Class::Uncertain),
        (6, 5, 2, true, true, Class::Terrain),
        (6, 3, 1, true, true, Class::Uncertain),
        (5, 4, 0, true, true, Class::Uncertain),
        (6, 5, 0, false, true, Class::Uncertain),
        (6, 5, 0, true, false, Class::Uncertain),
    ] {
        let start = if edge { 0 } else { -1 };
        let b = Bounds::from_corners([start, -1], [length, 1], 0, 0);
        let wet = [
            "water",
            "seagrass",
            "tall_seagrass",
            "kelp",
            "kelp_plant",
            "bubble_column",
        ];
        let v = support::volume(b, |[x, _, z]| match z {
            0 if (0..length).contains(&x) => {
                if water {
                    wet[x as usize]
                } else {
                    "lava"
                }
            }
            -1 if (0..banks).contains(&x) => "dirt",
            1 if (0..walls).contains(&x) => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        for x in 0..length {
            assert_eq!(
                s.class(b.offset([x, 0, 0])),
                expected,
                "length {length}, banks {banks}, walls {walls}, edge {edge}, water {water}"
            );
        }
    }
}

#[test]
fn water_reaches_a_lower_pool_when_it_covers_half_and_walls_do_not_dominate() {
    // a six-cell inlet at x=0 through 5 covers one or two of the four cells below
    for (start, banks, walls, expected) in [
        (4, 0, 0, Class::Terrain),
        (5, 0, 0, Class::Uncertain),
        (4, 0, 1, Class::Uncertain),
        (4, 1, 1, Class::Uncertain),
        (4, 2, 1, Class::Terrain),
    ] {
        let b = Bounds::from_corners([0, -1], [9, 1], 0, 1);
        let v = support::volume(b, |[x, y, z]| match (y, z) {
            (1, 0) if x < 6 => "water",
            (_, -1) if x < 4 => "dirt",
            (0, 0) if (start..start + 4).contains(&x) => "water",
            (0, -1) if (start..start + banks).contains(&x) => "dirt",
            (0, 1) if (start..start + walls).contains(&x) => "bricks",
            _ => "air",
        });
        let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(b.offset([5, 1, 0])), Class::Terrain);
        for x in start..start + 4 {
            assert_eq!(
                s.class(b.offset([x, 0, 0])),
                expected,
                "start {start}, banks {banks}, walls {walls}"
            );
        }
    }
}

#[test]
fn measure_lava_between_outline_edges_and_count_only_grounded_banks() {
    // the narrow end of a T is inside the crop, three cells from its edge
    for (width, length, grounded, expected) in [
        (5, 5, true, Class::Uncertain),
        (6, 6, true, Class::Terrain),
        (7, 6, true, Class::Uncertain),
        (6, 6, false, Class::Uncertain),
    ] {
        for along_x in [true, false] {
            let at = |i, z| if along_x { [i, z] } else { [z, i] };
            let b = Bounds::from_corners(at(-3, -2), at(width + 2, 1), 0, 1);
            let polygon = [
                at(-3, -2),
                at(width + 2, -2),
                at(width + 2, -1),
                at(width - 1, -1),
                at(width - 1, 1),
                at(0, 1),
                at(0, -1),
                at(-3, -1),
            ];
            let v = support::volume(b, |[x, y, z]| match at(x, z) {
                [i, 0] if y == 1 && (0..length).contains(&i) => "lava",
                [_, -1] if y == 1 || grounded => "dirt",
                _ => "air",
            });
            let initial = extraction::polygon::selection(&v, &polygon).unwrap();
            let s = detect(&v, &initial, |_| Ok::<_, ()>(())).unwrap();
            for i in 0..length {
                let [x, z] = at(i, 0);
                assert_eq!(
                    s.class(b.offset([x, 1, z])),
                    expected,
                    "width {width}, length {length}, grounded {grounded}, along x {along_x}"
                );
            }
            let [x, z] = at(-1, 0);
            assert!(s.outside(b.offset([x, 1, z])));
        }
    }
}
