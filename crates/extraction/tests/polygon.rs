use blueprint::{Bounds, Selection, Volume, WORLD_LIMIT};
use extraction::polygon::{corners, selection, validate};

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
