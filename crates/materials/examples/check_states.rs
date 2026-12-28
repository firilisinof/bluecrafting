// optional exhaustive check against the matching local block property report
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};

use anyhow::{Context, Result, ensure};
use blueprint::{Bounds, MaterialRequest, NoticeKind, Selection, State, Volume};
use materials::recipe::Book;
use minecraft::assets::GameData;

type Schema = BTreeMap<String, (BTreeMap<String, Vec<String>>, BTreeMap<String, String>)>;

// these property combinations have no static geometry in the vanilla definitions
fn empty_model(block: &State) -> bool {
    match block.id() {
        "moving_piston" => true,
        "pitcher_crop" => {
            block.property("half") == "upper" && matches!(block.property("age"), "0" | "1" | "2")
        }
        id if id.ends_with("_wall") => {
            block.property("up") == "false"
                && ["north", "south", "west", "east"]
                    .iter()
                    .all(|side| block.property(side) == "none")
        }
        _ => false,
    }
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let jar = args.next().context("Supply a local client JAR")?;
    let game = GameData::load(Path::new(&jar), |_| Ok(()))?;
    let file = args
        .next()
        .context("Supply a local block property report")?;
    let schema: Schema = serde_json::from_slice(&fs::read(file)?)?;
    let definitions: BTreeSet<_> = game
        .files()
        .filter_map(|(name, _)| {
            name.strip_prefix("assets/minecraft/blockstates/")?
                .strip_suffix(".json")
        })
        .filter(|s| !matches!(*s, "item_frame" | "glow_item_frame"))
        .collect();
    ensure!(
        definitions
            .iter()
            .copied()
            .eq(schema.keys().map(String::as_str)),
        "Block IDs do not match Java {}",
        game.version()
    );

    let mut states = Vec::new();
    for (id, (fields, default)) in schema {
        let start = states.len();
        states.push(State {
            name: format!("minecraft:{id}"),
            properties: Default::default(),
        });
        ensure!(fields.len() == default.len(), "Missing property in {id}");
        for (key, choices) in fields {
            ensure!(
                default.get(&key).is_some_and(|v| choices.contains(v)),
                "Invalid {id} default for {key}"
            );
            let end = states.len();
            ensure!(
                choices.len() <= (100_000 - start) / (end - start),
                "Too many states in {id}"
            );
            for _ in 1..choices.len() {
                states.extend_from_within(start..end);
            }
            for (group, choice) in states[start..].chunks_mut(end - start).zip(choices) {
                for state in group {
                    state.properties.insert(key.clone(), choice.clone());
                }
            }
        }
        ensure!(states.len() <= 100_000, "Too many block states");
    }

    let graph = Book::read(&game).defaults();
    let mut unsupported = BTreeMap::<_, usize>::new();
    let mut items = BTreeSet::new();
    let mut volume = Volume {
        bounds: Bounds::from_corners([0, 0], [0, 0], 0, 0),
        palette: vec![State {
            name: "minecraft:air".into(),
            properties: Default::default(),
        }],
        sections: vec![vec![0]],
        decorations: vec![],
    };
    for batch in states.chunks(64) {
        volume.palette.truncate(1);
        volume.palette.extend_from_slice(batch);
        let models = game.bake(&volume, || Ok(()))?;
        for (i, s) in batch.iter().enumerate() {
            if models.states[i + 1].missing {
                ensure!(empty_model(s), "Cannot render {s:?}");
                *unsupported.entry(s.id()).or_default() += 1;
            }
            volume.sections[0][0] = (i + 1) as u16;
            let report = materials::count(
                &volume,
                &Selection::default(),
                &game,
                &graph,
                MaterialRequest::default(),
                || Ok(()),
            )?;
            ensure!(
                !report.notices.iter().any(|n| n.kind == NoticeKind::Unknown),
                "Unknown item for {s:?}"
            );
            ensure!(
                s.air()
                    || !report.items.is_empty()
                    || report
                        .notices
                        .iter()
                        .any(|n| matches!(n.kind, NoticeKind::Survival | NoticeKind::Flowing)),
                "No placement for {s:?}"
            );
            items.extend(report.items.into_iter().map(|row| row.id));
        }
    }
    println!(
        "Java {}. Checked {} individual block states and {} item IDs. Empty geometry {unsupported:?}",
        game.version(),
        states.len(),
        items.len()
    );
    Ok(())
}
