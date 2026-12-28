mod support;

use blueprint::{Bounds, Decoration, Selection, Volume, WORLD_LIMIT};
use extraction::polygon::{corners, mask, selection, validate};

#[test]
fn signed_concave_edges_run_through_every_height_in_both_directions() {
    for x in [-17, -WORLD_LIMIT, WORLD_LIMIT - 11] {
        let mut points = [
            [x, -4],
            [x + 11, -4],
            [x + 11, 4],
            [x + 6, 4],
            [x + 6, -1],
            [x + 3, -1],
            [x + 3, 4],
            [x, 4],
        ];
        let [a, b] = corners(&points).unwrap();
        let bounds = Bounds::from_corners(a, b, -2, 18);
        let v = Volume {
            bounds,
            sections: vec![],
            decorations: vec![],
            palette: vec![],
        };
        let s = selection(&v, &points).unwrap();
        for k in 0..bounds.volume() {
            let [u, _, z] = bounds.point(k);
            assert_eq!(s.outside(k), z >= 0 && (4..=5).contains(&(u - x)));
        }
        points.reverse();
        assert_eq!(selection(&v, &points).unwrap(), s);
    }
}

#[test]
fn diagonal_points_and_concave_local_extrema_are_inclusive() {
    let bounds = Bounds::from_corners([-3, -3], [3, 3], 0, 0);
    let v = Volume {
        bounds,
        sections: vec![],
        decorations: vec![],
        palette: vec![],
    };
    let mut s = selection(&v, &[[-3, 0], [0, 3], [3, 0], [0, -3]]).unwrap();
    for k in 0..bounds.volume() {
        let [x, _, z] = bounds.point(k);
        assert_eq!(s.included(k), x.abs() + z.abs() <= 3);
    }
    s.set_override(0, Some(true));
    assert!(s.included(0) && s.outside(0));
    s.set_override(0, None);
    assert!(!s.included(0));
    assert!(!s.same_footprint(&Selection::new(&v)));
    let t = selection(&v, &[[-3, -3], [3, -3], [3, 3], [0, 0], [-3, 3]]).unwrap();
    for k in 0..bounds.volume() {
        let [x, _, z] = bounds.point(k);
        assert_eq!(t.included(k), z <= x.abs());
    }
}

#[test]
fn reject_flat_self_crossing_touching_and_out_of_bounds() {
    let b = Bounds::from_corners([0, 0], [4, 4], 0, 0);
    for ps in [
        vec![],
        vec![[0, 0], [4, 4]],
        vec![[0, 0], [2, 2], [4, 4]],
        vec![[0, 0], [4, 4], [4, 0], [0, 4]],
        vec![[0, 0], [4, 0], [4, 4], [2, 0], [0, 4]],
        vec![[0, 0], [4, 4], [-1, 0]],
        vec![[0, 0], [4, 0], [0, 0], [4, 4]],
        vec![[i32::MIN, 0], [i32::MAX, 0], [0, 4]],
        vec![[0, 0]; 257],
    ] {
        assert!(validate(b, &ps).is_err(), "{ps:?}");
    }
}

#[test]
fn closing_the_last_of_256_distinct_corners_does_not_consume_another_slot() {
    // sixty-four equally spaced centers along each side, without repeating a vertex
    let mut points = Vec::new();
    for [x, z, dx, dz] in [
        [-64, -64, 2, 0],
        [64, -64, 0, 2],
        [64, 64, -2, 0],
        [-64, 64, 0, -2],
    ] {
        points.extend((0..64).map(|i| [x + dx * i, z + dz * i]));
    }
    let b = Bounds::from_corners([-64, -64], [64, 64], 0, 0);
    assert_eq!(points.len(), 256);
    assert_eq!(mask(b, &points).unwrap(), vec![true; 129 * 129]);
    // the extra center lies on the same side, so only the number of corners changes
    points.push([-64, -63]);
    assert!(validate(b, &points).is_err());
}

#[test]
fn touching_a_nonadjacent_edge_is_invalid_in_either_drawing_direction() {
    let b = Bounds::from_corners([0, 0], [4, 4], 0, 0);
    let mut ps = [[0, 0], [4, 0], [4, 4], [2, 0], [0, 4]];
    for _ in 0..2 {
        for _ in 0..ps.len() {
            assert!(validate(b, &ps).is_err(), "{ps:?}");
            ps.rotate_left(1);
        }
        ps.reverse();
    }
}

#[test]
fn a_free_frame_uses_its_anchor_column_on_every_layer() {
    let b = Bounds::from_corners([-2, -2], [2, 2], -1, 1);
    let mut v = support::volume(b, |_| "bricks");
    for anchor in [[-1, -1, 1], [1, 0, 0], [1, 1, -1], [-1, 1, 2]] {
        v.decorations.push(Decoration {
            id: format!("frame{}", v.decorations.len()),
            kind: "minecraft:item_frame".into(),
            anchor,
            position: anchor.map(f64::from),
            rotation: [0.; 2],
            details: Default::default(),
        });
    }
    v.validate().unwrap();
    let mut selected = selection(&v, &[[-2, -2], [2, -2], [-2, 2]]).unwrap();
    for (i, d) in v.decorations.iter().enumerate() {
        let [x, _, z] = d.anchor;
        let key = v.decoration_key(i);
        assert_eq!(selected.included(key), x + z <= 0);
        assert_eq!(selected.outside(key), x + z > 0);
        selected.set_override(key, Some(true));
        assert!(selected.included(key));
        selected.set_override(key, None);
        assert_eq!(selected.included(key), x + z <= 0);
    }
}
