use std::{collections::BTreeMap, io::Cursor};

use blueprint::{Bounds, Class, Selection, State, Volume};

use super::{
    Result, Score,
    fixture::{self, Label},
    region,
};

// translate the original probe onto chunk and section seams without relabeling cells
#[test]
fn same_floor_at_native_and_split_origins() -> Result<()> {
    let section = region::read_section(Cursor::new(fixture::scratch_region()?), -1)?;
    for [ox, oy, oz] in [[0, 0, 0], [-8, 13, -8], [11, -2, 10]] {
        let bounds = Bounds::from_corners([ox, oz], [ox + 15, oz + 15], -16 + oy, oy - 1);
        let mut palette = vec![State {
            name: "minecraft:air".into(),
            properties: BTreeMap::new(),
        }];
        let sections = (0..bounds.sections().volume())
            .map(|slot| {
                let b = bounds.section(slot);
                (0..b.volume())
                    .map(|k| {
                        let [x, y, z] = b.point(k);
                        let state = section.at(x - ox, y - oy, z - oz).unwrap();
                        let state = State {
                            name: state.name.clone(),
                            properties: state.properties.clone(),
                        };
                        palette.iter().position(|v| v == &state).unwrap_or_else(|| {
                            palette.push(state);
                            palette.len() - 1
                        }) as u16
                    })
                    .collect()
            })
            .collect();
        let volume = Volume {
            bounds,
            palette,
            sections,
            decorations: Vec::new(),
        };
        volume.validate()?;
        let proposed =
            extraction::detect(&volume, &Selection::new(&volume), |_| Ok::<_, &str>(()))?;
        let mut scores = BTreeMap::<Label, Score>::new();
        for (x, y, z, label) in fixture::labeled_cells() {
            if label == Label::Air {
                continue;
            }
            let key = bounds.offset([x + ox, y + oy, z + oz]);
            let score = scores.entry(label).or_default();
            score.total += 1;
            score.errors += usize::from(proposed.included(key) == label.is_terrain());
            score.uncertain += usize::from(proposed.class(key) == Class::Uncertain);
        }
        println!("Origin {:?}: {scores:?}", bounds.min);
        for label in [Label::Basement, Label::Foundation, Label::Wall] {
            assert_eq!(scores[&label].errors, 0, "{label:?}");
        }
        assert_eq!(scores[&Label::Basement].uncertain, 36);
        assert_eq!(scores[&Label::Cliff].errors, 0);
        assert_eq!(scores[&Label::Ground].errors, 0);
        assert_eq!(scores[&Label::Foundation].uncertain, 0);
    }
    Ok(())
}
