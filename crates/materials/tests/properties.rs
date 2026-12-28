use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Write,
    sync::OnceLock,
};

use blueprint::{Bounds, Decoration, MaterialRequest, Selection, State, Volume};
use materials::recipe::{Batch, Book, Graph, Source};
use minecraft::assets::GameData;
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use zip::{ZipWriter, write::SimpleFileOptions};

fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x7c92_14e8_b5a3_06df)
            ^ salt;
        RngSeed::Fixed(seed)
    };
    ProptestConfig {
        cases,
        max_shrink_iters: 10_000,
        rng_seed,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        ..default
    }
}

fn synthetic_game() -> &'static (GameData, Graph) {
    static CACHE: OnceLock<(GameData, Graph)> = OnceLock::new();
    CACHE.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("client.jar");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        for (name, body) in [
            ("version.json", r#"{"id":"1.21","world_version":3953}"#),
            ("assets/minecraft/blockstates/stone.json", "{}"),
            ("assets/minecraft/models/block/stone.json", "{}"),
            ("assets/minecraft/textures/block/stone.png", ""),
            (
                "assets/minecraft/lang/en_us.json",
                r#"{"block.minecraft.stone":"Stone","item.minecraft.coal":"Coal"}"#,
            ),
            (
                "data/minecraft/recipe/stone_bricks.json",
                r#"{"type":"minecraft:crafting_shaped","pattern":["ss","ss"],"key":{"s":{"item":"minecraft:stone"}},"result":{"id":"minecraft:stone_bricks","count":4}}"#,
            ),
            (
                "data/minecraft/recipe/stone_brick_stairs.json",
                r#"{"type":"minecraft:crafting_shaped","pattern":["b  ","bb ","bbb"],"key":{"b":{"item":"minecraft:stone_bricks"}},"result":{"id":"minecraft:stone_brick_stairs","count":4}}"#,
            ),
            (
                "data/minecraft/recipe/stone.json",
                r#"{"type":"minecraft:smelting","ingredient":{"item":"minecraft:cobblestone"},"result":{"id":"minecraft:stone"}}"#,
            ),
            (
                "data/minecraft/recipe/oak_planks.json",
                r#"{"type":"minecraft:crafting_shapeless","ingredients":[{"item":"minecraft:oak_log"}],"result":{"id":"minecraft:oak_planks","count":4}}"#,
            ),
            (
                "data/minecraft/recipe/oak_slab.json",
                r#"{"type":"minecraft:crafting_shaped","pattern":["ppp"],"key":{"p":{"item":"minecraft:oak_planks"}},"result":{"id":"minecraft:oak_slab","count":6}}"#,
            ),
            (
                "data/minecraft/recipe/oak_door.json",
                r#"{"type":"minecraft:crafting_shaped","pattern":["pp","pp","pp"],"key":{"p":{"item":"minecraft:oak_planks"}},"result":{"id":"minecraft:oak_door","count":3}}"#,
            ),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        for id in [
            "cobblestone",
            "coal",
            "stone",
            "stone_bricks",
            "stone_brick_stairs",
            "oak_log",
            "oak_planks",
            "oak_slab",
            "oak_door",
            "blue_bed",
            "white_candle",
            "snow",
            "torch",
            "item_frame",
            "diamond",
            "seagrass",
            "flower_pot",
            "dandelion",
        ] {
            zip.start_file(
                format!("assets/minecraft/models/item/{id}.json"),
                SimpleFileOptions::default(),
            )
            .unwrap();
        }
        zip.finish().unwrap();
        let game = GameData::load(&path, |_| Ok(())).unwrap();
        let graph = Book::read(&game).defaults();
        (game, graph)
    })
}

#[derive(Clone, Debug)]
struct GraphNodeSpec {
    gather: bool,
    has_batch: bool,
    yield_count: u64,
    smelt: bool,
    edges: Vec<(usize, u64)>,
}

fn graph_nodes() -> impl Strategy<Value = Vec<GraphNodeSpec>> {
    let edge = (
        0usize..10,
        prop_oneof![
            1 => Just(0u64),
            11 => 1u64..=5,
        ],
    );
    let node = (
        prop_oneof![1 => Just(true), 3 => Just(false)],
        prop_oneof![4 => Just(true), 1 => Just(false)],
        prop_oneof![1 => Just(0u64), 11 => 1u64..=6],
        any::<bool>(),
        prop::collection::vec(edge, 0..=3),
    )
        .prop_map(
            |(gather, has_batch, yield_count, smelt, edges)| GraphNodeSpec {
                gather,
                has_batch,
                yield_count,
                smelt,
                edges,
            },
        );
    prop::collection::vec(node, 1..=10)
}

#[derive(Clone, Debug)]
struct DagBatchSpec {
    smelt: bool,
    yield_count: u64,
    inputs: Vec<(usize, u64)>,
}

#[derive(Clone, Debug)]
struct DagCase {
    raw_count: usize,
    prods: Vec<DagBatchSpec>,
    demands: Vec<(usize, u64)>,
    perm_keys: Vec<u32>,
}

fn dag_case() -> impl Strategy<Value = DagCase> {
    let prod = (
        prop_oneof![1 => Just(true), 2 => Just(false)],
        1u64..=8,
        prop::collection::vec((0usize..16, 1u64..=4), 1..=3),
    )
        .prop_map(|(smelt, yield_count, inputs)| DagBatchSpec {
            smelt,
            yield_count: if smelt { 1 } else { yield_count },
            inputs,
        });
    let demand = (0usize..16, prop_oneof![1 => Just(0u64), 5 => 1u64..=25]);
    (
        2usize..=5,
        prop::collection::vec(prod, 2..=8),
        prop::collection::vec(demand, 1..=10),
        prop::collection::vec(any::<u32>(), 1..=10),
    )
        .prop_map(|(raw_count, prods, demands, perm_keys)| DagCase {
            raw_count,
            prods,
            demands,
            perm_keys,
        })
}

proptest! {
    #![proptest_config(prop_config(512, 20))]

    #[test]
    fn recipe_graph_cycles_and_topological_order_match_reachability(nodes in graph_nodes()) {
        let n = nodes.len();
        let ids: Vec<String> = (0..n).map(|i| format!("item_{i}")).collect();
        let mut gather = BTreeSet::new();
        for (i, node) in nodes.iter().enumerate() {
            if node.gather {
                gather.insert(ids[i].clone());
            }
        }
        let mut batches = BTreeMap::new();
        let mut active = vec![false; n];
        let mut reach = vec![vec![false; n]; n];
        for (i, node) in nodes.iter().enumerate() {
            if !node.has_batch {
                continue;
            }
            let mut ingredients = BTreeMap::new();
            for &(j_raw, qty) in &node.edges {
                let j = j_raw % n;
                ingredients.insert(ids[j].clone(), qty);
            }
            let valid = !gather.contains(&ids[i])
                && node.yield_count != 0
                && !ingredients.is_empty()
                && ingredients.values().all(|&q| q != 0);
            if valid {
                active[i] = true;
                for ing in ingredients.keys() {
                    if let Some(j) = ids.iter().position(|other| other == ing) {
                        reach[i][j] = true;
                    }
                }
            }
            batches.insert(
                ids[i].clone(),
                Batch {
                    yield_count: node.yield_count,
                    ingredients,
                    smelt: node.smelt,
                },
            );
        }

        for row in &mut reach {
            for (cell, &is_active) in row.iter_mut().zip(&active) {
                if !is_active {
                    *cell = false;
                }
            }
        }
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    reach[i][j] |= reach[i][k] && reach[k][j];
                }
            }
        }

        let graph = Graph::new(gather.clone(), batches);
        let order: Vec<&str> = graph.products().map(|(id, _)| id).collect();
        let unique: BTreeSet<&str> = order.iter().copied().collect();
        prop_assert_eq!(order.len(), unique.len());

        for (i, id) in ids.iter().enumerate() {
            if gather.contains(id) {
                prop_assert_eq!(graph.source(id), Source::Gather);
                prop_assert!(!unique.contains(id.as_str()));
            } else if !active[i] {
                prop_assert_eq!(graph.source(id), Source::Missing);
                prop_assert!(!unique.contains(id.as_str()));
            } else if reach[i][i] {
                prop_assert_eq!(graph.source(id), Source::Cycle);
                prop_assert!(!unique.contains(id.as_str()));
            } else {
                prop_assert!(matches!(graph.source(id), Source::Produce(_)), "id={}", id);
                let pos = order.iter().position(|&k| k == id).unwrap();
                for (j, other) in ids.iter().enumerate() {
                    if active[j] && !reach[j][j] && reach[i][j] {
                        let dep = order.iter().position(|&k| k == other).unwrap();
                        prop_assert!(pos < dep, "{}@{} should precede {}@{}", id, pos, other, dep);
                    }
                }
            }
        }
    }

    #[test]
    fn requirements_conserve_materials_on_replay_and_share_batches(case in dag_case()) {
        let mut gather: BTreeSet<String> = (0..case.raw_count).map(|i| format!("raw_{i}")).collect();
        gather.insert("coal".into());
        let mut items: Vec<String> = gather.iter().cloned().collect();
        let mut batches = BTreeMap::new();
        for (p, spec) in case.prods.iter().enumerate() {
            let name = format!("prod_{p}");
            let mut ingredients = BTreeMap::new();
            for &(pick_raw, qty) in &spec.inputs {
                let pick = &items[pick_raw % items.len()];
                *ingredients.entry(pick.clone()).or_insert(0) += qty;
            }
            batches.insert(
                name.clone(),
                Batch {
                    yield_count: spec.yield_count,
                    ingredients,
                    smelt: spec.smelt,
                },
            );
            items.push(name);
        }
        let graph = Graph::new(gather.clone(), batches);

        let mut demand_entries: Vec<(String, u64)> = Vec::new();
        let mut totals: BTreeMap<String, u64> = BTreeMap::new();
        for &(id_raw, qty) in &case.demands {
            let id = items[id_raw % items.len()].clone();
            demand_entries.push((id.clone(), qty));
            if qty > 0 {
                *totals.entry(id).or_default() += qty;
            }
        }

        let req = graph
            .requirements(
                demand_entries.iter().map(|(id, q)| (id.as_str(), *q)),
                || Ok(()),
            )
            .unwrap();

        for (&id, &amount) in &req {
            prop_assert!(gather.contains(id), "non-gather {}", id);
            prop_assert!(amount.is_some_and(|n| n > 0), "{}={:?}", id, amount);
        }

        // order, split, and zero invariance
        let mut shuffled: Vec<_> = demand_entries
            .iter()
            .enumerate()
            .map(|(i, e)| (case.perm_keys[i % case.perm_keys.len()], e.clone()))
            .collect();
        shuffled.sort_by_key(|(k, _)| *k);
        let req_shuffled = graph
            .requirements(shuffled.iter().map(|(_, (id, q))| (id.as_str(), *q)), || Ok(()))
            .unwrap();
        prop_assert_eq!(&req, &req_shuffled);

        let req_merged = graph
            .requirements(totals.iter().map(|(id, q)| (id.as_str(), *q)), || Ok(()))
            .unwrap();
        prop_assert_eq!(&req, &req_merged);

        // forward replay from raw inventory only
        let mut needed: BTreeMap<String, u64> = totals.clone();
        let mut runs_by_product: Vec<(&str, &Batch, u64)> = Vec::new();
        let mut total_smelts = 0u64;
        for (prod, batch) in graph.products() {
            let Some(amt) = needed.remove(prod) else {
                continue;
            };
            let runs = amt.div_ceil(batch.yield_count);
            if batch.smelt {
                total_smelts += runs;
            }
            for (ing, &units) in &batch.ingredients {
                *needed.entry(ing.clone()).or_default() += runs * units;
            }
            runs_by_product.push((prod, batch, runs));
        }

        let mut inv: BTreeMap<String, u64> = req
            .iter()
            .map(|(&id, opt)| (id.to_string(), opt.unwrap()))
            .collect();
        let fuel_coal = total_smelts.div_ceil(8);
        if fuel_coal > 0 {
            let coal = inv.get_mut("coal").expect("missing coal for smelting");
            prop_assert!(*coal >= fuel_coal, "coal={} < fuel={}", coal, fuel_coal);
            *coal -= fuel_coal;
        }
        for &(prod, batch, runs) in runs_by_product.iter().rev() {
            for (ing, &units) in &batch.ingredients {
                let take = runs * units;
                let have = inv.get_mut(ing).expect("missing ingredient");
                prop_assert!(*have >= take, "short on {} for {}: {} < {}", ing, prod, have, take);
                *have -= take;
            }
            *inv.entry(prod.to_string()).or_default() += runs * batch.yield_count;
        }
        for (id, &qty) in &totals {
            let have = inv.get_mut(id).expect("missing demanded output");
            prop_assert!(*have >= qty, "short on {}: {} < {}", id, have, qty);
            *have -= qty;
        }
        for (id, &leftover) in &inv {
            if gather.contains(id) {
                prop_assert_eq!(leftover, 0, "wasted raw {}", id);
            } else if let Source::Produce(batch) = graph.source(id) {
                prop_assert!(leftover < batch.yield_count, "over-crafted {}", id);
            }
        }

        let split_at = demand_entries.len() / 2;
        let part_a = graph
            .requirements(
                demand_entries[..split_at].iter().map(|(id, q)| (id.as_str(), *q)),
                || Ok(()),
            )
            .unwrap();
        let part_b = graph
            .requirements(
                demand_entries[split_at..].iter().map(|(id, q)| (id.as_str(), *q)),
                || Ok(()),
            )
            .unwrap();
        for (&id, &combined) in &req {
            let sum = part_a.get(id).and_then(|v| *v).unwrap_or(0)
                + part_b.get(id).and_then(|v| *v).unwrap_or(0);
            prop_assert!(combined.unwrap() <= sum);
        }
    }

    #[test]
    fn unknown_cyclic_and_overflowing_demands_never_corrupt_unrelated_totals(
        with_broken_dep in any::<bool>(),
        planks_n in 1u64..=50,
        brick_n in 1u64..=30,
        overflow_extra in 1u64..=100,
    ) {
        let mut gather = BTreeSet::from(["sand", "coal", "clay"].map(String::from));
        gather.insert("oak_log".into());
        let mut batches = BTreeMap::from([
            (
                "glass".into(),
                Batch {
                    yield_count: 1,
                    ingredients: BTreeMap::from([("sand".into(), 1)]),
                    smelt: true,
                },
            ),
            (
                "brick".into(),
                Batch {
                    yield_count: 1,
                    ingredients: BTreeMap::from([("clay".into(), 1)]),
                    smelt: true,
                },
            ),
            (
                "planks".into(),
                Batch {
                    yield_count: 4,
                    ingredients: BTreeMap::from([("oak_log".into(), 1)]),
                    smelt: false,
                },
            ),
            (
                "huge".into(),
                Batch {
                    yield_count: 1,
                    ingredients: BTreeMap::from([("sand".into(), 9)]),
                    smelt: false,
                },
            ),
            (
                "loop_a".into(),
                Batch {
                    yield_count: 1,
                    ingredients: BTreeMap::from([("loop_b".into(), 1)]),
                    smelt: false,
                },
            ),
            (
                "loop_b".into(),
                Batch {
                    yield_count: 1,
                    ingredients: BTreeMap::from([("loop_a".into(), 1)]),
                    smelt: false,
                },
            ),
        ]);
        if with_broken_dep {
            batches.insert(
                "broken_dep".into(),
                Batch {
                    yield_count: 2,
                    ingredients: BTreeMap::from([("nonexistent".into(), 3)]),
                    smelt: false,
                },
            );
        }
        let graph = Graph::new(gather, batches);
        let overflow_n = u64::MAX / 9 + overflow_extra;
        let req = graph
            .requirements(
                [
                    ("planks", planks_n),
                    ("brick", brick_n),
                    ("huge", overflow_n),
                    ("loop_a", 5),
                    ("unknown_item", 3),
                ],
                || Ok(()),
            )
            .unwrap();
        prop_assert_eq!(req.get("sand"), Some(&None));
        prop_assert_eq!(req.get("loop_a"), Some(&None));
        prop_assert_eq!(req.get("unknown_item"), Some(&None));
        prop_assert_eq!(req.get("oak_log"), Some(&Some(planks_n.div_ceil(4))));
        prop_assert_eq!(req.get("clay"), Some(&Some(brick_n)));
        prop_assert_eq!(req.get("coal"), Some(&Some(brick_n.div_ceil(8))));
    }
}

proptest! {
    #![proptest_config(prop_config(128, 23))]

    #[test]
    fn layer_item_totals_sum_to_whole_build_and_exclusions_never_increase_totals(
        raw_cells in prop::collection::vec(0usize..18, 120),
        dec_anchors in prop::collection::vec(0u32..120, 0..=3),
        init_exclude in prop::collection::vec(0u8..4, 124),
        more_exclude in prop::collection::vec(0u8..3, 120),
    ) {
        let (game, graph) = synthetic_game();
        let state = |name: &str, props: &[(&str, &str)]| State {
            name: format!("minecraft:{name}"),
            properties: props
                .iter()
                .map(|&(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        let palette = vec![
            state("air", &[]),
            state("stone", &[]),
            state("stone_brick_stairs", &[("facing", "east")]),
            state("oak_slab", &[("type", "bottom")]),
            state("oak_slab", &[("type", "double")]),
            state("oak_slab", &[("type", "top"), ("waterlogged", "true")]),
            state("oak_door", &[("half", "lower")]),
            state("oak_door", &[("half", "upper")]),
            state("white_candle", &[("candles", "3")]),
            state("snow", &[("layers", "5")]),
            state("potted_dandelion", &[]),
            state("tall_seagrass", &[("half", "lower")]),
            state("tall_seagrass", &[("half", "upper")]),
        ];

        let bounds = Bounds::from_corners([-2, -1], [2, 2], -1, 4)
            .validate()
            .unwrap();
        let [_, h, _] = bounds.size();
        let mut cells = vec![0u16; bounds.volume() as usize];
        for (key, &raw) in raw_cells.iter().enumerate() {
            if raw < 6 {
                continue;
            }
            let p = bounds.point(key as u32);
            let choice = (raw - 6) + 1;
            if (choice == 6 || choice == 11) && p[1] < bounds.max[1] {
                cells[key] = choice as u16;
                let above = bounds.offset([p[0], p[1] + 1, p[2]]);
                cells[above as usize] = (choice + 1) as u16;
            } else if choice != 7 && choice != 12 {
                cells[key] = choice as u16;
            }
        }
        let sections = (0..bounds.sections().volume())
            .map(|slot| {
                let sec = bounds.section(slot);
                (0..sec.volume())
                    .map(|local| cells[bounds.offset(sec.point(local)) as usize])
                    .collect()
            })
            .collect();
        let decorations: Vec<_> = dec_anchors
            .iter()
            .enumerate()
            .map(|(i, &raw)| {
                let anchor = bounds.point(raw % bounds.volume());
                Decoration {
                    id: format!("f{i}"),
                    kind: "minecraft:item_frame".into(),
                    anchor,
                    position: anchor.map(|c| f64::from(c) + 0.5),
                    rotation: [0.; 2],
                    details: BTreeMap::from([("Item".into(), r#"{"id":"minecraft:diamond"}"#.into())]),
                }
            })
            .collect();
        let volume = Volume {
            bounds,
            palette,
            decorations,
            sections,
        };
        volume.validate().unwrap();

        let mut selection = Selection::new(&volume);
        for k in 0..volume.bounds.volume() {
            if cells[k as usize] != 0 && init_exclude[k as usize] == 0 {
                selection.set_override(k, Some(false));
            }
        }
        for i in 0..volume.decorations.len() {
            if init_exclude[120 + i] == 0 {
                selection.set_override(volume.decoration_key(i), Some(false));
            }
        }

        let whole = materials::count(
            &volume,
            &selection,
            game,
            graph,
            MaterialRequest::default(),
            || Ok(()),
        )
        .unwrap();
        let whole_items: BTreeMap<&str, u64> = whole
            .items
            .iter()
            .map(|r| (r.id.as_str(), r.total))
            .collect();
        let whole_res: BTreeMap<&str, Option<u64>> = whole
            .resources
            .iter()
            .map(|r| (r.id.as_str(), r.total))
            .collect();

        let mut layer_items: BTreeMap<String, u64> = BTreeMap::new();
        let mut layer_res_sum: BTreeMap<String, u64> = BTreeMap::new();
        for layer in 0..h {
            let part = materials::count(
                &volume,
                &selection,
                game,
                graph,
                MaterialRequest {
                    layer: Some(layer),
                    after: None,
                },
                || Ok(()),
            )
            .unwrap();
            for row in part.items {
                *layer_items.entry(row.id).or_default() += row.total;
            }
            for row in part.resources {
                if let Some(n) = row.total {
                    *layer_res_sum.entry(row.id).or_default() += n;
                }
            }
        }
        let layer_view: BTreeMap<&str, u64> =
            layer_items.iter().map(|(k, &v)| (k.as_str(), v)).collect();
        prop_assert_eq!(&layer_view, &whole_items);
        for (&id, &opt) in &whole_res {
            if let Some(total) = opt {
                let per_layer = layer_res_sum.get(id).copied().unwrap_or(0);
                prop_assert!(total <= per_layer);
            }
        }

        let mut smaller = selection.clone();
        for k in 0..volume.bounds.volume() {
            if cells[k as usize] != 0 && smaller.included(k) && more_exclude[k as usize] == 0 {
                smaller.set_override(k, Some(false));
            }
        }
        let reduced = materials::count(
            &volume,
            &smaller,
            game,
            graph,
            MaterialRequest::default(),
            || Ok(()),
        )
        .unwrap();
        for row in &reduced.items {
            let before = whole_items.get(row.id.as_str()).copied().unwrap_or(0);
            prop_assert!(row.total <= before);
        }
    }
}
