use std::{collections::BTreeSet, env, path::Path, time::Instant};

use anyhow::{Context, Result};
use blueprint::Bounds;
use minecraft::{Source, assets::GameData};

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let jar = args
        .next()
        .context("Pass the local client JAR and a world")?;
    let world = args.next().context("Pass a world")?;
    let start = Instant::now();
    let data = GameData::load(Path::new(&jar), |_| Ok(()))?;
    println!(
        "{} game resources, {} bytes in {:?}",
        data.files().count(),
        data.files().map(|(_, b)| b.len()).sum::<usize>(),
        start.elapsed()
    );
    let source = Source::open(Path::new(&world), |_| Ok(()))?;
    let crop = source.crop(
        0,
        Bounds::from_corners([577, 1094], [761, 1299], 70, 319),
        |_| Ok(()),
    )?;
    let mut empty = BTreeSet::new();
    let mut failed = BTreeSet::new();
    let mut resolved = 0;
    for state in &crop.palette {
        if state.air() {
            continue;
        }
        match data.resolve(state) {
            Ok(parts) if parts.iter().all(|p| p.elements.is_empty()) => {
                empty.insert(state.id());
            }
            Ok(_) => resolved += 1,
            Err(e) => {
                failed.insert(format!("{} ({e:#})", state.id()));
            }
        }
    }
    println!(
        "{} palette entries, {resolved} states with elements, special models {empty:?}, failed {failed:?}",
        crop.palette.len()
    );
    Ok(())
}
