use super::{Bounds, Position, check_pick, volume};

#[test]
fn a_filled_panel_outweighs_a_longer_narrow_ledge() {
    // the six bricks facing south form two squares. the west exposes eight in an L
    let b = Bounds::from_corners([0, -5], [1, 0], 0, 2);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (_, _, 0) | (0, 0, _) => "bricks",
        _ => "air",
    });
    let corner = [0, 0, 0];
    check_pick(&v, corner, None, |[_, _, z]| z == 0);
    check_pick(&v, corner, Some([-1, 0, 0]), |[x, y, z]| {
        x == 0 && (y == 0 || z == 0)
    });
}

#[test]
fn a_pick_on_the_narrow_top_of_a_wall_stays_on_the_facade() {
    // the short return ends below the corner, leaving a four-block ledge
    let b = Bounds::from_corners([-3, -2], [0, 0], 0, 4);
    let v = volume(b, |[x, y, z]| match (x, y, z) {
        (_, _, 0) | (0, 0..=2, _) => "bricks",
        _ => "air",
    });
    for face in [[0, 0, 1], [0, 1, 0]] {
        check_pick(&v, [0, 4, 0], Some(face), |[_, _, z]| z == 0);
    }
}

#[test]
fn follow_a_beam_to_the_wall_without_turning_onto_a_side_branch() {
    // the branch and the wall both begin beyond the five-block scoring distance
    let b = Bounds::from_corners([0, 0], [12, 0], 0, 3);
    let v = volume(b, |[x, y, _]| match (x, y) {
        (_, 0) | (6, 1) | (9.., _) => "bricks",
        _ => "air",
    });
    check_pick(&v, [0, 0, 0], Some([0, 0, 1]), |[x, y, _]| x <= 9 && y == 0);
}

#[test]
fn only_open_trapdoors_leave_the_wall_exposed() {
    let b = Bounds::from_corners([-2, 0], [2, 1], 0, 4);
    for open in [true, false] {
        let mut v = volume(b, |[_, y, z]| match (y, z) {
            (_, 0) => "stone_bricks",
            (2, 1) => "oak_trapdoor",
            _ => "air",
        });
        let trapdoor = v
            .palette
            .iter_mut()
            .find(|s| s.id() == "oak_trapdoor")
            .unwrap();
        trapdoor.properties.insert("open".into(), open.to_string());
        check_pick(&v, [0, 4, 0], Some([0, 0, 1]), |[_, y, z]| {
            z == 0 && (open || y > 2)
        });
    }
}

#[test]
fn the_spire_limit_includes_its_posts_and_the_full_width_of_its_base() {
    // the crossed base covers the bottom of the shaft on all four sides.
    // a normal face pick stops one block above it
    for (stone, posts, width, whole) in [
        (2, 0, 5, false),
        (3, 0, 5, true),
        (15, 2, 5, true),
        (16, 2, 5, false),
        (17, 0, 5, true),
        (18, 0, 5, false),
        (15, 2, 6, false),
    ] {
        let tip = 4 + stone - 1;
        let b = Bounds::from_corners([-2, -2], [width - 3, 2], 4, tip + posts);
        let shaft = |[x, y, z]: Position| x == 0 && z == 0 && y > 4;
        let base = |[x, y, z]: Position| y == 4 && (x == 0 || z == 0);
        let v = volume(b, |p| match p {
            [0, y, 0] if y > tip => "iron_bars",
            _ if shaft(p) || base(p) => "stone_bricks",
            _ => "air",
        });
        check_pick(&v, [0, tip, 0], Some([0, 0, 1]), |p| {
            shaft(p) || whole && base(p)
        });
    }
}
