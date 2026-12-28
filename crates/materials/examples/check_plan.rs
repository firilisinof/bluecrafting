// replay production from the shopping list, using inventory instead of the planner's ordering
use std::{collections::BTreeMap, env, io, path::Path};

use anyhow::{Context, Result, ensure};
use blueprint::Materials;
use materials::recipe::{Book, Graph, Source};
use minecraft::assets::GameData;

type Counts = BTreeMap<String, u64>;

struct Inventory<'a> {
    graph: &'a Graph,
    stock: Counts,
    heat: u64,
    smelts: u64,
}

impl Inventory<'_> {
    fn take(&mut self, id: &str, n: u64, depth: usize) -> Result<()> {
        ensure!(depth < 64, "unexpected loop or depth at {id}");
        let spare = self.stock.entry(id.to_string()).or_default();
        let used = n.min(*spare);
        *spare -= used;
        let need = n - used;
        if need == 0 {
            return Ok(());
        }
        let Source::Produce(step) = self.graph.source(id) else {
            anyhow::bail!("short {need} {id}")
        };
        let runs = need.div_ceil(step.yield_count);
        for (input, cost) in &step.ingredients {
            self.take(input, runs * cost, depth + 1)
                .with_context(|| format!("making {n} {id}"))?;
        }
        if step.smelt {
            self.smelts += runs;
            let coal = runs.saturating_sub(self.heat).div_ceil(8);
            self.take("coal", coal, depth + 1)?;
            self.heat += coal * 8;
            self.heat -= runs;
        }
        self.stock
            .insert(id.to_string(), runs * step.yield_count - need);
        Ok(())
    }
}

fn replay(graph: &Graph, demand: &[(&str, u64)], stock: Counts) -> Result<(Counts, u64)> {
    let mut inv = Inventory {
        graph,
        stock,
        heat: 0,
        smelts: 0,
    };
    for &(id, n) in demand {
        inv.take(id, n, 0)?;
    }
    for (id, n) in &inv.stock {
        ensure!(
            graph.source(id) != Source::Gather || *n == 0,
            "unused raw resource {id}: {n}"
        );
    }
    ensure!(inv.heat < 8, "unused coal");
    Ok((inv.stock, inv.smelts))
}

fn supplies(graph: &Graph, demand: &[(&str, u64)]) -> Result<Counts> {
    graph
        .requirements(demand.iter().copied(), || Ok(()))?
        .into_iter()
        .map(|(id, n)| Ok((id.to_string(), n.with_context(|| format!("unknown {id}"))?)))
        .collect()
}

fn audit(graph: &Graph) -> Result<()> {
    let mut all = vec![];
    let mut tested = 0;
    for (i, (id, batch)) in graph.products().enumerate() {
        for n in [1, batch.yield_count, 2 * batch.yield_count + 1] {
            let demand = [(id, n)];
            replay(graph, &demand, supplies(graph, &demand)?)?;
            tested += 1;
        }
        all.push((id, (i as u64 * 73) % 401 + 1));
    }
    let stock = supplies(graph, &all)?;
    replay(graph, &all, stock.clone())?;
    all.reverse();
    replay(graph, &all, stock)?;
    println!(
        "{tested} individual plans and all {} products in both orders consumed the exact supplies",
        all.len()
    );
    for more in [0, 2] {
        let demand = [("stone_brick_stairs", 9), ("stone_bricks", more)];
        let stock = supplies(graph, &demand)?;
        ensure!(
            stock == Counts::from([("cobblestone".into(), 20), ("coal".into(), 3)]),
            "stairs cost {stock:?}"
        );
        let (spare, smelts) = replay(graph, &demand, stock)?;
        ensure!(
            smelts == 20 && spare["stone_bricks"] == 2 - more && spare["stone_brick_stairs"] == 3,
            "wrong surplus"
        );
        println!(
            "9 stairs, {more} bricks, {smelts} smelts, {} spare bricks and 3 spare stairs",
            spare["stone_bricks"]
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let jar = env::args_os()
        .nth(1)
        .context("Supply a local 1.21 client JAR")?;
    let game = GameData::load(Path::new(&jar), |_| Ok(()))?;
    let graph = Book::read(&game).defaults();
    if env::args_os().nth(2).is_none() {
        return audit(&graph);
    }
    let reports: Vec<Materials> = serde_json::from_reader(io::stdin().lock())?;
    for (i, report) in reports.iter().enumerate() {
        let demand: Vec<_> = report
            .items
            .iter()
            .map(|item| (item.id.as_str(), item.total))
            .collect();
        let stock = report
            .resources
            .iter()
            .map(|row| {
                Ok((
                    row.id.clone(),
                    row.total.with_context(|| format!("unknown {}", row.id))?,
                ))
            })
            .collect::<Result<Counts>>()?;
        ensure!(
            stock.len() == report.resources.len(),
            "duplicate resource row"
        );
        let (_, smelts) = replay(&graph, &demand, stock).with_context(|| format!("report {i}"))?;
        if i == 0 {
            println!(
                "Whole request: {smelts} smelts, {} coal for heat",
                smelts.div_ceil(8)
            );
        }
    }
    println!(
        "Replayed {} server reports without missing or unused raw items",
        reports.len()
    );
    Ok(())
}
