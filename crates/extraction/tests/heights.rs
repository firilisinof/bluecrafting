use blueprint::{BOTTOM, Bounds, Decoration, State, TOP, Volume};
use extraction::suggest_heights;

fn sample(bounds: Bounds, block: fn(i32, i32, i32) -> &'static str) -> Volume {
    let mut names = vec!["air"];
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|key| {
                    let [x, y, z] = b.point(key);
                    let name = block(x, y, z);
                    names.iter().position(|&id| id == name).unwrap_or_else(|| {
                        names.push(name);
                        names.len() - 1
                    }) as u16
                })
                .collect()
        })
        .collect();
    Volume {
        bounds,
        palette: names
            .into_iter()
            .map(|name| State {
                name: format!("minecraft:{name}"),
                properties: Default::default(),
            })
            .collect(),
        decorations: vec![],
        sections,
    }
}

fn footprint() -> Bounds {
    Bounds::from_corners([-5, -5], [5, 5], 0, 0)
}

#[test]
fn grade_ignores_ravines_and_an_unrelated_underground_room() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (0, 0, _) => "stone_bricks",
            (0, 1..=4, _) => "air",
            (_, 8, _) => "sculk_sensor",
            (4, 25..=63, _) => "air",
            (_, ..=60, _) => "stone",
            (_, 61..=62, _) => "dirt",
            (_, 63, _) => "grass_block",
            (-2..=2, 64..=68, -2..=2) => "oak_planks",
            (-3..=3, 69, -3..=3) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([63, 69]));
}

#[test]
fn basement_walls_keep_their_stone_floor_across_tile_and_section_boundaries() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (-1..=1, -8..=13, -1..=1) if x != 0 || z != 0 => "stone_bricks",
            (0, -8..=13, 0) => "air",
            (_, ..=4, _) => "stone",
            (_, 5, _) if x < 0 => "grass_block",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-9, 13]));
}

#[test]
fn tight_stone_room_keeps_its_floor_and_roof() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (-4..=4, 82..=88, -4..=4) => "air",
            (_, ..=89, _) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([81, 89]));
}

#[test]
fn only_polygon_columns_and_anchored_decorations_extend_the_heights() {
    let shape = [[-5, -5], [5, -5], [-5, 5]];
    let range = suggest_heights(footprint(), &shape, |b| {
        let mut v = sample(b, |x, y, z| match (x, y, z) {
            (2, BOTTOM..=TOP, 2) => "gold_block",
            (_, ..=70, _) => "dirt",
            (0, 110, 0) => "oak_planks",
            _ => "air",
        });
        for (x, z, level) in [(0, 0, 120), (1, 1, 199)] {
            if b.contains([x, level, z]) {
                v.decorations.push(Decoration {
                    id: "art".into(),
                    kind: "minecraft:painting".into(),
                    position: [x as f64 + 0.5, level as f64, z as f64 + 0.5],
                    anchor: [x, level, z],
                    rotation: [0.; 2],
                    details: Default::default(),
                });
            }
        }
        Ok(v)
    });
    assert_eq!(range, Ok([110, 120]));
}

#[test]
fn lone_blocks_and_empty_or_invalid_footprints() {
    let one = Bounds::from_corners([1, 1], [1, 1], 0, 0);
    for expected in [BOTTOM, TOP] {
        assert_eq!(
            suggest_heights(one, &[], |b| {
                let mut v = sample(b, |_, _, _| "air");
                v.palette.push(State {
                    name: "minecraft:stone".into(),
                    properties: Default::default(),
                });
                let id = b.sections().offset([0, expected.div_euclid(16), 0]);
                let i = b.section(id).offset([1, expected, 1]);
                v.sections[id as usize][i as usize] = 1;
                Ok(v)
            }),
            Ok([expected, expected])
        );
    }
    assert!(
        suggest_heights(one, &[], |b| Ok(sample(b, |_, _, _| "air")))
            .unwrap_err()
            .contains("No blocks")
    );
    let huge = Bounds::from_corners([0, 0], [65536, 0], 0, 0);
    assert!(
        suggest_heights(huge, &[], |_| panic!())
            .unwrap_err()
            .contains("4,096")
    );
    assert!(suggest_heights(one, &[[0, 0]], |_| panic!()).is_err());
    let wide = Bounds::from_corners([0, 0], [1023, 1023], 0, 0);
    assert_eq!(
        suggest_heights(wide, &[], |b| {
            assert_eq!(b.size(), [128, 384, 128]);
            Err("Cancelled".into())
        }),
        Err("Cancelled".into())
    );
}

#[test]
fn an_unrelated_room_cannot_continue_a_basement_at_the_same_level() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |x, y, z| match (x, y, z) {
            (1, 0..=14, 0) | (1..=4, 0, 0) | (4, -4..=0, 0) => "bricks",
            (-4, -22..=0, 0) => "cobblestone",
            (_, ..=9, _) => "stone",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-5, 14]));
}

#[test]
fn no_ground_in_a_void_keeps_isolated_layers() {
    let range = suggest_heights(footprint(), &[], |b| {
        Ok(sample(b, |_, y, _| match y {
            -2 | 4 => "oak_planks",
            1 => "bedrock",
            _ => "air",
        }))
    });
    assert_eq!(range, Ok([-2, 4]));
}
