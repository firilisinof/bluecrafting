mod fixture;
mod region;

use std::collections::BTreeMap;
use std::io::Cursor;

use fixture::Label;
use region::Section;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(PartialEq, Eq, Debug)]
enum Suggestion {
    Terrain,
    Construction,
    Uncertain,
}

fn estimate(section: &Section, x: i32, y: i32, z: i32) -> Suggestion {
    match section.at(x, y, z).map(|state| state.name.as_str()) {
        Some("minecraft:stone") => {}
        Some("minecraft:air") | None => return Suggestion::Terrain,
        Some(_) => return Suggestion::Construction,
    }
    // an interruption below a stone can indicate a built floor over a void or masonry
    if (section.bottom..y).any(|h| {
        section
            .at(x, h, z)
            .is_some_and(|s| s.name != "minecraft:stone")
    }) {
        return Suggestion::Uncertain;
    }

    let neighbors = [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ];
    for (dx, dy, dz) in neighbors {
        if let Some(state) = section.at(x + dx, y + dy, z + dz)
            && !matches!(state.name.as_str(), "minecraft:stone" | "minecraft:air")
        {
            return Suggestion::Uncertain;
        }
    }
    Suggestion::Terrain
}

#[derive(Default, Debug)]
struct Score {
    total: usize,
    errors: usize,
    uncertain: usize,
}

fn compare(section: &Section) -> BTreeMap<Label, Score> {
    let mut scores = BTreeMap::<Label, Score>::new();
    for (x, y, z, label) in fixture::labeled_cells() {
        if label == Label::Air {
            continue;
        }
        let suggestion = estimate(section, x, y, z);
        let keep = suggestion != Suggestion::Terrain;
        let wanted = !label.is_terrain();
        let score = scores.entry(label).or_default();
        score.total += 1;
        score.uncertain += usize::from(suggestion == Suggestion::Uncertain);
        score.errors += usize::from(keep != wanted);
    }
    scores
}

fn main() -> Result<()> {
    let bytes = fixture::scratch_region()?;
    let section = region::read_section(Cursor::new(&bytes), -1)?;
    let stair = section.at(6, -5, 4).ok_or("missing sample stair")?;
    println!("Java 1.21 synthetic Anvil region, chunk (0, 0), Y -16 to -1");
    println!("(6, -5, 4) {} {:?}", stair.name, stair.properties);
    println!("Retain uncertain stone above a gap, above masonry or touching masonry.");
    for (label, score) in compare(&section) {
        let measure = if label.is_terrain() {
            "retained terrain"
        } else {
            "missed construction"
        };
        println!(
            "{label:?} {measure} {}/{} ({} uncertain)",
            score.errors, score.total, score.uncertain
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_region_preserves_axes_and_stair_state() -> Result<()> {
        let bytes = fixture::scratch_region()?;
        let section = region::read_section(Cursor::new(&bytes), -1)?;
        let stair = section.at(6, -5, 4).unwrap();
        assert_eq!(stair.name, "minecraft:stone_brick_stairs");
        assert_eq!(
            stair.properties,
            BTreeMap::from([
                ("facing".into(), "north".into()),
                ("half".into(), "top".into()),
                ("shape".into(), "straight".into()),
                ("waterlogged".into(), "false".into()),
            ])
        );
        assert_eq!(section.at(4, -5, 6).unwrap().name, "minecraft:air");
        assert_eq!(section.at(15, -16, 15).unwrap().name, "minecraft:stone");
        assert!(section.at(0, 0, 0).is_none());
        assert!(region::read_section(Cursor::new(&bytes), 0).is_err());
        assert!(region::read_section(Cursor::new(&bytes[..100]), -1).is_err());
        Ok(())
    }

    #[test]
    fn measures_missed_building_and_retained_terrain_separately() -> Result<()> {
        let bytes = fixture::scratch_region()?;
        let section = region::read_section(Cursor::new(&bytes), -1)?;
        let scores = compare(&section);
        for (label, total, errors, uncertain) in [
            (Label::Cliff, 768, 37, 37),
            (Label::Ground, 1008, 54, 54),
            (Label::Foundation, 72, 0, 72),
            (Label::Basement, 96, 16, 20),
            (Label::Wall, 66, 0, 0),
        ] {
            let score = &scores[&label];
            assert_eq!(
                (score.total, score.errors, score.uncertain),
                (total, errors, uncertain),
                "{label:?}"
            );
        }
        // the buried floor center is indistinguishable from stone below it
        assert_eq!(estimate(&section, 6, -14, 6), Suggestion::Terrain);
        Ok(())
    }
}

#[cfg(test)]
mod continuity;
