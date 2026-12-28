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
fn recipe_parsing_is_permutation_invariant_and_rejects_tag_cycles_and_malformed_json() {
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
        fn usize(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
        fn shuffle<T>(&mut self, s: &mut [T]) {
            for i in (1..s.len()).rev() {
                let j = self.usize(i + 1);
                s.swap(i, j);
            }
        }
    }

    let seed = std::env::var("BLUECRAFTING_PROP_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x883b_194d_2e7a_01c5_u64);
    let mut rng = Rng(seed);
    let items = [
        "oak_log",
        "birch_log",
        "stone",
        "cobblestone",
        "sand",
        "clay",
    ];

    for case in 0..80 {
        let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
        // random tag graph (may contain cycles, missing refs, or valid nested tags)
        let tag_count = 1 + rng.usize(5);
        for t in 0..tag_count {
            let mut vals = Vec::new();
            for _ in 0..(1 + rng.usize(3)) {
                if rng.usize(3) == 0 {
                    vals.push(json!(format!(
                        "#minecraft:tag_{}",
                        rng.usize(tag_count + 1)
                    )));
                } else {
                    vals.push(json!(format!(
                        "minecraft:{}",
                        items[rng.usize(items.len())]
                    )));
                }
            }
            entries.push((
                format!("{TAGS}tag_{t}.json"),
                serde_json::to_vec(&json!({"values": vals})).unwrap(),
            ));
        }
        // mix valid recipes, tag-backed recipes, dynamic recipes, and broken JSON
        for r in 0..(3 + rng.usize(6)) {
            let out = format!("out_{}", rng.usize(4));
            let body = match rng.usize(5) {
                0 => serde_json::to_vec(&json!({
                    "type": "minecraft:smelting",
                    "ingredient": format!("#minecraft:tag_{}", rng.usize(tag_count)),
                    "result": {"id": format!("minecraft:{out}"), "count": 1 + rng.usize(4)}
                }))
                .unwrap(),
                1 => serde_json::to_vec(&json!({
                    "type": "minecraft:crafting_shapeless",
                    "ingredients": [
                        {"item": format!("minecraft:{}", items[rng.usize(items.len())])},
                        {"item": format!("minecraft:{}", items[rng.usize(items.len())])}
                    ],
                    "result": {"id": out, "count": 1 + rng.usize(8)}
                }))
                .unwrap(),
                2 => serde_json::to_vec(&json!({
                    "type": "minecraft:stonecutting",
                    "ingredient": items[rng.usize(items.len())],
                    "result": out
                }))
                .unwrap(),
                3 => serde_json::to_vec(&json!({"type": "minecraft:crafting_dye"})).unwrap(),
                _ => b"{not valid json".to_vec(),
            };
            entries.push((format!("{RECIPES}r_{r}.json"), body));
        }

        let first = parse(entries.iter().map(|(k, v)| (k.as_str(), v.as_slice())));
        // invariants on every accepted recipe
        for recipes in first.choices.values() {
            for rec in recipes {
                assert!(
                    rec.yield_count >= 1 && rec.yield_count <= 64,
                    "seed={seed} case={case}"
                );
                assert!(!rec.slots.is_empty(), "seed={seed} case={case}");
                for slot in &rec.slots {
                    assert!(!slot.is_empty(), "seed={seed} case={case}");
                    assert!(
                        slot.windows(2).all(|w| w[0] < w[1]),
                        "seed={seed} case={case}"
                    );
                    assert!(!slot.iter().any(|i| i == "air"), "seed={seed} case={case}");
                }
            }
        }

        // shuffling input file order must produce identical choices, dynamic and invalid counts
        let mut shuffled = entries.clone();
        rng.shuffle(&mut shuffled);
        let second = parse(shuffled.iter().map(|(k, v)| (k.as_str(), v.as_slice())));
        assert_eq!(first.invalid, second.invalid, "seed={seed} case={case}");
        assert_eq!(first.dynamic, second.dynamic, "seed={seed} case={case}");
        assert_eq!(
            first.choices.len(),
            second.choices.len(),
            "seed={seed} case={case}"
        );
        for (out, list_a) in &first.choices {
            let list_b = &second.choices[out];
            assert_eq!(
                list_a.len(),
                list_b.len(),
                "seed={seed} case={case} out={out}"
            );
            for (a, b) in list_a.iter().zip(list_b) {
                assert_eq!(
                    (&a.id, a.method, a.yield_count, &a.slots),
                    (&b.id, b.method, b.yield_count, &b.slots),
                    "seed={seed} case={case}"
                );
            }
        }
    }
}
