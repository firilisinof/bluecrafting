use super::{Cell, Cell::*, Site, hillside};

// stone posts stand on the riverbed. the outer pair reach almost to the bank
fn wharf([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-8..=8, 3..=5, -4..=4) => Build("stone"),
        (-8..=8, 6, -4 | 4) => Build("stone_brick_wall"),
        (-7..=-6 | -1..=0 | 5..=6, -3..=2, -3..=-2 | 2..=3) => Build("stone"),
        (_, ..=-4, _) => Outside("stone"),
        (_, ..=0, _) if x.abs() >= 10 => hillside(y, 0),
        (_, ..=-1, _) => Outside("water"),
        _ => Air,
    }
}

// one edge of the gallery shares a wall with a natural rock ledge
fn gallery([x, y, z]: [i32; 3]) -> Cell {
    let bed = if x <= -6 {
        3
    } else if x < 0 {
        -1
    } else {
        -2
    };
    match (x, y, z) {
        (-5..=6, 5..=6, -7..=7) => Build("andesite"),
        (-5..=6, 7, -7 | 7) | (-5 | 6, 7, -6..=6) => Build("cut_sandstone_slab"),
        (-5 | 5, ..=4, -5..=-4 | 4..=5) if y > bed => Build("stone"),
        (-1..=0, ..=4, -1..=0) if y > bed => Build("stone"),
        _ if y <= bed => Outside("stone"),
        _ => Air,
    }
}

// a continuous hillside covers the ceiling. solid rock lies just below the floor
fn vault([x, y, z]: [i32; 3]) -> Cell {
    let grade = if z < -5 { -4 } else { 3 };
    match (x, y, z) {
        (-6..=6, -4, -5..=3) => Build("stone"),
        (-6..=6, 1, -5..=3) => Build("bricks"),
        (-1..=1, -3..=-1, -5) => Air,
        (-6 | 6, -3..=0, -5..=3) | (-5..=5, -3..=0, -5 | 3) => Build("bricks"),
        (-5..=5, -3..=0, -4..=2) => Air,
        (_, ..=-5, _) => Outside("stone"),
        _ => hillside(y, grade),
    }
}

// connected shallow water reaches only the north edge. a small landing projects into the inlet
fn inlet([x, y, z]: [i32; 3]) -> Cell {
    let lake = z <= 6 && (x - z.div_euclid(3)).abs() <= 5;
    match (x, y, z) {
        (1..=9, 2, -2..=1) => Build("oak_planks"),
        (2 | 4, -1..=1, -2 | 1) => Build("stripped_oak_log"),
        (-4..=-3, 0, -4..=-2) => Outside("seagrass"),
        (_, -1..=0, _) if lake => Outside("water"),
        _ => hillside(y, if lake { -2 } else { 0 }),
    }
}

// a shallow pool, a fountain with a falling stream and a stone-lined canal reaching the edge
fn waterworks([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-8..=-3, 1, -6..=-2) | (3..=7, 1, -6..=-2) => Build("water"),
        (-9..=-2, 0..=1, -7..=-1) | (2..=8, 0..=1, -7..=-1) => Build("stone_bricks"),
        (5, 2..=4, -4) => Build("water"),
        (-12..=4, 0, 4..=6) => Build("water"),
        (-12..=5, 0..=1, 3 | 7) | (5, 0..=1, 4..=6) => Build("stone_bricks"),
        _ => hillside(y, 0),
    }
}

const CALIBRATION: &[Site] = &[
    Site {
        name: "stone wharf",
        bottom: -6,
        block: wharf,
    },
    Site {
        name: "rock gallery",
        bottom: -5,
        block: gallery,
    },
    Site {
        name: "earthen vault",
        bottom: -7,
        block: vault,
    },
    Site {
        name: "winding inlet",
        bottom: -3,
        block: inlet,
    },
    Site {
        name: "pool, fountain and canal",
        bottom: -3,
        block: waterworks,
    },
];

// separate from the calibration sites. keep predictions sealed until the second freeze
fn viaduct([x, y, z]: [i32; 3]) -> Cell {
    let grade = if z.abs() >= 8 { 1 } else { -3 };
    match (x, y, z) {
        (-2..=3, 3..=4, -9..=9) => Build("stone"),
        (-2 | 3, 5, -9..=9) => Build("cobblestone_wall"),
        (-1..=2, -2..=2, -6 | 0 | 6) => Build("stone"),
        (_, ..=-3, _) => Outside("andesite"),
        (_, ..=0, _) if grade < 0 => Outside("water"),
        _ => hillside(y, grade),
    }
}

fn root_cellar([x, y, z]: [i32; 3]) -> Cell {
    match (x, y, z) {
        (-4..=2, -2, -4..=4) => Build("andesite"),
        (-4..=2, 3, -4..=4) => Build("oak_planks"),
        (2, -1..=0, 0) => Build("oak_door"),
        (-4 | 2, -1..=2, -4..=4) | (-3..=1, -1..=2, -4 | 4) => Build("cobblestone"),
        (-3..=1, -1..=2, -3..=3) => Air,
        (_, ..=-3, _) => Outside("granite"),
        _ => hillside(
            y,
            if x > 2 {
                -2
            } else if z >= 1 {
                5
            } else {
                4
            },
        ),
    }
}

fn jetty([x, y, z]: [i32; 3]) -> Cell {
    let pond =
        (x >= -4 && (-8..=3).contains(&z)) || ((-9..=2).contains(&x) && (-2..=6).contains(&z));
    match (x, y, z) {
        (-10..=-2, 2, 1..=3) | (-4..=1, 2, 4..=5) => Build("spruce_slab"),
        (-8 | -3, -1..=1, 1 | 3) | (0, -1..=1, 5) => Build("oak_fence"),
        (-3, 3..=5, 1) => Build("oak_fence"),
        (-3, 6, 1) => Build("lantern"),
        (_, -1..=0, _) if pond => Outside("water"),
        _ => hillside(y, if pond { -2 } else { 0 }),
    }
}

const RESERVED: &[Site] = &[
    Site {
        name: "viaduct",
        bottom: -5,
        block: viaduct,
    },
    Site {
        name: "root cellar",
        bottom: -6,
        block: root_cellar,
    },
    Site {
        name: "jetty",
        bottom: -4,
        block: jetty,
    },
];

#[test]
fn landscape_inventory() {
    let counts = [
        (637, 3204),
        (476, 2940),
        (385, 4198),
        (48, 2092),
        (342, 1905),
        (326, 3264),
        (238, 4287),
        (58, 2615),
    ];
    assert_eq!(counts.len(), CALIBRATION.len() + RESERVED.len());
    for (site, expected) in CALIBRATION.iter().chain(RESERVED).zip(counts) {
        assert_eq!(site.inventory(), expected, "{}", site.name);
    }
}

#[test]
fn landscape_scores() {
    for site in CALIBRATION {
        let (missed, extra, _) = site.score();
        assert_eq!((missed, extra), (0, 0), "{}", site.name);
    }
}

#[test]
fn reserved_landscapes_after_second_freeze() {
    let uncertain = [84, 63, 0];
    assert_eq!(RESERVED.len(), uncertain.len());
    for (site, bound) in RESERVED.iter().zip(uncertain) {
        let (missed, extra, unsure) = site.score();
        assert_eq!((missed, extra), (0, 0), "{}", site.name);
        assert!(unsure <= bound, "{}", site.name);
    }
}
