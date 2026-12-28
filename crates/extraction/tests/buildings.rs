#[path = "buildings/boundaries.rs"]
mod boundaries;
#[path = "buildings/landscape.rs"]
mod landscape;
mod support;

use Cell::*;
use blueprint::{Bounds, Class, Selection};
use extraction::detect;

#[derive(Clone, Copy)]
enum Cell {
    Build(&'static str),
    Outside(&'static str),
    Air,
}

fn hillside(y: i32, grade: i32) -> Cell {
    match grade - y {
        0 => Outside("grass_block"),
        1..=2 => Outside("dirt"),
        3.. => Outside("stone"),
        _ => Air,
    }
}

fn timber([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-5..=5, 1, -3..=3) => Build("oak_planks"),
        (-6..=6, 6, -4..=4) => Build("spruce_slab"),
        (-5 | 5, 2..=5, -3 | 3) => Build("oak_log"),
        (0, 2..=3, 3) => Air,
        (-5 | 5, 3..=4, -1..=1) => Build("glass_pane"),
        (-5 | 5, 2..=5, -3..=3) | (-4..=4, 2..=5, -3 | 3) => Build("spruce_planks"),
        (8, 1..=4, 4) => Outside("oak_log"),
        (7..=9, 4 | 5, 3..=5) => Outside("oak_leaves"),
        (-8, 1, -3..=3) => Outside("short_grass"),
        _ => hillside(y, 0),
    }
}

fn stone([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (0, 1..=2, -4) => Air,
        (-5..=5, 0 | 6, -4..=4) | (-5 | 5, 1..=5, -4..=4) | (-4..=4, 1..=5, -4 | 4) => {
            Build("stone")
        }
        // the floor touches the same rock all the way down
        (_, ..=-1, _) => Outside("stone"),
        _ => hillside(y, 0),
    }
}

fn terrace([x, y, z]: [i32; 3]) -> Cell {
    let grade = (x + 12) / 4;
    match (x, y, z) {
        (-7 | 0 | 7, ..=5, -4 | 4) if y > grade => Build("stone"),
        (-7..=7, 6, -4..=4) => Build("andesite"),
        (-7 | 7, 7..=9, -4..=4) | (-6..=6, 7..=9, -4 | 4) => Build("bricks"),
        (-8..=8, 10, -5..=5) => Build("stone_slab"),
        _ => hillside(y, grade),
    }
}

fn cellar([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-4..=4, -5, -3..=3) => Build("stone"),
        (-4 | 4, -4..=4, -3..=3) | (-3..=3, -4..=4, -3 | 3) => Build("stone_bricks"),
        (1, -4..=0, 2) => Build("ladder"),
        (-3..=3, 0, -2..=2) => Build("birch_planks"),
        (-3..=3, -4..=-1, -2..=2) => Air,
        (-5..=5, 5, -4..=4) => Build("stone"),
        _ => hillside(y, 0),
    }
}

fn garden([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-6 | 6, 1..=2, -5..=5) | (-5..=5, 1..=2, -5 | 5) => Build("bricks"),
        (-5..=5, 1, -4..=4) => Build("dirt"),
        (0, 2..=5, 0) => Build("oak_log"),
        (-2..=2, 5 | 6, -2..=2) => Build("oak_leaves"),
        (-4 | 4, 2, -3..=3) => Build("poppy"),
        (8, 1, -3..=3) => Outside("poppy"),
        _ => hillside(y, 0),
    }
}

fn arch([x, y, z]: [i32; 3]) -> Cell {
    let grade = if x.abs() >= 7 { 2 } else { -5 };
    match (x.abs(), y, z) {
        (0..=8, 3, -2..=2) => Build("stone"),
        (0..=8, 4, -2 | 2) => Build("cobblestone_wall"),
        (5..=6, -4..=2, -2..=2) | (3..=4, 2, -2..=2) => Build("stone"),
        (_, -4, _) if grade == -5 => Outside("water"),
        _ => hillside(y, grade),
    }
}

fn dugout([x, y, z]: [i32; 3]) -> Cell {
    let grade = if z > 2 { 0 } else { (3 - z).min(5) };
    match (x, y, z) {
        (-3..=3, 0, -3..=3) => Build("deepslate_tiles"),
        (0, 1..=2, 3) => Air,
        (-3 | 3, 1..=3, -3..=3) | (-2..=2, 1..=3, -3 | 3) => Build("spruce_planks"),
        (-2..=2, 1..=3, -2..=2) => Air,
        (-3..=3, 4, -3..=3) => Build("stone"),
        _ => hillside(y, grade),
    }
}

struct Site {
    name: &'static str,
    bottom: i32,
    block: fn([i32; 3]) -> Cell,
}

const CALIBRATION: &[Site] = &[
    Site {
        name: "wood on grass",
        bottom: 0,
        block: timber,
    },
    Site {
        name: "plain stone",
        bottom: -3,
        block: stone,
    },
    Site {
        name: "hillside",
        bottom: 0,
        block: terrace,
    },
    Site {
        name: "cellar",
        bottom: -7,
        block: cellar,
    },
    Site {
        name: "walled garden",
        bottom: 0,
        block: garden,
    },
];
const HOLDOUT: &[Site] = &[
    Site {
        name: "ravine bridge",
        bottom: -6,
        block: arch,
    },
    Site {
        name: "buried cabin",
        bottom: -1,
        block: dugout,
    },
];

impl Site {
    fn bounds(&self) -> Bounds {
        Bounds::from_corners([-12, -10], [12, 10], self.bottom, 10)
    }

    fn inventory(&self) -> (u32, u32) {
        let b = self.bounds();
        let (mut built, mut outside) = (0, 0);
        for k in 0..b.volume() {
            match (self.block)(b.point(k)) {
                Build(_) => built += 1,
                Outside(_) => outside += 1,
                Air => {}
            }
        }
        (built, outside)
    }

    fn score(&self) -> (u32, u32, u32) {
        let bounds = self.bounds();
        let v = support::volume(bounds, |p| match (self.block)(p) {
            Build(id) | Outside(id) => id,
            Air => "air",
        });
        let result = detect(&v, &Selection::new(&v), |_| Ok::<_, ()>(())).unwrap();
        let (mut missed, mut extra, mut uncertain) = (0, 0, 0);
        for key in 0..bounds.volume() {
            match (self.block)(bounds.point(key)) {
                Air => continue,
                Build(_) => missed += u32::from(!result.included(key)),
                Outside(_) => extra += u32::from(result.included(key)),
            }
            assert_ne!(result.class(key), Class::Unassessed);
            uncertain += u32::from(result.class(key) == Class::Uncertain);
        }
        println!(
            "{} missed {missed}, extra {extra}, uncertain {uncertain}",
            self.name
        );
        (missed, extra, uncertain)
    }
}

#[test]
fn label_inventory() {
    let expected = [
        (320, 553),
        (376, 2001),
        (468, 1911),
        (453, 3822),
        (254, 532),
        (279, 3067),
        (168, 2250),
    ];
    assert_eq!(expected.len(), CALIBRATION.len() + HOLDOUT.len());
    for (s, counts) in CALIBRATION.iter().chain(HOLDOUT).zip(expected) {
        assert_eq!(s.inventory(), counts, "{}", s.name);
    }
}

#[test]
fn labeled_buildings() {
    // count both kinds of error and keep an eye on changes in confidence
    let uncertain = [16, 376, 27, 162, 166];
    assert_eq!(CALIBRATION.len(), uncertain.len());
    for (s, u) in CALIBRATION.iter().zip(uncertain) {
        assert_eq!(s.score(), (0, 0, u), "{}", s.name);
    }
}

#[test]
fn reserved_buildings_after_freeze() {
    // first measured at fe6b293, these are regression bounds, not tuning targets
    let measured = [(76, 0, 104), (0, 49, 98)];
    assert_eq!(HOLDOUT.len(), measured.len());
    for (s, (missed, extra, unsure)) in HOLDOUT.iter().zip(measured) {
        let (m, e, u) = s.score();
        assert!(m <= missed && e <= extra && u <= unsure, "{}", s.name);
    }
}
