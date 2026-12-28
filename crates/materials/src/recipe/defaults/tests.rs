use super::*;
use crate::recipe::Source;
use minecraft::assets::GameData;

fn recipe(id: &str, method: Method, slot: &str) -> Recipe {
    Recipe {
        id: id.into(),
        method,
        yield_count: 1,
        slots: vec![vec![slot.into()]],
    }
}

#[test]
fn the_default_does_not_depend_on_file_order_or_a_cheaper_yield() {
    let mut cut = recipe("stairs", Method::Cut, "one_brick");
    cut.yield_count = 16;
    let mut options = vec![cut, recipe("other", Method::Craft, "bricks")];
    for _ in 0..2 {
        assert_eq!(choose("stairs", &options).unwrap().method, Method::Craft);
        options.reverse();
    }
    options.retain(|r| r.method == Method::Cut);
    assert_eq!(choose("stairs", &options).unwrap().method, Method::Cut);
    assert!(
        choose(
            "iron_ingot",
            &[recipe("iron_ingot", Method::Craft, "iron_block")]
        )
        .is_none()
    );
    for (good, alternative) in [
        ("sandstone", "chiseled_sandstone"),
        ("red_sandstone", "cut_red_sandstone"),
        ("oak_log", "dark_oak_log"),
        ("oak_planks", "acacia_planks"),
        ("white_wool", "blue_wool"),
        ("sand", "red_sand"),
        ("cobblestone", "blackstone"),
        ("coal", "charcoal"),
        ("birch_log", "birch_wood"),
        ("warped_stem", "stripped_warped_stem"),
        ("warped_stem", "warped_hyphae"),
    ] {
        for slots in [
            [good.into(), alternative.into()],
            [alternative.into(), good.into()],
        ] {
            assert_eq!(ingredient(&slots), Some(good));
        }
    }
}

#[test]
fn raw_metal_and_plant_choices_win_over_alphabetically_earlier_recipes() {
    let mut book = Book::default();
    for metal in ["iron", "copper", "gold"] {
        let ingot = format!("{metal}_ingot");
        let raw = format!("raw_{metal}");
        let ore = format!("deepslate_{metal}_ore");
        book.choices.insert(
            ingot.clone(),
            vec![
                recipe(&format!("{ingot}_from_smelting_{ore}"), Method::Smelt, &ore),
                recipe(&format!("{ingot}_from_smelting_{raw}"), Method::Smelt, &raw),
            ],
        );
    }
    for (product, preferred, alternative) in [
        ("sugar", "sugar_cane", "honey_bottle"),
        ("red_dye", "poppy", "beetroot"),
        ("light_gray_dye", "oxeye_daisy", "azure_bluet"),
    ] {
        let from = |input| recipe(&format!("{product}_from_{input}"), Method::Craft, input);
        book.choices
            .insert(product.into(), vec![from(alternative), from(preferred)]);
    }
    // nine smelts share two coal, the three crafting operations use none
    let demand = [
        ("iron_ingot", 3),
        ("copper_ingot", 3),
        ("gold_ingot", 3),
        ("sugar", 1),
        ("red_dye", 1),
        ("light_gray_dye", 1),
    ];
    for _ in 0..2 {
        let graph = book.defaults();
        let raw = graph.requirements(demand, || Ok(())).unwrap();
        assert_eq!(
            raw,
            BTreeMap::from([
                ("raw_iron", Some(3)),
                ("raw_copper", Some(3)),
                ("raw_gold", Some(3)),
                ("coal", Some(2)),
                ("sugar_cane", Some(1)),
                ("poppy", Some(1)),
                ("oxeye_daisy", Some(1)),
            ])
        );
        for options in book.choices.values_mut() {
            options.reverse();
        }
    }
}

#[test]
fn a_missing_recipe_is_not_a_gathering_rule() {
    let graph = Book::default().defaults();
    for id in [
        "coal",
        "granite",
        "andesite",
        "oak_log",
        "tuff",
        "white_wool",
        "dirt",
        "oak_leaves",
    ] {
        assert_eq!(graph.source(id), Source::Gather);
    }
    for id in [
        "stone",
        "chiseled_stone_bricks",
        "mystery",
        "decorated_pot",
        "black_shulker_box",
    ] {
        assert_eq!(graph.source(id), Source::Missing);
    }
}

#[test]
#[ignore = "requires a matching local Java client archive"]
fn audit_client_recipes_defaults() {
    let path = std::env::var_os("BLUECRAFTING_JAR").unwrap();
    let game = GameData::load(std::path::Path::new(&path), |_| Ok(())).unwrap();
    let book = Book::read(&game);
    let graph = book.defaults();
    let mut missing = Vec::new();
    let mut cycles = Vec::new();
    let mut bad_ids = Vec::new();
    let mut gather_count = 0;
    for id in gather(game.version().data()) {
        if !matches!(id.as_str(), "water" | "lava") && !game.has_item(&id) {
            bad_ids.push(id);
        }
        gather_count += 1;
    }
    for id in book.choices.keys() {
        match graph.source(id) {
            Source::Cycle => cycles.push(id),
            Source::Missing => missing.push((id.as_str(), "no recipe")),
            Source::Gather | Source::Produce(_) => (),
        }
    }
    let mut count = 0;
    for (id, batch) in graph.products() {
        count += 1;
        if !game.has_item(id) {
            bad_ids.push(id.to_string());
        }
        for item in batch.ingredients.keys() {
            if matches!(graph.source(item), Source::Missing | Source::Cycle) {
                missing.push((id, item));
            }
        }
        if let Some(options) = book.choices.get(id) {
            assert!(
                options.iter().any(|r| {
                    let mut expected = BTreeMap::new();
                    for slot in &r.slots {
                        let Some(key) = slot.iter().find(|k| batch.ingredients.contains_key(*k))
                        else {
                            return false;
                        };
                        *expected.entry(key.clone()).or_default() += 1;
                    }
                    expected == batch.ingredients
                        && r.yield_count == batch.yield_count
                        && batch.smelt == (r.method == Method::Smelt)
                }),
                "{id}: {batch:?}"
            );
        }
    }
    println!(
        "{gather_count} gathering rules and {count} products. Cycles {cycles:?}, missing {missing:?}, invalid IDs {bad_ids:?}"
    );
    assert!(missing.is_empty() && cycles.is_empty() && bad_ids.is_empty());
    let check = |id: &str, produces: u64, smelt: bool, inputs: &[(&str, u64)]| {
        let Source::Produce(step) = graph.source(id) else {
            panic!("missing {id}")
        };
        let expected = Batch {
            yield_count: produces,
            smelt,
            ingredients: inputs.iter().map(|(k, n)| (k.to_string(), *n)).collect(),
        };
        assert_eq!(*step, expected, "{id}");
    };
    for metal in ["iron", "copper", "gold"] {
        check(
            &format!("{metal}_ingot"),
            1,
            true,
            &[(&format!("raw_{metal}"), 1)],
        );
    }
    check("iron_nugget", 9, false, &[("iron_ingot", 1)]);
    check("dried_kelp", 1, true, &[("kelp", 1)]);
    check("red_bed", 1, false, &[("red_wool", 3), ("oak_planks", 3)]);
    check("red_carpet", 3, false, &[("red_wool", 2)]);
    check("red_wool", 1, false, &[("white_wool", 1), ("red_dye", 1)]);
    check("stick", 4, false, &[("oak_planks", 2)]);
    check("charcoal", 1, true, &[("oak_log", 1)]);
    check("furnace", 1, false, &[("cobblestone", 8)]);
    check("glass", 1, true, &[("sand", 1)]);
    check("torch", 4, false, &[("coal", 1), ("stick", 1)]);
    check("stone_brick_stairs", 4, false, &[("stone_bricks", 6)]);
    check(
        "light_gray_concrete",
        1,
        false,
        &[("light_gray_concrete_powder", 1)],
    );
    check("stripped_spruce_log", 1, false, &[("spruce_log", 1)]);
    check("exposed_copper_door", 1, false, &[("copper_door", 1)]);
    check("decorated_pot", 1, false, &[("brick", 4)]);
    check(
        "blue_shulker_box",
        1,
        false,
        &[("shulker_box", 1), ("blue_dye", 1)],
    );
}

#[test]
fn versioned_conversions_use_only_their_own_items() {
    for data in [3953, 3955, 4080, 4082, 4189, 5141] {
        assert_eq!(
            gather(data).contains("creaking_heart"),
            matches!(data, 4080 | 4082)
        );
    }
    let before = Book::default().defaults();
    assert_eq!(before.source("saddle"), Source::Gather);
    for id in [
        "sulfur",
        "copper_golem_statue",
        "stripped_poplar_log",
        "resin_clump",
    ] {
        assert_eq!(before.source(id), Source::Missing);
    }
    let book = Book {
        version: blueprint::JavaVersion::from_id("26.4.1"),
        ..Default::default()
    };
    let after = book.defaults();
    for id in ["sulfur", "chiseled_soulshale", "resin_clump", "poplar_log"] {
        assert_eq!(after.source(id), Source::Gather);
    }
    for id in ["name_tag", "saddle"] {
        assert_eq!(after.source(id), Source::Missing);
    }
    for (id, source) in [
        ("stripped_pale_oak_log", "pale_oak_log"),
        ("stripped_poplar_log", "poplar_log"),
        ("oxidized_lightning_rod", "lightning_rod"),
        ("exposed_copper_chain", "copper_chain"),
        ("weathered_copper_golem_statue", "copper_golem_statue"),
    ] {
        let Source::Produce(step) = after.source(id) else {
            panic!("{id}")
        };
        assert_eq!(step.ingredients, BTreeMap::from([(source.to_string(), 1)]));
    }
}
