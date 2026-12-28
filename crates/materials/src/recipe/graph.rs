use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq)]
pub struct Batch {
    pub yield_count: u64,
    pub ingredients: BTreeMap<String, u64>,
    pub smelt: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Source<'a> {
    Gather,
    Produce(&'a Batch),
    Missing,
    Cycle,
}

pub struct Graph {
    gather: BTreeSet<String>,
    batches: BTreeMap<String, Batch>,
    cycles: BTreeSet<String>,
    order: Vec<String>,
}

impl Graph {
    pub fn new(gather: BTreeSet<String>, mut batches: BTreeMap<String, Batch>) -> Self {
        batches.retain(|id, b| {
            !gather.contains(id)
                && b.yield_count != 0
                && !b.ingredients.is_empty()
                && b.ingredients.values().all(|n| *n != 0)
        });
        let (order, cycles) = dependencies(&batches);
        Self {
            gather,
            batches,
            cycles,
            order,
        }
    }

    pub fn source(&self, id: &str) -> Source<'_> {
        if self.gather.contains(id) {
            Source::Gather
        } else if self.cycles.contains(id) {
            Source::Cycle
        } else if let Some(batch) = self.batches.get(id) {
            Source::Produce(batch)
        } else {
            Source::Missing
        }
    }

    /// Outputs precede their ingredients, so all requests reach a batch before it runs.
    pub fn products(&self) -> impl Iterator<Item = (&str, &Batch)> {
        self.order.iter().map(|id| (id.as_str(), &self.batches[id]))
    }
}

// kosaraju's two passes distinguish an entire cycle from its inputs and consumers
fn dependencies(batches: &BTreeMap<String, Batch>) -> (Vec<String>, BTreeSet<String>) {
    let mut order = Vec::new();
    let mut reverse: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    // explicit stacks also bound call depth on a damaged archive
    for start in batches.keys() {
        let mut visits = vec![(start.as_str(), false)];
        while let Some((id, leaving)) = visits.pop() {
            if leaving {
                order.push(id);
            } else if seen.insert(id) {
                visits.push((id, true));
                for input in batches[id]
                    .ingredients
                    .keys()
                    .filter(|k| batches.contains_key(*k))
                {
                    reverse.entry(input).or_default().push(id);
                    visits.push((input, false));
                }
            }
        }
    }
    order.reverse();
    seen.clear();
    let mut cycles = BTreeSet::new();
    for &start in &order {
        if !seen.insert(start) {
            continue;
        }
        let mut group = vec![start];
        let mut index = 0;
        while index < group.len() {
            if let Some(users) = reverse.get(group[index]) {
                group.extend(users.iter().copied().filter(|&id| seen.insert(id)));
            }
            index += 1;
        }
        if group.len() > 1 || batches[start].ingredients.contains_key(start) {
            cycles.extend(group.into_iter().map(str::to_string));
        }
    }
    let products = order
        .into_iter()
        .filter(|id| !cycles.contains(*id))
        .map(str::to_string)
        .collect();
    (products, cycles)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(inputs: &[&str]) -> Batch {
        Batch {
            yield_count: 1,
            ingredients: inputs.iter().map(|i| (i.to_string(), 1)).collect(),
            smelt: false,
        }
    }

    #[test]
    fn reciprocal_self_and_indirect_loops_stop_without_losing_other_branches() {
        let graph = Graph::new(
            BTreeSet::from(["coal".into()]),
            BTreeMap::from([
                ("coal".into(), make(&["coal_block"])),
                ("coal_block".into(), make(&["coal"])),
                ("iron_ingot".into(), make(&["iron_block"])),
                ("iron_block".into(), make(&["iron_ingot"])),
                ("template".into(), make(&["template", "diamond"])),
                ("a".into(), make(&["b", "c"])),
                ("b".into(), make(&["c"])),
                ("c".into(), make(&["a"])),
                ("fixture".into(), make(&["a", "coal_block", "missing"])),
                ("empty".into(), make(&[])),
            ]),
        );
        for id in ["iron_ingot", "iron_block", "template", "a", "b", "c"] {
            assert_eq!(graph.source(id), Source::Cycle);
        }
        assert_eq!(graph.source("coal"), Source::Gather);
        assert_eq!(graph.source("missing"), Source::Missing);
        assert_eq!(graph.source("empty"), Source::Missing);
        assert_eq!(
            graph.products().map(|(id, _)| id).collect::<Vec<_>>(),
            ["fixture", "coal_block"]
        );
    }

    #[test]
    fn all_consumers_precede_a_shared_input() {
        let graph = Graph::new(
            BTreeSet::new(),
            BTreeMap::from([
                ("stairs".into(), make(&["bricks"])),
                ("slabs".into(), make(&["bricks"])),
                ("bricks".into(), make(&["stone"])),
                ("stone".into(), make(&["cobblestone"])),
            ]),
        );
        let order: Vec<_> = graph.products().map(|(id, _)| id).collect();
        assert_eq!(order.len(), 4);
        assert_eq!(&order[2..], ["bricks", "stone"]);
    }

    #[test]
    fn all_three_node_graphs_agree_with_reachability() {
        let ids = ["a", "b", "c"];
        for mask in 0..512 {
            let mut steps = BTreeMap::new();
            let mut reach = [[false; 3]; 3];
            for (i, id) in ids.iter().enumerate() {
                let mut inputs = vec!["sand"];
                for (j, other) in ids.iter().enumerate() {
                    if mask & (1 << (3 * i + j)) != 0 {
                        reach[i][j] = true;
                        inputs.push(other);
                    }
                }
                steps.insert(id.to_string(), make(&inputs));
            }
            let graph = Graph::new(BTreeSet::new(), steps);
            let order: Vec<_> = graph.products().map(|(id, _)| id).collect();
            for k in 0..3 {
                for i in 0..3 {
                    for j in 0..3 {
                        reach[i][j] |= reach[i][k] && reach[k][j];
                    }
                }
            }
            for (i, id) in ids.iter().enumerate() {
                assert_eq!(graph.source(id) == Source::Cycle, reach[i][i]);
                let Some(pos) = order.iter().position(|k| k == id) else {
                    assert!(reach[i][i]);
                    continue;
                };
                for (j, other) in ids.iter().enumerate() {
                    if !reach[j][j] && reach[i][j] {
                        assert!(pos < order.iter().position(|k| k == other).unwrap());
                    }
                }
            }
        }
    }
}
