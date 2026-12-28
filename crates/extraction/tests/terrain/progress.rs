use super::support::volume;
use blueprint::{Bounds, Class, Selection, State, Volume};
use extraction::detect;

#[test]
fn a_full_4096_chunk_footprint_can_report_every_percent_without_polling_each_block() {
    // at 64 × 64 chunks both footprint scans have room for intermediate updates
    // include water and more than 64 placed blocks to exercise each pass
    let bounds = Bounds::from_corners([0, 0], [1023, 1023], 0, 0);
    let mut v = Volume {
        bounds,
        palette: ["air", "bricks", "water"]
            .map(|id| State {
                name: format!("minecraft:{id}"),
                properties: Default::default(),
            })
            .into(),
        sections: vec![vec![0]; 4096],
        decorations: vec![],
    };
    v.sections[0][0] = 1;
    v.sections[1][0] = 2;
    v.validate().unwrap();
    let mut calls = 0;
    let mut updates = vec![];
    let s = detect(&v, &Selection::new(&v), |percent| {
        calls += 1;
        // Each callback locks the crop on the server. Even the whole scan
        // should poll less often than once per row of this square footprint.
        assert!(calls < bounds.size()[2], "{calls} callbacks by {percent}%");
        if updates.last() != Some(&percent) {
            updates.push(percent);
        }
        Ok::<_, ()>(())
    })
    .unwrap();
    assert_eq!(updates, (0..=100).collect::<Vec<_>>());
    assert_eq!(s.class(v.bounds.offset([0, 0, 0])), Class::Construction);
    assert_eq!(s.class(v.bounds.offset([16, 0, 0])), Class::Uncertain);
    assert_eq!(s.class(v.bounds.offset([1023, 0, 1023])), Class::Unassessed);
}

#[test]
fn skip_is_checked_during_each_large_flood_fill() {
    // one band of soil under leaves, one wide river and a raised stone deck
    // with regular brick ribs. each connected group exceeds 32,768 positions
    let bounds = Bounds::from_corners([0, 0], [511, 255], -1, 0);
    let full = volume(bounds, |[x, y, _]| match (x, y) {
        (..=159, -1) => "dirt",
        (..=159, 0) => "oak_leaves",
        (160..=319, -1) => "water",
        (320.., 0) if x % 6 == 4 => "bricks",
        (320.., 0) => "stone",
        _ => "air",
    });
    // same scans, but no large connected groups
    let sparse = volume(bounds, |[x, y, _]| match (x, y) {
        (0, 0) => "bricks",
        (0, -1) => "water",
        _ => "air",
    });
    let scan = |v: &Volume| {
        let mut calls = Vec::new();
        let s = detect(v, &Selection::new(v), |percent| {
            assert!(calls.len() < 1024, "polled per block at {percent}%");
            calls.push(percent);
            Ok::<_, ()>(())
        })
        .unwrap();
        (calls, s)
    };
    let (control, baseline) = scan(&sparse);
    assert_eq!(
        baseline.class(bounds.offset([511, 0, 255])),
        Class::Unassessed
    );
    let (calls, s) = scan(&full);
    for (x, y, class) in [
        (159, -1, Class::Terrain),
        (159, 0, Class::Terrain),
        (319, -1, Class::Terrain),
        (320, 0, Class::Construction),
        (511, 0, Class::Construction),
    ] {
        assert_eq!(s.class(bounds.offset([x, y, 255])), class, "{x},{y}");
    }
    // check for Skip during the ground, water, vegetation, fragment and deck walks
    for phase in [20..=20, 82..=85, 86..=91, 92..=95, 96..=99] {
        let count = |c: &[u8]| c.iter().filter(|v| phase.contains(*v)).count();
        assert!(
            count(&calls) > count(&control),
            "no extra check in {phase:?}"
        );
    }
}

#[test]
fn even_a_one_cell_pool_can_be_skipped_during_the_fluid_pass() {
    let b = Bounds::from_corners([0, 0], [0, 0], 0, 0);
    for fluid in ["water", "lava"] {
        let v = volume(b, |_| fluid);
        let previous = Selection::new(&v);
        let mut updates = Vec::new();
        let s = detect(&v, &previous, |percent| {
            updates.push(percent);
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(s.class(0), Class::Uncertain, "{fluid}");
        assert!(updates.is_sorted(), "{fluid} {updates:?}");
        let result = detect(&v, &previous, |percent| match percent {
            82..=85 => Err("skip"),
            _ => Ok(()),
        });
        assert!(matches!(result, Err("skip")), "{fluid} {updates:?}");
    }
}
