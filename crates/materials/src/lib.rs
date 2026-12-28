mod mapping;
mod parts;
pub mod recipe;

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use blueprint::{ItemTotal, MaterialRequest, Materials, Notice, NoticeKind, Selection, Volume};
use minecraft::assets::GameData;
use parts::Part;

#[derive(Default, Clone, Copy)]
struct Hits {
    count: u64,
    key: u32,
}

impl Hits {
    fn record(&mut self, key: u32, count: u64, after: Option<u32>) {
        let order = |k| (after.is_some_and(|a| k <= a), k);
        if self.count == 0 || order(key) < order(self.key) {
            self.key = key
        }
        self.count += count;
    }
}

#[derive(Default, Clone, Copy)]
struct Frequency {
    placed: Hits,
    split: Hits,
    above: Hits,
}

struct List<'a> {
    game: &'a GameData,
    after: Option<u32>,
    items: BTreeMap<String, u64>,
    notices: BTreeMap<(NoticeKind, String), Hits>,
}

impl List<'_> {
    fn notice(&mut self, kind: NoticeKind, id: &str, hits: Hits) {
        self.notices
            .entry((kind, id.to_string()))
            .or_default()
            .record(hits.key, hits.count, self.after);
    }

    fn finish(self, graph: &recipe::Graph, check: impl FnMut() -> Result<()>) -> Result<Materials> {
        let mut resources: Vec<_> = graph
            .requirements(self.items.iter().map(|(id, &n)| (id.as_str(), n)), check)?
            .into_iter()
            .map(|(id, total)| ItemTotal {
                id: id.to_string(),
                name: label(self.game, id),
                total,
            })
            .collect();
        resources.sort_by(|a, b| {
            let group = |row: &ItemTotal<Option<u64>>| (row.total.is_none(), row.id == "coal");
            group(a)
                .cmp(&group(b))
                .then(b.total.cmp(&a.total))
                .then(a.name.cmp(&b.name))
                .then(a.id.cmp(&b.id))
        });
        let mut items: Vec<_> = self
            .items
            .into_iter()
            .map(|(id, total)| {
                let name = label(self.game, &id);
                ItemTotal { id, name, total }
            })
            .collect();
        items.sort_by(|a, b| {
            b.total
                .cmp(&a.total)
                .then(a.name.cmp(&b.name))
                .then(a.id.cmp(&b.id))
        });
        let notices = self
            .notices
            .into_iter()
            .map(|((kind, id), hits)| Notice {
                kind,
                name: self.game.label(&id),
                id,
                key: hits.key,
                multiple: hits.count > 1,
            })
            .collect();
        Ok(Materials {
            items,
            resources,
            notices,
        })
    }
}

fn label(game: &GameData, id: &str) -> String {
    match id {
        "water" => "Water source".into(),
        "lava" => "Lava source".into(),
        _ => game.label(id),
    }
}

pub fn count(
    volume: &Volume,
    selection: &Selection,
    game: &GameData,
    graph: &recipe::Graph,
    request: MaterialRequest,
    mut check: impl FnMut() -> Result<()>,
) -> Result<Materials> {
    let MaterialRequest { layer, after } = request;
    let [_, h, _] = volume.bounds.size();
    ensure!(
        layer.is_none_or(|n| n < h),
        "Choose a layer within the build."
    );
    check()?;
    // aggregate by state first, so item and language lookup runs once per variant
    let mut freq = vec![Frequency::default(); volume.palette.len()];
    let pairs: Vec<_> = volume.palette.iter().map(parts::paired).collect();
    let mut rows = 0u32;
    volume.try_visit_rows(layer, |base, width, cells| -> Result<()> {
        rows += 1;
        if rows.is_multiple_of(2048) {
            check()?
        }
        if cells == [0] {
            return Ok(());
        }
        for i in 0..width {
            let index = cells[if cells.len() == 1 { 0 } else { i }] as usize;
            let key = base + i as u32;
            if index == 0 || !selection.included(key) {
                continue;
            }
            let entry = &mut freq[index];
            if pairs[index] {
                let state = &volume.palette[index];
                match parts::part(volume, selection, key, state) {
                    Part::Whole => (),
                    Part::Split => entry.split.record(key, 1, after),
                    Part::Companion => {
                        if state.property("half") == "upper" {
                            entry.above.record(key, 1, after);
                        }
                        continue;
                    }
                }
            }
            entry.placed.record(key, 1, after);
        }
        Ok(())
    })?;
    let mut list = List {
        game,
        after,
        items: BTreeMap::new(),
        notices: BTreeMap::new(),
    };
    for (state, n) in volume.palette.iter().zip(freq) {
        list.contained_water(state, n.placed);
        list.contained_water(state, n.above);
        if layer.is_some() && n.above.count > 0 {
            list.notice(NoticeKind::FromBelow, state.id(), n.above)
        }
        if n.split.count > 0 {
            list.notice(NoticeKind::Split, state.id(), n.split)
        }
        if n.placed.count > 0 && !state.air() {
            list.block(state, n.placed)
        }
    }
    for (i, detail) in volume.decorations.iter().enumerate() {
        if i.is_multiple_of(512) {
            check()?
        }
        if detail.attached()
            || layer.is_some_and(|n| n != detail.anchor[1].abs_diff(volume.bounds.min[1]))
        {
            continue;
        }
        let key = volume.decoration_key(i);
        if selection.included(key) {
            list.decoration(detail, Hits { key, count: 1 });
        }
    }
    ensure!(
        list.notices.len() <= 4096,
        "Too many distinct unsupported blocks. Choose a smaller crop."
    );
    check()?;
    list.finish(graph, check)
}
