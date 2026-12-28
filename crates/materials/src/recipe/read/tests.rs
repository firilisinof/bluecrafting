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
