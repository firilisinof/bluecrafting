// audit the real local archive separately from the distributable fixtures
use anyhow::{Context, Result, ensure};
use blueprint::{Bounds, MaterialRequest, NoticeKind, Selection, State, Volume};
use minecraft::assets::GameData;
use std::{env, path::Path};

fn main() -> Result<()> {
    let jar = env::args_os()
        .nth(1)
        .context("Supply a local 1.21 client JAR")?;
    let game = GameData::load(Path::new(&jar), |_| Ok(()))?;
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
            MaterialRequest::default(),
            || Ok(()),
        )?;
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
    ensure!(unknown.is_empty(), "No mapping for {unknown:?}");
    ensure!(total == 1062, "Expected the full Java 1.21 registry");
    Ok(())
}
