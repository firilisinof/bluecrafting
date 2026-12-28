use std::collections::BTreeSet;

use super::*;
use crate::recipe::Batch;

fn recipe(output: u64, input: &str, n: u64, smelt: bool) -> Batch {
    Batch {
        yield_count: output,
        ingredients: BTreeMap::from([(input.into(), n)]),
        smelt,
    }
}

fn graph() -> Graph {
    Graph::new(
        BTreeSet::from(["stone", "coal", "sand", "oak_log"].map(String::from)),
        BTreeMap::from([
            ("bricks".into(), recipe(4, "stone", 4, false)),
            ("stairs".into(), recipe(4, "bricks", 6, false)),
            ("slab".into(), recipe(6, "bricks", 3, false)),
            ("glass".into(), recipe(1, "sand", 1, true)),
            ("charcoal".into(), recipe(1, "oak_log", 1, true)),
            ("bad_a".into(), recipe(9, "bad_b", 1, false)),
            ("bad_b".into(), recipe(1, "bad_a", 9, false)),
        ]),
    )
}

#[test]
fn three_stair_batches_share_two_spare_bricks() {
    let rules = graph();
    for placed in [0, 1, 2, 3] {
        let expected = if placed > 2 { 24 } else { 20 };
        assert_eq!(
            rules
                .requirements(
                    [("stairs", 5), ("bricks", placed), ("stairs", 4)],
                    || Ok(())
                )
                .unwrap(),
            BTreeMap::from([("stone", Some(expected))])
        );
    }
    let inputs = [("slab", 8), ("bricks", 92), ("stairs", 9)];
    assert_eq!(
        rules.requirements(inputs, || Ok(())).unwrap(),
        BTreeMap::from([("stone", Some(116))])
    );
    assert_eq!(
        rules
            .requirements(inputs.into_iter().rev(), || Ok(()))
            .unwrap(),
        BTreeMap::from([("stone", Some(116))])
    );
}

#[test]
fn fuel_is_shared_and_unknown_rows_do_not_erase_the_known_ones() {
    let rules = graph();
    for n in [1, 7, 8, 9, 15, 16] {
        let inputs = [
            ("glass", n),
            ("charcoal", 1),
            ("coal", 3),
            ("bad_b", 3),
            ("vanished", 1),
        ];
        assert_eq!(
            rules.requirements(inputs, || Ok(())).unwrap(),
            BTreeMap::from([
                ("coal", Some(4 + n / 8)),
                ("sand", Some(n)),
                ("oak_log", Some(1)),
                ("bad_b", None),
                ("vanished", None)
            ])
        );
    }
    assert!(rules.requirements([], || Ok(())).unwrap().is_empty());
    assert!(
        rules
            .requirements([("glass", 9)], || anyhow::bail!("cancelled"))
            .is_err()
    );
}

#[test]
fn an_overflow_is_never_an_apparent_discount() {
    let rules = graph();
    assert_eq!(
        rules
            .requirements(
                [("stairs", u64::MAX), ("glass", 1), ("coal", u64::MAX)],
                || Ok(())
            )
            .unwrap(),
        BTreeMap::from([("stone", None), ("coal", None), ("sand", Some(1))])
    );
}
