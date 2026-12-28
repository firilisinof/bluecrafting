use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Write,
};

use blueprint::{Bounds, Decoration, MaterialRequest, Selection, State, Volume};
use materials::recipe::{Batch, Book, Graph, Source};
use minecraft::assets::GameData;
use zip::{ZipWriter, write::SimpleFileOptions};

struct Rng(u64);

impl Rng {
    fn seeded(salt: u64) -> (Self, u64) {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x7c92_14e8_b5a3_06df)
            ^ salt;
        (Self(seed), seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn usize(&mut self, upper: usize) -> usize {
        (self.next() % upper as u64) as usize
    }

    fn range_u64(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next() % (hi - lo + 1)
    }

    fn bool(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.usize(i + 1);
            slice.swap(i, j);
        }
    }
}

fn synthetic_game() -> GameData {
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
    GameData::load(&path, |_| Ok(())).unwrap()
}

#[test]
fn recipe_graph_cycles_and_topological_order_match_reachability() {
    let (mut rng, seed) = Rng::seeded(20);
    for case in 0..300 {
        let n = rng.usize(10) + 1;
        let ids: Vec<String> = (0..n).map(|i| format!("item_{i}")).collect();
        let mut gather = BTreeSet::new();
        for id in &ids {
            if rng.usize(4) == 0 {
                gather.insert(id.clone());
            }
        }
        let mut batches = BTreeMap::new();
        let mut active = vec![false; n];
        let mut reach = vec![vec![false; n]; n];
        for (i, id) in ids.iter().enumerate() {
            if rng.usize(5) == 0 {
                continue;
            }
            let mut ingredients = BTreeMap::new();
            let edge_count = rng.usize(4);
            for _ in 0..edge_count {
                let j = rng.usize(n);
                let qty = if rng.usize(12) == 0 {
                    0
                } else {
                    rng.range_u64(1, 5)
                };
                ingredients.insert(ids[j].clone(), qty);
            }
            let yield_count = if rng.usize(12) == 0 {
                0
            } else {
                rng.range_u64(1, 6)
            };
            let valid = !gather.contains(id)
                && yield_count != 0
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
                id.clone(),
                Batch {
                    yield_count,
                    ingredients,
                    smelt: rng.bool(),
                },
            );
        }

        // prune edges to inactive targets before computing reachability on active batches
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
        assert_eq!(order.len(), unique.len(), "seed={seed} case={case}");

        for (i, id) in ids.iter().enumerate() {
            if gather.contains(id) {
                assert_eq!(graph.source(id), Source::Gather, "seed={seed} case={case}");
                assert!(!unique.contains(id.as_str()));
            } else if !active[i] {
                assert_eq!(graph.source(id), Source::Missing, "seed={seed} case={case}");
                assert!(!unique.contains(id.as_str()));
            } else if reach[i][i] {
                assert_eq!(graph.source(id), Source::Cycle, "seed={seed} case={case}");
                assert!(!unique.contains(id.as_str()));
            } else {
                assert!(
                    matches!(graph.source(id), Source::Produce(_)),
                    "seed={seed} case={case} id={id}"
                );
                let pos = order.iter().position(|&k| k == id).unwrap();
                for (j, other) in ids.iter().enumerate() {
                    if active[j] && !reach[j][j] && reach[i][j] {
                        let dep = order.iter().position(|&k| k == other).unwrap();
                        assert!(
                            pos < dep,
                            "seed={seed} case={case} {id}@{pos} should precede {other}@{dep}"
                        );
                    }
                }
            }
        }
    }
}

fn random_dag(rng: &mut Rng) -> (Graph, Vec<String>, BTreeSet<String>) {
    let raw_count = rng.usize(4) + 2;
    let prod_count = rng.usize(7) + 2;
    let mut gather: BTreeSet<String> = (0..raw_count).map(|i| format!("raw_{i}")).collect();
    gather.insert("coal".into());
    let mut all: Vec<String> = gather.iter().cloned().collect();
    let mut batches = BTreeMap::new();
    for p in 0..prod_count {
        let name = format!("prod_{p}");
        let mut ingredients = BTreeMap::new();
        let inputs = rng.usize(3) + 1;
        for _ in 0..inputs {
            let pick = &all[rng.usize(all.len())];
            *ingredients.entry(pick.clone()).or_insert(0) += rng.range_u64(1, 4);
        }
        let smelt = rng.usize(3) == 0;
        let yield_count = if smelt { 1 } else { rng.range_u64(1, 8) };
        batches.insert(
            name.clone(),
            Batch {
                yield_count,
                ingredients,
                smelt,
            },
        );
        all.push(name);
    }
    let graph = Graph::new(gather.clone(), batches);
    (graph, all, gather)
}

#[test]
fn requirements_conserve_materials_on_replay_and_share_batches() {
    let (mut rng, seed) = Rng::seeded(21);
    for case in 0..250 {
        let (graph, items, gather) = random_dag(&mut rng);

        // build a random demand multiset with duplicates and zeros
        let mut demand_entries: Vec<(String, u64)> = Vec::new();
        let mut totals: BTreeMap<String, u64> = BTreeMap::new();
        for _ in 0..rng.usize(10) + 1 {
            let id = items[rng.usize(items.len())].clone();
            let qty = if rng.usize(6) == 0 {
                0
            } else {
                rng.range_u64(1, 25)
            };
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

        // every returned entry must be a known positive gather resource
        for (&id, &amount) in &req {
            assert!(
                gather.contains(id),
                "seed={seed} case={case} non-gather {id}"
            );
            assert!(
                amount.is_some_and(|n| n > 0),
                "seed={seed} case={case} {id}={amount:?}"
            );
        }

        // order, split, and zero invariance
        let mut shuffled = demand_entries.clone();
        rng.shuffle(&mut shuffled);
        let req_shuffled = graph
            .requirements(shuffled.iter().map(|(id, q)| (id.as_str(), *q)), || Ok(()))
            .unwrap();
        assert_eq!(req, req_shuffled, "seed={seed} case={case} order sensitive");

        let req_merged = graph
            .requirements(totals.iter().map(|(id, q)| (id.as_str(), *q)), || Ok(()))
            .unwrap();
        assert_eq!(req, req_merged, "seed={seed} case={case} split sensitive");

        // compute exact runs per product top-down, then replay bottom-up from raw inventory only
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
        // consume furnace fuel from coal inventory first
        let fuel_coal = total_smelts.div_ceil(8);
        if fuel_coal > 0 {
            let coal = inv.get_mut("coal").expect("missing coal for smelting");
            assert!(
                *coal >= fuel_coal,
                "seed={seed} case={case} coal={coal} < fuel={fuel_coal}"
            );
            *coal -= fuel_coal;
        }
        // execute crafting batches in reverse topological order (raw -> final)
        for &(prod, batch, runs) in runs_by_product.iter().rev() {
            for (ing, &units) in &batch.ingredients {
                let take = runs * units;
                let have = inv.get_mut(ing).unwrap_or_else(|| {
                    panic!("seed={seed} case={case} missing ingredient {ing} for {prod}")
                });
                assert!(
                    *have >= take,
                    "seed={seed} case={case} short on {ing}: have {have}, need {take}"
                );
                *have -= take;
            }
            *inv.entry(prod.to_string()).or_default() += runs * batch.yield_count;
        }
        // fulfill original demands and check zero leftover raw resources and minimal spares
        for (id, &qty) in &totals {
            let have = inv
                .get_mut(id)
                .unwrap_or_else(|| panic!("seed={seed} case={case} missing demanded output {id}"));
            assert!(
                *have >= qty,
                "seed={seed} case={case} short on demand {id}: have {have}, need {qty}"
            );
            *have -= qty;
        }
        for (id, &leftover) in &inv {
            if gather.contains(id) {
                assert_eq!(
                    leftover, 0,
                    "seed={seed} case={case} wasted raw resource {id}: {leftover}"
                );
            } else if let Source::Produce(batch) = graph.source(id) {
                assert!(
                    leftover < batch.yield_count,
                    "seed={seed} case={case} over-crafted {id}: spare={leftover} yield={}",
                    batch.yield_count
                );
            }
        }

        // subadditivity: splitting demand A + B never costs fewer raw materials than combined
        let split_at = demand_entries.len() / 2;
        let part_a = graph
            .requirements(
                demand_entries[..split_at]
                    .iter()
                    .map(|(id, q)| (id.as_str(), *q)),
                || Ok(()),
            )
            .unwrap();
        let part_b = graph
            .requirements(
                demand_entries[split_at..]
                    .iter()
                    .map(|(id, q)| (id.as_str(), *q)),
                || Ok(()),
            )
            .unwrap();
        for (&id, &combined) in &req {
            let sum = part_a.get(id).and_then(|v| *v).unwrap_or(0)
                + part_b.get(id).and_then(|v| *v).unwrap_or(0);
            assert!(
                combined.unwrap() <= sum,
                "seed={seed} case={case} {id}: combined={combined:?} > separate={sum}"
            );
        }
    }
}

#[test]
fn unknown_cyclic_and_overflowing_demands_never_corrupt_unrelated_totals() {
    let (mut rng, seed) = Rng::seeded(22);
    for case in 0..120 {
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
        if rng.bool() {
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
        let planks_n = rng.range_u64(1, 50);
        let brick_n = rng.range_u64(1, 30);
        let overflow_n = u64::MAX / 9 + rng.range_u64(1, 100);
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
        // sand overflowed, so it must be None, never a wrapped finite number
        assert_eq!(req.get("sand"), Some(&None), "seed={seed} case={case}");
        assert_eq!(req.get("loop_a"), Some(&None), "seed={seed} case={case}");
        assert_eq!(
            req.get("unknown_item"),
            Some(&None),
            "seed={seed} case={case}"
        );
        // independent branches stay exact
        assert_eq!(
            req.get("oak_log"),
            Some(&Some(planks_n.div_ceil(4))),
            "seed={seed} case={case}"
        );
        assert_eq!(
            req.get("clay"),
            Some(&Some(brick_n)),
            "seed={seed} case={case}"
        );
        assert_eq!(
            req.get("coal"),
            Some(&Some(brick_n.div_ceil(8))),
            "seed={seed} case={case}"
        );
    }
}

#[test]
fn layer_item_totals_sum_to_whole_build_and_exclusions_never_increase_totals() {
    let game = synthetic_game();
    let graph = Book::read(&game).defaults();
    let (mut rng, seed) = Rng::seeded(23);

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

    for case in 0..80 {
        let bounds = Bounds::from_corners([-2, -1], [2, 2], -1, 4)
            .validate()
            .unwrap();
        let [_, h, _] = bounds.size();
        let mut cells = vec![0u16; bounds.volume() as usize];
        for key in 0..bounds.volume() {
            let p = bounds.point(key);
            if rng.usize(3) == 0 {
                continue;
            }
            let choice = rng.usize(palette.len() - 1) + 1;
            // place complete door or tall_seagrass pairs when room permits
            if (choice == 6 || choice == 11) && p[1] < bounds.max[1] {
                cells[key as usize] = choice as u16;
                let above = bounds.offset([p[0], p[1] + 1, p[2]]);
                cells[above as usize] = (choice + 1) as u16;
            } else if choice != 7 && choice != 12 {
                cells[key as usize] = choice as u16;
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
        let mut decorations = Vec::new();
        for i in 0..rng.usize(4) {
            let anchor = bounds.point(rng.usize(bounds.volume() as usize) as u32);
            decorations.push(Decoration {
                id: format!("f{i}"),
                kind: "minecraft:item_frame".into(),
                anchor,
                position: anchor.map(|c| f64::from(c) + 0.5),
                rotation: [0.; 2],
                details: BTreeMap::from([("Item".into(), r#"{"id":"minecraft:diamond"}"#.into())]),
            });
        }
        let volume = Volume {
            bounds,
            palette: palette.clone(),
            decorations,
            sections,
        };
        volume.validate().unwrap();

        let mut selection = Selection::new(&volume);
        for k in 0..volume.bounds.volume() {
            if cells[k as usize] != 0 && rng.usize(4) == 0 {
                selection.set_override(k, Some(false));
            }
        }
        for i in 0..volume.decorations.len() {
            if rng.usize(4) == 0 {
                selection.set_override(volume.decoration_key(i), Some(false));
            }
        }

        let whole = materials::count(
            &volume,
            &selection,
            &game,
            &graph,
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
                &game,
                &graph,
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
        assert_eq!(
            layer_view, whole_items,
            "seed={seed} case={case} layer sum != whole build"
        );
        for (&id, &opt) in &whole_res {
            if let Some(total) = opt {
                let per_layer = layer_res_sum.get(id).copied().unwrap_or(0);
                assert!(
                    total <= per_layer,
                    "seed={seed} case={case} resource {id}: whole={total} > sum_layers={per_layer}"
                );
            }
        }

        // excluding more blocks must never increase any item total
        let mut smaller = selection.clone();
        for k in 0..volume.bounds.volume() {
            if cells[k as usize] != 0 && smaller.included(k) && rng.usize(3) == 0 {
                smaller.set_override(k, Some(false));
            }
        }
        let reduced = materials::count(
            &volume,
            &smaller,
            &game,
            &graph,
            MaterialRequest::default(),
            || Ok(()),
        )
        .unwrap();
        for row in &reduced.items {
            let before = whole_items.get(row.id.as_str()).copied().unwrap_or(0);
            assert!(
                row.total <= before,
                "seed={seed} case={case} excluding increased {}: {} > {}",
                row.id,
                row.total,
                before
            );
        }
    }
}
