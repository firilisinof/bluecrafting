use blueprint::{Bounds, Class, Decoration, Selection, State, Volume};
use extraction::tools::{MAX_LIMIT, Match, Targets, Wand, Work};

fn sample() -> Volume {
    let bounds = Bounds::from_corners([-3, -1], [6, 1], -1, 2);
    let palette = [
        "air",
        "stone_brick_stairs",
        "stone_brick_stairs",
        "stone_bricks",
        "stone_brick_slab",
        "stone_brick_wall",
        "glass",
        "water",
        "stone_brick_stairs",
        "short_grass",
        "oak_planks",
        "oak_stairs",
        "dark_oak_stairs",
    ]
    .into_iter()
    .enumerate()
    .map(|(slot, id)| State {
        name: format!("minecraft:{id}"),
        properties: match slot {
            1 | 8 => [("facing".into(), "east".into())].into(),
            2 => [("facing".into(), "west".into())].into(),
            _ => Default::default(),
        },
    })
    .collect();
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|k| match b.point(k) {
                    [x, 0, 0] => [1, 8, 2, 3, 4, 5, 6, 7, 3, 3][(x + 3) as usize],
                    [-1, 1, 0] | [-1, -1, 0] | [-1, 0, -1] | [-1, 0, 1] | [0, 2, 1] => 2,
                    [3, 0, 1] => 9,
                    [x, 2, -1] if x > 0 => [10, 11, 12, 10, 10, 10][x as usize - 1],
                    _ => 0,
                })
                .collect()
        })
        .collect();
    let decorations = ["banner", "item_frame"]
        .into_iter()
        .enumerate()
        .map(|(i, id)| Decoration {
            id: i.to_string(),
            kind: format!("minecraft:{id}"),
            anchor: [-1, 0, 0],
            position: [-0.5, 0.5, 0.5],
            rotation: [0.; 2],
            details: Default::default(),
        })
        .collect();
    let v = Volume {
        bounds,
        sections,
        palette,
        decorations,
    };
    v.validate().unwrap();
    v
}

#[test]
fn matching_is_by_identifier_state_family_and_solidity() {
    let v = sample();
    let s = Selection::new(&v);
    let work = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &s,
        bounds: v.bounds,
        revealed: false,
        filter: "",
    };
    let get = |p, mode| {
        work.wand(
            v.bounds.offset(p),
            Wand {
                mode,
                ..Default::default()
            },
        )
        .unwrap()
    };
    for (mode, n) in [
        (Match::Material, 7),
        (Match::State, 2),
        (Match::Family, 10),
        (Match::Solid, 11),
    ] {
        let found = get([-3, 0, 0], mode);
        assert_eq!(found.count(), n, "{mode:?}");
        assert_eq!(found.keys().count(), n as usize);
        assert!(!found.contains(v.bounds.offset([0, 2, 1])));
    }
    assert_eq!(get([-1, 0, 0], Match::State).count(), 5);
    assert_eq!(get([1, 2, -1], Match::Family).count(), 2);
    assert_eq!(get([1, 2, -1], Match::Solid).count(), 6);
    assert_eq!(get([4, 0, 0], Match::Material).count(), 1);
    for seed in [[4, 0, 0], [3, 0, 1], [2, 1, 0]] {
        assert!(
            work.wand(
                v.bounds.offset(seed),
                Wand {
                    mode: Match::Solid,
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    assert!(work.wand(v.decoration_key(1), Wand::default()).is_err());
}

#[test]
fn directions_cuts_hidden_cells_and_limits_constrain_each_step() {
    let v = sample();
    let mut s = Selection::new(&v);
    let k = |x| v.bounds.offset([x, 0, 0]);
    s.set_suggestion(k(0), Class::Terrain, false);
    let mut work = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &s,
        bounds: v.bounds,
        revealed: false,
        filter: "",
    };
    let mut w = Wand {
        mode: Match::Family,
        ..Default::default()
    };
    assert_eq!(work.wand(k(-3), w).unwrap().count(), 7);
    work.revealed = true;
    for dir in 0..6 {
        w.directions = std::array::from_fn(|i| i == dir);
        assert_eq!(
            work.wand(k(-1), w).unwrap().count(),
            [3, 4, 2, 2, 2, 2][dir]
        );
    }
    w.directions = [true; 6];
    work.bounds.max[1] = 0;
    work.bounds.min[1] = 0;
    assert_eq!(work.wand(k(-3), w).unwrap().count(), 8);
    w.limit = 8;
    assert!(!work.wand(k(-3), w).unwrap().truncated());
    w.limit = 7;
    assert!(work.wand(k(-3), w).unwrap().truncated());
    w.limit = 3;
    assert_eq!(
        work.wand(k(-3), w).unwrap().keys().collect::<Vec<_>>(),
        [k(-3), k(-2), k(-1)]
    );
    for limit in [0, MAX_LIMIT + 1] {
        assert!(work.wand(k(-3), Wand { limit, ..w }).is_err());
    }
    work.filter = "minecraft:stone_brick_stairs";
    assert!(work.wand(k(0), w).is_err());
    assert_eq!(
        work.wand(k(-3), Wand { limit: 50, ..w }).unwrap().count(),
        5
    );
}

#[test]
fn box_and_brush_filter_the_same_blocks_and_free_decorations() {
    let v = sample();
    let s = Selection::new(&v);
    let mut work = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &s,
        bounds: v.bounds,
        revealed: false,
        filter: "",
    };
    for (filter, count) in [
        ("", 23),
        ("minecraft:item_frame", 1),
        ("minecraft:stone_brick_stairs", 8),
    ] {
        work.filter = filter;
        let found = work.rectangle(v.bounds.max, v.bounds.min).unwrap();
        let mut brush = Targets::new(&v);
        for key in 0..s.bytes().len() as u32 {
            work.paint(&mut brush, key);
            assert!(!work.paint(&mut brush, key));
        }
        assert_eq!(brush.words(), found.words());
        assert_eq!(found.count(), count);
    }
    assert!(work.rectangle([-4, 0, 0], [0, 1, 0]).is_err());
    assert!(work.rectangle([0, 0, 0], [0, 0, 0]).is_err());
    assert_eq!(s, Selection::new(&v));
}

#[test]
fn grow_cannot_reach_the_top_corner_through_a_free_frame() {
    let mut v = sample();
    // the frame gets the first key after the block cells. fill the crop with
    // bricks so even a stray visit to the top corner would change the preview
    v.decorations.remove(0);
    for section in &mut v.sections {
        section.fill(3);
    }
    v.validate().unwrap();
    let w = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &Selection::new(&v),
        bounds: v.bounds,
        revealed: false,
        filter: "",
    };
    let mut seed = Targets::new(&v);
    assert!(w.paint(&mut seed, v.decoration_key(0)));
    assert_eq!(seed.keys().collect::<Vec<_>>(), [v.bounds.volume()]);
    assert!(w.grow(&seed, Wand::default()).is_err());
}

#[test]
fn preview_words_pack_blocks_and_the_free_frame_across_word_boundaries() {
    let v = sample();
    let mut targets = Targets::new(&v);
    assert_eq!(targets.words(), [0; 4]);
    let keys = [0, 31, 32, 63, 64, 95, 96, 119, v.decoration_key(1)];
    for key in keys.into_iter().rev() {
        assert!(targets.insert(key));
        assert!(targets.contains(key));
        assert!(!targets.insert(key));
    }
    assert_eq!(targets.count(), 9);
    assert_eq!(targets.keys().collect::<Vec<_>>(), keys);
    assert_eq!(
        targets.words(),
        [0x8000_0001, 0x8000_0001, 0x8000_0001, 0x0280_0001]
    );
}

#[test]
fn a_box_or_brush_must_reach_the_anchor_and_the_decoration_independently() {
    let v = sample();
    let anchor = v.decorations[1].anchor;
    let block = v.bounds.offset(anchor);
    let frame = v.decoration_key(1);
    let next = [0, 0, 0];
    for hidden in [block, frame] {
        let mut s = Selection::new(&v);
        s.set_suggestion(hidden, Class::Terrain, false);
        let mut work = Work {
            volume: &v,
            cells: &v.expand(),
            selection: &s,
            bounds: v.bounds,
            revealed: false,
            filter: "",
        };
        let mut brush = Targets::new(&v);
        assert!(!work.paint(&mut brush, v.bounds.volume()));
        assert!(!work.paint(&mut brush, u32::MAX));
        for key in [block, frame] {
            assert_eq!(work.paint(&mut brush, key), key != hidden);
        }
        let visible = if hidden == frame { block } else { frame };
        assert_eq!(brush.keys().collect::<Vec<_>>(), [visible]);
        let picked = |w: &Work<'_>, p| w.rectangle(p, p).unwrap().keys().collect::<Vec<_>>();
        assert_eq!(picked(&work, anchor), [visible]);
        work.revealed = true;
        assert_eq!(picked(&work, anchor), [block, frame]);
        assert_eq!(picked(&work, next), [v.bounds.offset(next)]);
        work.bounds.min[0] = 0;
        assert!(!work.paint(&mut brush, hidden));
        assert!(work.rectangle(anchor, next).is_err());
        assert!(work.rectangle(next, anchor).is_err());
        assert_eq!(brush.keys().collect::<Vec<_>>(), [visible]);
    }
}

#[test]
fn wand_limit_only_warns_for_an_extra_reachable_match() {
    let v = sample();
    let s = Selection::new(&v);
    let mut work = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &s,
        bounds: v.bounds,
        revealed: false,
        filter: "",
    };
    let start = v.bounds.offset([-3, 0, 0]);
    let defaults = Wand::default();
    assert_eq!(defaults.mode, Match::Part);
    assert_eq!(defaults.directions, [true; 6]);
    assert_eq!(defaults.limit, 4096);
    assert_eq!(MAX_LIMIT, 1_000_000);
    let mut w = Wand {
        mode: Match::Material,
        limit: 1,
        ..defaults
    };
    assert!(work.wand(start, w).unwrap().truncated());
    w.directions[1] = false;
    assert!(!work.wand(start, w).unwrap().truncated());
    w.directions[1] = true;
    work.bounds.max[0] = -3;
    assert!(!work.wand(start, w).unwrap().truncated());
    assert!(work.wand(start + 1, w).is_err());
    work.bounds = v.bounds;
    w.limit = MAX_LIMIT;
    assert_eq!(work.wand(start, w).unwrap().count(), 7);
    assert!(work.wand(v.bounds.offset(v.bounds.min), w).is_err());
    assert!(work.wand(v.decoration_key(1), w).is_err());
}

#[test]
fn neither_corner_can_leave_the_crop_even_with_a_wider_section() {
    let v = sample();
    let w = Work {
        volume: &v,
        cells: &v.expand(),
        selection: &Selection::new(&v),
        bounds: Bounds::from_corners([-4, -2], [7, 2], -2, 3),
        revealed: true,
        filter: "",
    };
    let inside = [0, 0, 0];
    for outside in [
        [-4, 0, 0],
        [7, 0, 0],
        [0, -2, 0],
        [0, 3, 0],
        [0, 0, -2],
        [0, 0, 2],
    ] {
        assert!(w.rectangle(inside, outside).is_err(), "{outside:?}");
        assert!(w.rectangle(outside, inside).is_err(), "{outside:?}");
    }
}
