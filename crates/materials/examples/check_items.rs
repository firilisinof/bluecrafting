// audit the real local archive separately from the distributable fixtures
use anyhow::{Context, Result, ensure};
use blueprint::{Bounds, MaterialRequest, NoticeKind, Selection, State, Volume};
use materials::recipe::{Book, Source};
use minecraft::assets::GameData;
use std::{env, path::Path};

fn main() -> Result<()> {
    let jar = env::args_os()
        .nth(1)
        .context("Supply a local Java client JAR")?;
    let game = GameData::load(Path::new(&jar), |_| Ok(()))?;
    let graph = Book::read(&game).defaults();
    let prefix = if game.version().data() >= 4189 {
        "assets/minecraft/items/"
    } else {
        "assets/minecraft/models/item/"
    };
    let inventory: std::collections::BTreeSet<_> = game
        .files()
        .filter_map(|(name, _)| name.strip_prefix(prefix)?.strip_suffix(".json"))
        .collect();
    let mut distinct = std::collections::BTreeSet::new();
    let mut total = 0;
    let mut unsupported = vec![];
    let mut unknown = vec![];
    let mut v = Volume {
        bounds: Bounds::from_corners([0, 0], [0, 0], 0, 0),
        palette: ["air", "air"]
            .map(|s| State {
                name: format!("minecraft:{s}"),
                properties: Default::default(),
            })
            .to_vec(),
        sections: vec![vec![1]],
        decorations: vec![],
    };
    for (name, _) in game.files() {
        let Some(id) = name
            .strip_prefix("assets/minecraft/blockstates/")
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        total += 1;
        v.palette[1].name = format!("minecraft:{id}");
        let report = materials::count(
            &v,
            &Selection::default(),
            &game,
            &graph,
            MaterialRequest::default(),
            || Ok(()),
        )?;
        for item in &report.items {
            distinct.insert(item.id.clone());
            ensure!(
                matches!(item.id.as_str(), "water" | "lava")
                    || inventory.contains(item.id.as_str()),
                "Block {id} mapped to {} without a corresponding item",
                item.id
            );
        }
        if report.notices.iter().any(|n| n.kind == NoticeKind::Unknown) {
            unknown.push(id);
        } else if report
            .notices
            .iter()
            .any(|n| n.kind == NoticeKind::Survival)
        {
            unsupported.push(id);
        } else {
            ensure!(
                v.palette[1].air() || !report.items.is_empty(),
                "No placement for {id}"
            );
        }
    }
    println!(
        "{total} Java block IDs, {} explicit survival limitations, {} unknown",
        unsupported.len(),
        unknown.len()
    );
    println!("Survival limitations {unsupported:?}");
    let names: Vec<_> = distinct.into_iter().collect();
    let mut unresolved = Vec::new();
    for id in &names {
        match graph.source(id) {
            Source::Cycle => anyhow::bail!("Unresolved recipe cycle for {id}"),
            Source::Missing => unresolved.push(id.as_str()),
            _ => (),
        }
    }
    println!("Items without a known conversion {unresolved:?}");
    let mut missing = Vec::new();
    for group in names.chunks(32) {
        let models = game.inventory(group)?;
        for (id, shape) in group.iter().zip(models.states) {
            if shape.missing || shape.start == shape.end {
                missing.push(id)
            }
        }
    }
    println!(
        "{} distinct items, missing pictures {missing:?}",
        names.len()
    );
    ensure!(
        missing.is_empty(),
        "Missing inventory geometry in the intact archive"
    );
    ensure!(unknown.is_empty(), "No mapping for {unknown:?}");
    ensure!(
        unresolved == ["chipped_anvil", "damaged_anvil"],
        "Unexpected recipe gaps in Java {}",
        game.version()
    );
    if game.version() == blueprint::JavaVersion::V1_21 {
        ensure!(total == 1062, "Expected the full Java 1.21 registry");
    }
    Ok(())
}
