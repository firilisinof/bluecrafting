//! Compare every Overworld chunk in two private inputs, including decorations.
use std::{collections::BTreeMap, env, path::PathBuf, time::Instant};

use anyhow::{Context, Result, ensure};
use minecraft::{RegionKind, Source};

fn main() -> Result<()> {
    let paths = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    ensure!(paths.len() == 2, "expected WORLD_FOLDER WORLD_ZIP");
    let start = Instant::now();
    let a = Source::open(&paths[0], |_| Ok(()))?;
    let b = Source::open(&paths[1], |_| Ok(()))?;
    let info = a.worlds().first().context("missing world")?;
    let other = b.worlds().first().context("missing ZIP world")?;
    ensure!(
        (info.version, info.spawn, &info.name) == (other.version, other.spawn, &other.name),
        "world metadata mismatch"
    );
    let regions = a.terrain_regions(0)?;
    ensure!(regions == b.terrain_regions(0)?, "different region lists");
    println!(
        "Version {}, spawn {:?}, {} regions",
        info.version,
        info.spawn,
        regions.len()
    );
    let mut full = 0;
    let mut partial = 0;
    let mut kinds = BTreeMap::<String, usize>::new();
    for [rx, rz] in regions {
        let raw = a
            .region_bytes(0, RegionKind::Terrain, rx, rz, false)?
            .context("missing file")?;
        for (i, location) in raw
            .get(..4096)
            .context("invalid region")?
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
        {
            if *location == [0; 4] {
                continue;
            }
            let x = rx * 32 + (i % 32) as i32;
            let z = rz * 32 + (i / 32) as i32;
            let chunk = a.chunk(0, x, z, true)?;
            ensure!(
                chunk == b.chunk(0, x, z, true)?,
                "different chunk at {x},{z}"
            );
            if let Some(c) = chunk {
                full += 1;
                for d in c.decorations {
                    *kinds.entry(d.kind).or_default() += 1;
                }
            } else {
                partial += 1;
            }
        }
    }
    println!(
        "{full} full, {partial} incomplete, {kinds:?} in {:?}",
        start.elapsed()
    );
    Ok(())
}
