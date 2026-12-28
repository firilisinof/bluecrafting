#[path = "terrain/continuity.rs"]
mod continuity;
#[path = "terrain/fragments.rs"]
mod fragments;
#[path = "terrain/gardens.rs"]
mod gardens;
#[path = "terrain/piers.rs"]
mod piers;
#[path = "terrain/progress.rs"]
mod progress;
mod support;
#[path = "terrain/water.rs"]
mod water;

use blueprint::{Bounds, Class, Decoration, Selection, Volume};
use extraction::detect;

fn crop(block: impl Fn([i32; 3]) -> &'static str) -> Volume {
    let bounds = Bounds::from_corners([-19, -6], [18, 7], -20, 6);
    support::volume(bounds, block)
}

fn courtyard([x, y, z]: [i32; 3]) -> &'static str {
    match (x, y, z) {
        (_, ..=-1, _) => "stone",
        (_, 0, _) => "grass_block",
        (-17 | 17, 1..=4, -4..=4) | (-16..=16, 1..=4, -4 | 4) => "bricks",
        (0, 1..=3, 0) => "oak_log",
        (-1..=1, 4, -1..=1) => "oak_leaves",
        (1, 1, 1) => "short_grass",
        (_, 6, 6) => "stone",
        _ => "air",
    }
}

#[test]
fn continuous_grass_trees_and_suspended_walkway_stay_in_the_build() {
    let v = crop(courtyard);
    let proposed = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    let at = |p| proposed.class(v.bounds.offset(p));
    for x in -16..=16 {
        for z in -3..=3 {
            assert_eq!(at([x, 0, z]), Class::Uncertain);
            assert_eq!(at([x, -1, z]), Class::Terrain);
        }
    }
    for x in -19..=18 {
        assert_eq!(at([x, 6, 6]), Class::Uncertain);
        assert_eq!(at([x, 0, 6]), Class::Terrain);
    }
    for p in [[0, 2, 0], [1, 4, 0], [1, 1, 1]] {
        assert_eq!(at(p), Class::Uncertain);
    }
    assert_eq!(at([-17, 2, 1]), Class::Construction);
    assert_eq!(at([-16, 2, 1]), Class::Unassessed);
}

#[test]
fn outside_walls_cannot_suggest_a_floor_and_details_follow_their_anchors() {
    let mut v = crop(courtyard);
    for (kind, anchor) in [
        ("banner", [17, 1, 1]),
        ("painting", [-17, 1, 0]),
        ("item_frame", [10, 1, 0]),
    ] {
        v.decorations.push(Decoration {
            id: kind.into(),
            kind: format!("minecraft:{kind}"),
            anchor,
            position: anchor.map(f64::from),
            rotation: [0.; 2],
            details: Default::default(),
        });
    }
    let mut s = Selection::new(&v);
    for k in 0..v.bounds.volume() {
        let [x, _, z] = v.bounds.point(k);
        if x.abs() >= 17 || z.abs() >= 4 {
            s.set_suggestion(k, Class::Unassessed, true);
        }
    }
    s.set_suggestion(v.decoration_key(1), Class::Unassessed, true);
    let floor = v.bounds.offset([1, 0, 1]);
    let leaf = v.bounds.offset([1, 4, 1]);
    s.set_override(floor, Some(true));
    s.set_override(leaf, Some(false));
    s.set_override(v.decoration_key(1), Some(true));
    let p = detect(&v, &s, |_| Ok::<_, ()>(())).unwrap();
    assert_eq!(p.class(floor), Class::Terrain);
    // without the courtyard walls the rooted tree follows the terrain
    assert_eq!(p.class(leaf), Class::Terrain);
    assert!(p.included(floor) && !p.included(leaf));
    assert!(!p.included(v.decoration_key(0)) && p.included(v.decoration_key(1)));
    assert_eq!(p.class(v.decoration_key(2)), Class::Construction);
    for (old, new) in s.bytes().iter().zip(p.bytes()) {
        assert_eq!(old & !3, new & !3);
        if old & 4 != 0 {
            assert_eq!(old, new);
        }
    }
    assert_eq!(Selection::decode(p.bytes().to_vec(), &v).unwrap(), p);
    // a newer manual correction still wins when the proposal arrives
    s.set_override(leaf, Some(true));
    assert!(s.apply_suggestions(&p).unwrap());
    assert!(s.included(leaf));
    s.clear_suggestions();
    assert_eq!(s.decision(leaf), Some(true));
    assert!(s.outside(v.decoration_key(1)));
}

#[test]
fn stop_at_each_phase_and_check_progress_and_input() {
    let v = crop(|_| "stone");
    let mut s = Selection::new(&v);
    s.set_override(12, Some(false));
    let original = s.clone();
    for stop in [0, 21, 40, 45, 50, 76, 88, 100, 101] {
        let mut last = 0;
        let reply = detect(&v, &s, |percent| {
            assert!((last..=100).contains(&percent));
            last = percent;
            if percent >= stop {
                Err("cancelled")
            } else {
                Ok(())
            }
        });
        if stop <= 100 {
            assert_eq!(reply, Err("cancelled"));
        } else {
            assert_eq!(last, 100);
            let result = reply.unwrap();
            assert!(
                result
                    .bytes()
                    .iter()
                    .all(|n| n & 3 == Class::Uncertain as u8)
            );
        }
        assert_eq!(s, original);
    }
}

#[test]
fn a_cave_does_not_detach_the_hill_or_swallow_a_stone_house() {
    // one continuous stone palette entry for the house, the ground and the cave roof
    let v = crop(|[x, y, z]| {
        let home = x.abs() <= 4 && z.abs() <= 4;
        if x > 9 && x < 17 && (-15..-9).contains(&y) && z.abs() < 4 {
            "air"
        } else if y <= 0 || (home && (y == 5 || y < 5 && (x.abs() == 4 || z.abs() == 4))) {
            "stone"
        } else {
            "air"
        }
    });
    let s = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
    for x in -4i32..=4 {
        for z in -4i32..=4 {
            for y in 0..=5 {
                let key = v.bounds.offset([x, y, z]);
                if y == 0 || y == 5 || x.abs() == 4 || z.abs() == 4 {
                    assert_eq!(s.class(key), Class::Uncertain, "{x}, {y}, {z}");
                }
            }
        }
    }
    for y in -9..=0 {
        for z in -3..=3 {
            for x in 10..=16 {
                assert_eq!(
                    s.class(v.bounds.offset([x, y, z])),
                    Class::Terrain,
                    "{x}, {y}, {z}"
                );
            }
        }
    }
}

#[test]
fn vegetation_follows_its_support_unless_beside_construction() {
    let v = crop(|[x, y, z]| match (x, y, z) {
        (-10, -8, 0) => "glow_lichen",
        (-15..=-10, -11..=-8, 0) => "air",
        (-15, -7, 0) => "pointed_dripstone",
        (15, ..=-1, _) => "smooth_basalt",
        (_, ..=-1, _) => "dirt",
        (_, 0, _) => "grass_block",
        (-4, 1, 1) => "short_grass",
        (0, 1, 1) => "dandelion",
        (1, 1, 1) => "oak_fence",
        (2, 1, 1) => "cornflower",
        (3, 1, 1) => "potted_cornflower",
        (7, 1..=2, 1) => "tall_grass",
        (10, 1, 1) => "cornflower",
        (13, 1..=3, 1) => "spruce_log",
        (12..=14, 4, 0..=2) => "spruce_leaves",
        _ => "air",
    });
    let s = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
    for p in [
        [-4, 1, 1],
        [7, 1, 1],
        [7, 2, 1],
        [10, 1, 1],
        [12, 4, 1],
        [13, 3, 1],
        [13, 4, 2],
        [-15, -7, 0],
        [-10, -8, 0],
        [15, -4, 0],
    ] {
        assert_eq!(s.class(v.bounds.offset(p)), Class::Terrain, "{p:?}");
    }
    for p in [[0, 1, 1], [2, 1, 1]] {
        assert_eq!(s.class(v.bounds.offset(p)), Class::Uncertain);
    }
    for p in [[1, 1, 1], [3, 1, 1]] {
        assert_eq!(s.class(v.bounds.offset(p)), Class::Construction);
    }
}

#[test]
fn a_thick_suspended_platform_and_a_built_basement_roof_are_not_ground() {
    let v = crop(|[x, y, z]| match (x, y, z) {
        (_, ..=-6, _) => "stone",
        (-9..=9, -5..=0, -4..=4) if x.abs() == 9 || z.abs() == 4 => "bricks",
        (-12..=12, 1..=5, -5..=5) => "stone",
        _ => "air",
    });
    let s = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
    for x in -12..=12 {
        for z in -5..=5 {
            for y in 1..=5 {
                assert_eq!(s.class(v.bounds.offset([x, y, z])), Class::Uncertain);
            }
        }
    }
}

#[test]
fn one_and_two_block_walls_above_air_stay_attached_to_the_cliff() {
    for thickness in [1, 2] {
        let v = crop(|[x, y, z]| {
            if y < -12
                || x < -10 && y <= 4
                || (-10..=10).contains(&x) && (-5..=4).contains(&y) && (0..thickness).contains(&z)
            {
                "stone"
            } else {
                "air"
            }
        });
        let s = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
        for x in -10..=10 {
            for y in -5..=4 {
                for z in 0..thickness {
                    assert!(s.included(v.bounds.offset([x, y, z])), "{x},{y},{z}");
                }
            }
        }
        assert!(!s.included(v.bounds.offset([-16, 0, 1])));
    }
}

#[test]
fn sharp_polygon_keeps_neighbor_evidence_but_never_selects_the_exterior() {
    let v = crop(|[_, y, _]| if y < 0 { "stone" } else { "air" });
    let triangle = [[-19, 0], [18, -6], [18, 7]];
    let mut before = extraction::polygon::selection(&v, &triangle).unwrap();
    let added = v.bounds.offset([-19, -10, -1]);
    before.set_override(added, Some(true));
    let s = detect(&v, &before, |_| Ok::<_, ()>(())).unwrap();
    for k in 0..v.bounds.volume() {
        if before.outside(k) {
            assert_eq!(s.bytes()[k as usize], before.bytes()[k as usize]);
        } else if v.bounds.point(k)[1] < 0 {
            assert_eq!(s.class(k), Class::Terrain, "{:?}", v.bounds.point(k));
        }
    }
    assert!(s.included(added));
}

#[test]
fn continuous_bedrock_stops_at_the_cellar_and_the_exposed_cliff_face() {
    // matches the browser cliff house, with the same stone inside and outside
    let bounds = Bounds::from_corners([-8, -8], [7, 7], -3, 12);
    let home = |x: i32, z: i32| (-4..=1).contains(&x) && (-4..=1).contains(&z);
    let v = support::volume(bounds, |[x, y, z]| {
        let edge = x == -4 || z == -4 || x == 1 || z == 1;
        match y {
            -1 | 3 | 4 if home(x, z) => "stone",
            0..=2 if home(x, z) && !edge => "air",
            0..=2 | 5..=7 if home(x, z) && edge => "stone_bricks",
            8 if home(x, z) && z == -4 => "stone_brick_stairs",
            _ if y <= if x < -4 { 8 } else { 2 } => "stone",
            _ => "air",
        }
    });
    let proposal = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    let mut total = 0;
    for key in 0..bounds.volume() {
        let [x, y, z] = bounds.point(key);
        if proposal.class(key) == Class::Unassessed {
            continue;
        }
        assert_eq!(
            proposal.included(key),
            home(x, z) && y >= -1,
            "{x}, {y}, {z}"
        );
        total += u32::from(proposal.included(key));
    }
    assert_eq!(total, 234);
}

#[test]
fn crossing_water_and_lava_follow_natural_banks_but_pools_and_falls_remain() {
    for fluid in ["water", "lava"] {
        let mut v = crop(|[x, y, z]| match (x, y, z) {
            (0, 1..=4, -4) => fluid,
            (_, -1..=0, -5..=-3) => fluid,
            (-5..=5, 0, 2..=4) => fluid,
            (3, 1, 1) => "stone_stairs",
            (_, ..=0, _) => "dirt",
            _ => "air",
        });
        let stairs = v
            .palette
            .iter_mut()
            .find(|state| state.id() == "stone_stairs")
            .unwrap();
        stairs
            .properties
            .insert("waterlogged".into(), "true".into());
        let mut before = Selection::new(&v);
        let manual = v.bounds.offset([0, 0, -4]);
        before.set_override(manual, Some(true));
        let proposal = detect(&v, &before, |_| Ok::<_, ()>(())).unwrap();
        for x in -19..=18 {
            for y in -1..=0 {
                for z in -5..=-3 {
                    let key = v.bounds.offset([x, y, z]);
                    assert_eq!(proposal.class(key), Class::Terrain);
                    assert_eq!(proposal.included(key), key == manual);
                }
            }
        }
        for p in [
            [0, 1, -4],
            [0, 4, -4],
            [-5, 0, 2],
            [5, 0, 4],
            [0, 0, 3],
            [3, 1, 1],
        ] {
            assert!(proposal.included(v.bounds.offset(p)), "{fluid} {p:?}");
        }
        let channel = crop(|[_, y, z]| match (y, z) {
            (0, -1..=1) => fluid,
            (0, -2 | 2) => "bricks",
            (..=-1, _) => "stone",
            _ => "air",
        });
        let s = detect(&channel, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(s.class(channel.bounds.offset([0, 0, 0])), Class::Uncertain);
    }
}

#[test]
fn a_stone_platform_at_the_bottom_of_an_air_crop_is_not_a_hillside() {
    let v = crop(|[x, y, z]| match (x, y, z) {
        (-6..=5, -20, -4..=3) => "stone",
        _ => "air",
    });
    let result = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    for x in -6..=5 {
        for z in -4..=3 {
            assert_eq!(result.class(v.bounds.offset([x, -20, z])), Class::Uncertain);
        }
    }
}

#[test]
fn detached_workshop_details_and_raised_walkways_survive_while_clipped_paths_stop() {
    let v = crop(|[x, y, z]| match (x, y, z) {
        (-4..=4, 1..=4, -4..=4) => "bricks",
        (-19, 1, 0) => "oak_sign",
        (15, 1, 2) => "campfire",
        (14, 1, 2) => "stone_slab",
        (11..=14, 5, 0) => "stone",
        (16..=18, 0, -6) => "cobblestone",
        (16, 0, -5) => "dirt_path",
        (_, 0, _) => "grass_block",
        (_, ..=-1, _) => "dirt",
        _ => "air",
    });
    let s = detect(&v, &Selection::default(), |_| Ok::<_, ()>(())).unwrap();
    for p in [[-19, 1, 0], [15, 1, 2], [14, 1, 2], [11, 5, 0], [14, 5, 0]] {
        assert!(s.included(v.bounds.offset(p)), "{p:?}");
    }
    for p in [[16, 0, -5], [16, 0, -6], [18, 0, -6]] {
        assert_eq!(s.class(v.bounds.offset(p)), Class::Terrain, "{p:?}");
    }
}
