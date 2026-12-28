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
#[ignore = "requires a local 1.21 archive"]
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
    assert_eq!(
        (n, book.choices.len(), book.dynamic, book.invalid),
        (1258, 837, 32, 0)
    );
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
