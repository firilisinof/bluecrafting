use super::*;
use serde_json::json;

fn load(entries: &[(&str, Value)]) -> Book {
    let owned: Vec<_> = entries
        .iter()
        .map(|(k, v)| {
            let (prefix, id) = k.strip_prefix('#').map_or((RECIPES, *k), |s| (TAGS, s));
            (format!("{prefix}{id}.json"), serde_json::to_vec(v).unwrap())
        })
        .collect();
    parse(owned.iter().map(|(k, v)| (k.as_str(), v.as_slice())))
}

#[test]
fn shaped_slots_nested_tags_and_alternatives() {
    let book = load(&[
        (
            "#trees",
            json!({"values":["minecraft:oak_log","#minecraft:others"]}),
        ),
        (
            "#others",
            json!({"values":["minecraft:oak_log","birch_log"]}),
        ),
        (
            "table",
            json!({"type":"minecraft:crafting_shaped","key":{
            "X":{"tag":"minecraft:trees"},".":[{"item":"minecraft:rock"},{"item":"rock"},{"item":"gravel"}]},
            "pattern":["X  ","XX.","XXX"],"result":{"id":"minecraft:thing","count":4}}),
        ),
        (
            "cut",
            json!({"type":"minecraft:stonecutting","ingredient":{"item":"minecraft:rock"},"result":{"id":"thing","count":2}}),
        ),
        (
            "mix",
            json!({"type":"minecraft:crafting_shapeless","ingredients":[{"item":"minecraft:rock"},{"item":"minecraft:rock"}],"result":{"id":"dust"}}),
        ),
        (
            "cook",
            json!({"type":"minecraft:smelting","ingredient":{"item":"dust"},"result":{"id":"glass"}}),
        ),
        ("trim", json!({"type":"minecraft:smithing_trim"})),
    ]);
    assert_eq!((book.invalid, book.dynamic), (0, 1));
    let choices = &book.choices["thing"];
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].method, Method::Cut);
    let r = &choices[1];
    assert_eq!(r.method, Method::Craft);
    assert_eq!(r.yield_count, 4);
    assert_eq!(r.slots.len(), 7);
    assert_eq!(r.slots[3], ["gravel", "rock"]);
    assert_eq!(
        r.slots
            .iter()
            .filter(|v| v.as_slice() == ["birch_log", "oak_log"])
            .count(),
        6
    );
    assert_eq!(book.choices["dust"][0].slots.len(), 2);
    assert_eq!(book.choices["glass"][0].yield_count, 1);
}

#[test]
fn tag_chains_resolve_at_sixteen_levels_and_stop_at_seventeen() {
    let chain = |depth: usize| {
        let names: Vec<_> = (0..depth).map(|i| format!("#logs{i}")).collect();
        let mut entries = vec![(
            "charcoal",
            json!({
                "type":"smelting", "ingredient":"#logs0", "result":"charcoal"
            }),
        )];
        for (i, name) in names.iter().enumerate() {
            let member = names.get(i + 1).map_or("oak_log", String::as_str);
            entries.push((name.as_str(), json!({"values":[member]})));
        }
        load(&entries)
    };
    let valid = chain(16);
    assert_eq!(valid.invalid, 0);
    assert_eq!(valid.choices["charcoal"][0].slots, [["oak_log"]]);
    let invalid = chain(17);
    assert_eq!(invalid.invalid, 1);
    assert!(invalid.choices.is_empty());
}

#[test]
fn crafting_table_is_three_rows_by_three_columns() {
    let pattern = |rows: Vec<&str>| {
        json!({
            "type":"crafting_shaped", "pattern":rows,
            "key":{"x":"wheat"}, "result":"hay_block"
        })
    };
    let book = load(&[
        ("square", pattern(vec!["xxx"; 3])),
        ("too_tall", pattern(vec!["x"; 4])),
        ("too_wide", pattern(vec!["xxxx"])),
    ]);
    assert_eq!(book.invalid, 2);
    let recipes = &book.choices["hay_block"];
    assert_eq!(recipes.len(), 1);
    assert_eq!(recipes[0].id, "square");
    assert_eq!(recipes[0].slots, vec![["wheat"]; 9]);
}

#[test]
fn invalid_or_recursive_inputs_never_become_free_items() {
    let ingredient = |v: Value| json!({"type":"smelting","ingredient":v,"result":{"id":"thing"}});
    let book = load(&[
        ("#a", json!({"values":["#b","oak_log"]})),
        ("#b", json!({"values":["#a"]})),
        ("cycle", ingredient(json!({"tag":"a"}))),
        ("absent", ingredient(json!({"tag":"bad"}))),
        ("empty", ingredient(json!([]))),
        ("bad", ingredient(json!({"item":"other:test"}))),
        (
            "negative",
            json!({"type":"smelting","ingredient":{"item":"x"},"result":{"id":"thing","count":-1}}),
        ),
        (
            "zero",
            json!({"type":"smelting","ingredient":{"item":"x"},"result":{"id":"thing","count":0}}),
        ),
        (
            "ragged",
            json!({"type":"crafting_shaped","pattern":["xx","x"],"key":{"x":{"item":"x"}},"result":{"id":"thing"}}),
        ),
        ("air", ingredient(json!({"item":"minecraft:air"}))),
        ("good", ingredient(json!({"item":"minecraft:clay_ball"}))),
    ]);
    assert_eq!(book.invalid, 8);
    assert_eq!(book.choices["thing"].len(), 1);
    assert_eq!(book.choices["thing"][0].slots[0], ["clay_ball"]);
}

#[test]
#[ignore = "requires a matching local Java client archive"]
fn audit_client_recipes() {
    let path = std::env::var_os("BLUECRAFTING_JAR").unwrap();
    let game = minecraft::assets::GameData::load(std::path::Path::new(&path), |_| Ok(())).unwrap();
    let book = Book::read(&game);
    let n = book.choices.values().map(Vec::len).sum::<usize>();
    println!(
        "{} fixed recipes, {} distinct outputs, {} dynamic recipes, {} invalid",
        n,
        book.choices.len(),
        book.dynamic,
        book.invalid
    );
    let actual = game
        .files()
        .filter(|(name, _)| name.starts_with(RECIPES))
        .count();
    assert_eq!(n + book.dynamic, actual, "unaccounted recipes");
    assert_eq!(book.invalid, 0);
    if game.version() == blueprint::JavaVersion::V1_21 {
        assert_eq!((n, book.choices.len(), book.dynamic), (1258, 837, 32));
    }
    for (out, choices) in &book.choices {
        assert!(game.has_item(out));
        for r in choices {
            assert!(
                r.slots
                    .iter()
                    .all(|s| !s.is_empty() && s.iter().all(|i| game.has_item(i))),
                "{}",
                r.id
            );
        }
    }
    let table = book.choices["stone_brick_stairs"]
        .iter()
        .find(|r| r.method == Method::Craft)
        .unwrap();
    assert_eq!((table.slots.len(), table.yield_count), (6, 4));
    assert!(table.slots.iter().all(|i| i.as_slice() == ["stone_bricks"]));
}

#[test]
fn string_ingredients_short_results_and_fixed_transmutation() {
    let book = load(&[
        (
            "#boxes",
            json!({"values":["minecraft:shulker_box", "green_shulker_box"]}),
        ),
        (
            "red_shulker_box",
            json!({"type":"minecraft:crafting_transmute","input":"#minecraft:boxes","material":"minecraft:red_dye","result":"minecraft:red_shulker_box"}),
        ),
        (
            "alternate",
            json!({"type":"stonecutting","ingredient":["sulfur","minecraft:polished_sulfur"],"result":"sulfur_slab"}),
        ),
        (
            "floor",
            json!({"type":"crafting_shaped","pattern":["ppp"],"key":{"p":"poplar_planks"},"result":{"id":"poplar_slab","count":6}}),
        ),
        (
            "heat",
            json!({"type":"smelting","ingredient":"ore","result":{"id":"ingot","count":2}}),
        ),
        (
            "upgrade",
            json!({"type":"smithing_transform","base":"plate","addition":"metal","result":"armor"}),
        ),
        (
            "clone",
            json!({"type":"crafting_transmute","input":"chart","material":"paper","material_count":[2,8],"result":"chart"}),
        ),
        ("brewing/water", json!({"type":"minecraft:brewing"})),
        ("color", json!({"type":"crafting_dye"})),
        ("imbue", json!({"type":"crafting_imbue"})),
    ]);
    assert_eq!((book.choices.len(), book.dynamic, book.invalid), (5, 4, 0));
    assert_eq!(book.choices["ingot"][0].yield_count, 2);
    assert_eq!(book.choices["poplar_slab"][0].yield_count, 6);
    assert_eq!(book.choices["poplar_slab"][0].slots.len(), 3);
    assert_eq!(
        book.choices["sulfur_slab"][0].slots[0],
        ["polished_sulfur", "sulfur"]
    );
    assert_eq!(book.choices["armor"][0].slots.len(), 2);
    let graph = book.defaults();
    let super::super::Source::Produce(red) = graph.source("red_shulker_box") else {
        panic!()
    };
    assert_eq!(
        red.ingredients,
        BTreeMap::from([("red_dye".to_owned(), 1), ("shulker_box".to_owned(), 1)])
    );
}

#[test]
fn alternative_heat_sources_are_recognized_but_never_replace_a_furnace() {
    let heat = |kind, source, output| json!({"type":kind,"ingredient":source,"result":output});
    let book = load(&[
        ("blast", heat("blasting", "raw_iron", "iron_ingot")),
        ("smoke", heat("smoking", "beef", "cooked_beef")),
        ("fire", heat("campfire_cooking", "cod", "cooked_cod")),
        ("furnace", heat("smelting", "kelp", "dried_kelp")),
    ]);
    assert_eq!((book.invalid, book.dynamic), (0, 0));
    let graph = book.defaults();
    for (id, method) in [
        ("iron_ingot", Method::Blast),
        ("cooked_beef", Method::Smoke),
        ("cooked_cod", Method::Campfire),
    ] {
        assert_eq!(book.choices[id][0].method, method);
        assert_eq!(graph.source(id), crate::recipe::Source::Missing);
    }
    assert_eq!(book.choices["dried_kelp"][0].method, Method::Smelt);
    assert_eq!(
        graph.requirements([("dried_kelp", 8)], || Ok(())).unwrap(),
        BTreeMap::from([("kelp", Some(8)), ("coal", Some(1))])
    );
}

#[test]
fn variable_transmutation_yields_are_not_fixed_recipes() {
    let dye = |add| {
        json!({
            "type":"crafting_transmute","input":"shulker_box","material":"red_dye",
            "result":"red_shulker_box","add_material_count_to_result":add
        })
    };
    let book = load(&[("fixed", dye(false)), ("variable", dye(true))]);
    assert_eq!((book.invalid, book.dynamic), (0, 1));
    let options = &book.choices["red_shulker_box"];
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].id, "fixed");
    assert_eq!(options[0].slots, [["shulker_box"], ["red_dye"]]);
}

#[test]
fn ingredient_limit_excludes_the_minecraft_namespace() {
    let name = "x".repeat(128);
    assert_eq!(id(&format!("minecraft:{name}")), Some(name.as_str()));
    assert_eq!(id(&format!("{name}x")), None);
}

#[test]
fn reject_invalid_string_ingredients_and_empty_smithing() {
    let recipe = |v: Value| json!({"type":"smelting","ingredient":v,"result":"thing"});
    let book = load(&[
        ("#ore", json!({"values":["raw_iron"]})),
        (
            "no_inputs",
            json!({"type":"smithing_transform","result":"free"}),
        ),
        ("air", recipe(json!("minecraft:air"))),
        ("custom", recipe(json!("mod:ore"))),
        ("missing", recipe(json!("#missing"))),
        ("list", recipe(json!(["rock", "#ore"]))),
    ]);
    assert_eq!(book.invalid, 5);
    assert!(book.choices.is_empty());
}

#[test]
fn nine_distinct_keys_or_shapeless_slots_fill_one_table() {
    let shapeless = |count| {
        json!({
            "type":"crafting_shapeless","ingredients":vec!["wheat";count],"result":"bundle"
        })
    };
    let shaped = json!({
        "type":"crafting_shaped","pattern":["abc","def","ghi"],
        "key":{"a":"clay","b":"clay","c":"clay","d":"clay","e":"clay",
               "f":"clay","g":"clay","h":"clay","i":"clay"},
        "result":"tile"
    });
    let mut unused = shaped.clone();
    unused["key"]["j"] = json!("stone");
    let book = load(&[
        ("pattern", shaped),
        ("unused_key", unused),
        ("full", shapeless(9)),
        ("overflow", shapeless(10)),
    ]);
    assert_eq!(book.invalid, 2);
    for (product, ingredient) in [("tile", "clay"), ("bundle", "wheat")] {
        let options = &book.choices[product];
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].slots, vec![[ingredient]; 9]);
    }
}

#[test]
fn recipe_byte_limit_counts_whitespace_and_keeps_other_files_readable() {
    let mut data = br#"{"type":"smelting","ingredient":"sand","result":"glass"}"#.to_vec();
    data.resize(65_536, b' ');
    let mut over = data.clone();
    over.push(b' ');
    let book = parse(
        [
            ("data/minecraft/recipe/glass.json", data.as_slice()),
            ("data/minecraft/recipe/oversized.json", over.as_slice()),
            ("data/minecraft/recipe/truncated.json", &data[..8]),
        ]
        .into_iter(),
    );
    assert_eq!(book.invalid, 2);
    let options = &book.choices["glass"];
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].id, "glass");
    assert_eq!(options[0].slots, [["sand"]]);
}

#[test]
fn alternative_limit_applies_after_merging_tags_and_removing_duplicates() {
    let choices = (0..64).map(|i| format!("wood{i:02}")).collect::<Vec<_>>();
    let recipe =
        |ingredient| json!({"type":"smelting","ingredient":ingredient,"result":"charcoal"});
    let book = load(&[
        ("#woods", json!({"values":choices})),
        ("#same", json!({"values":["#woods","wood00"]})),
        ("#extra", json!({"values":["#woods","wood64"]})),
        ("valid_tag", recipe(json!("#same"))),
        ("extra_tag", recipe(json!("#extra"))),
        (
            "valid_mix",
            recipe(json!([{"tag":"woods"},{"item":"wood00"}])),
        ),
        (
            "extra_mix",
            recipe(json!([{"tag":"woods"},{"item":"wood64"}])),
        ),
    ]);
    assert_eq!(book.invalid, 2);
    let options = &book.choices["charcoal"];
    assert_eq!(options.len(), 2);
    for option in options {
        assert!(matches!(option.id.as_str(), "valid_tag" | "valid_mix"));
        assert_eq!(option.slots, std::slice::from_ref(&choices));
    }
}

#[test]
fn tag_cache_accepts_512_distinct_names_and_reuses_resolved_entries() {
    let names = (0..513).map(|i| format!("kind{i}")).collect::<Vec<_>>();
    let mut tags = Tags::default();
    for key in &names {
        tags.files.insert(key, br#"{"values":["oak_log"]}"#);
    }
    for key in &names[..512] {
        assert_eq!(tags.members(key, 0).unwrap(), ["oak_log"]);
    }
    assert!(tags.members(&names[512], 0).is_none());
    assert_eq!(tags.members(&names[0], 0).unwrap(), ["oak_log"]);
}

#[test]
fn expanded_choices_and_recipe_count_have_independent_budgets() {
    let paths = (0..4097)
        .map(|i| format!("{RECIPES}r{i:04}.json"))
        .collect::<Vec<_>>();
    let single = br#"{"type":"smelting","ingredient":"sand","result":"glass"}"#;
    let book = parse(paths.iter().map(|name| (name.as_str(), single.as_slice())));
    assert_eq!(book.invalid, 1);
    let options = &book.choices["glass"];
    assert_eq!(options.len(), 4096);
    assert_eq!(options.last().unwrap().id, "r4095");

    // 2,048 recipes using a 64-item tag exhaust the 131,072 expanded entries
    let ids = (0..64).map(|i| format!("wood{i}")).collect::<Vec<_>>();
    let tag = serde_json::to_vec(&json!({"values":ids})).unwrap();
    let many = br##"{"type":"smelting","ingredient":"#woods","result":"charcoal"}"##;
    let files = paths[..2049]
        .iter()
        .map(|name| (name.as_str(), many.as_slice()));
    let book = parse(files.chain([("data/minecraft/tags/item/woods.json", tag.as_slice())]));
    assert_eq!(book.invalid, 1);
    let options = &book.choices["charcoal"];
    assert_eq!(options.len(), 2048);
    assert_eq!(options.last().unwrap().id, "r2047");
    assert!(
        options
            .iter()
            .all(|r| r.slots.len() == 1 && r.slots[0].len() == 64)
    );
}

use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};

fn read_prop_config() -> ProptestConfig {
    let default = ProptestConfig::default();
    let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
        default.rng_seed
    } else {
        let seed = std::env::var("BLUECRAFTING_PROP_SEED")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0x883b_194d_2e7a_01c5);
        RngSeed::Fixed(seed)
    };
    ProptestConfig {
        cases: 256,
        max_shrink_iters: 10_000,
        rng_seed,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        ..default
    }
}

#[derive(Clone, Debug)]
enum TagMember {
    Tag(usize),
    Item(usize),
}

#[derive(Clone, Debug)]
enum RecipeSpec {
    SmeltTag {
        out: usize,
        tag: usize,
        count: usize,
    },
    Shapeless {
        out: usize,
        a: usize,
        b: usize,
        count: usize,
    },
    Cut {
        out: usize,
        item: usize,
    },
    Dynamic,
    Broken,
}

fn tag_specs() -> impl Strategy<Value = Vec<Vec<TagMember>>> {
    let member = prop_oneof![
        1 => (0usize..6).prop_map(TagMember::Tag),
        2 => (0usize..6).prop_map(TagMember::Item),
    ];
    prop::collection::vec(prop::collection::vec(member, 1..=3), 1..=5)
}

fn recipe_specs() -> impl Strategy<Value = Vec<RecipeSpec>> {
    let spec = prop_oneof![
        (0usize..4, 0usize..5, 1usize..=4).prop_map(|(out, tag, count)| RecipeSpec::SmeltTag {
            out,
            tag,
            count,
        }),
        (0usize..4, 0usize..6, 0usize..6, 1usize..=8)
            .prop_map(|(out, a, b, count)| { RecipeSpec::Shapeless { out, a, b, count } }),
        (0usize..4, 0usize..6).prop_map(|(out, item)| RecipeSpec::Cut { out, item }),
        Just(RecipeSpec::Dynamic),
        Just(RecipeSpec::Broken),
    ];
    prop::collection::vec(spec, 3..=8)
}

proptest! {
    #![proptest_config(read_prop_config())]

    #[test]
    fn recipe_parsing_is_permutation_invariant_and_rejects_tag_cycles_and_malformed_json(
        tags in tag_specs(),
        recipes in recipe_specs(),
        perm_keys in prop::collection::vec(any::<u32>(), 1..=16),
    ) {
        let items = [
            "oak_log",
            "birch_log",
            "stone",
            "cobblestone",
            "sand",
            "clay",
        ];
        let tag_count = tags.len();
        let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
        for (t, members) in tags.iter().enumerate() {
            let vals: Vec<Value> = members
                .iter()
                .map(|m| match m {
                    TagMember::Tag(target) => json!(format!("#minecraft:tag_{}", target % (tag_count + 1))),
                    TagMember::Item(i) => json!(format!("minecraft:{}", items[i % items.len()])),
                })
                .collect();
            entries.push((
                format!("{TAGS}tag_{t}.json"),
                serde_json::to_vec(&json!({"values": vals})).unwrap(),
            ));
        }
        for (r, spec) in recipes.iter().enumerate() {
            let body = match *spec {
                RecipeSpec::SmeltTag { out, tag, count } => serde_json::to_vec(&json!({
                    "type": "minecraft:smelting",
                    "ingredient": format!("#minecraft:tag_{}", tag % tag_count),
                    "result": {"id": format!("minecraft:out_{out}"), "count": count}
                }))
                .unwrap(),
                RecipeSpec::Shapeless { out, a, b, count } => serde_json::to_vec(&json!({
                    "type": "minecraft:crafting_shapeless",
                    "ingredients": [
                        {"item": format!("minecraft:{}", items[a % items.len()])},
                        {"item": format!("minecraft:{}", items[b % items.len()])}
                    ],
                    "result": {"id": format!("out_{out}"), "count": count}
                }))
                .unwrap(),
                RecipeSpec::Cut { out, item } => serde_json::to_vec(&json!({
                    "type": "minecraft:stonecutting",
                    "ingredient": items[item % items.len()],
                    "result": format!("out_{out}")
                }))
                .unwrap(),
                RecipeSpec::Dynamic => serde_json::to_vec(&json!({"type": "minecraft:crafting_dye"})).unwrap(),
                RecipeSpec::Broken => b"{not valid json".to_vec(),
            };
            entries.push((format!("{RECIPES}r_{r}.json"), body));
        }

        let first = parse(entries.iter().map(|(k, v)| (k.as_str(), v.as_slice())));
        for list in first.choices.values() {
            for rec in list {
                prop_assert!(rec.yield_count >= 1 && rec.yield_count <= 64);
                prop_assert!(!rec.slots.is_empty());
                for slot in &rec.slots {
                    prop_assert!(!slot.is_empty());
                    prop_assert!(slot.windows(2).all(|w| w[0] < w[1]));
                    prop_assert!(!slot.iter().any(|i| i == "air"));
                }
            }
        }

        let mut shuffled: Vec<_> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (perm_keys[i % perm_keys.len()], e.clone()))
            .collect();
        shuffled.sort_by_key(|(k, _)| *k);
        let second = parse(shuffled.iter().map(|(_, (k, v))| (k.as_str(), v.as_slice())));
        prop_assert_eq!(first.invalid, second.invalid);
        prop_assert_eq!(first.dynamic, second.dynamic);
        prop_assert_eq!(first.choices.len(), second.choices.len());
        for (out, list_a) in &first.choices {
            let list_b = &second.choices[out];
            prop_assert_eq!(list_a.len(), list_b.len());
            for (a, b) in list_a.iter().zip(list_b) {
                prop_assert_eq!(
                    (&a.id, a.method, a.yield_count, &a.slots),
                    (&b.id, b.method, b.yield_count, &b.slots)
                );
            }
        }
    }
}

#[test]
fn a_pot_or_a_dyed_box_needs_its_own_special_recipe() {
    use super::super::Source;

    let check = |kind: &str, output: &str, absent: &str, inputs: &[(&str, u64)]| {
        let book = load(&[(output, json!({"type":kind}))]);
        assert_eq!((book.dynamic, book.invalid), (1, 0));
        let graph = book.defaults();
        assert_eq!(graph.source(absent), Source::Missing);
        let Source::Produce(step) = graph.source(output) else {
            panic!("missing {output}")
        };
        assert_eq!(step.yield_count, 1);
        assert!(!step.smelt);
        let expected = inputs.iter().map(|(id, n)| (id.to_string(), *n)).collect();
        assert_eq!(step.ingredients, expected);
    };
    check(
        "minecraft:crafting_decorated_pot",
        "decorated_pot",
        "blue_shulker_box",
        &[("brick", 4)],
    );
    check(
        "minecraft:crafting_special_shulkerboxcoloring",
        "blue_shulker_box",
        "decorated_pot",
        &[("shulker_box", 1), ("blue_dye", 1)],
    );
}
