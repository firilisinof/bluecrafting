use blueprint::{Bounds, Class, Decoration, Selection, State, Volume};
use extraction::detect;

fn crop(block: impl Fn([i32; 3]) -> &'static str) -> Volume {
    let bounds = Bounds::from_corners([-19, -6], [18, 7], -20, 6);
    let mut ids = vec!["air"];
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|k| {
                    let id = block(b.point(k));
                    ids.iter().position(|&s| s == id).unwrap_or_else(|| {
                        ids.push(id);
                        ids.len() - 1
                    }) as u16
                })
                .collect()
        })
        .collect();
    let palette = ids
        .into_iter()
        .map(|id| State {
            name: format!("minecraft:{id}"),
            properties: Default::default(),
        })
        .collect();
    let v = Volume {
        bounds,
        sections,
        palette,
        decorations: Vec::new(),
    };
    v.validate().unwrap();
    v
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
    assert_eq!(p.class(leaf), Class::Uncertain);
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
    for stop in [0, 40, 45, 50, 100, 101] {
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
