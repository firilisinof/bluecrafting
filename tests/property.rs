use proptest::test_runner::{Config, FileFailurePersistence, RngSeed};

fn seed(name: &str) -> Option<u64> {
    std::env::var_os(name).map(|value| {
        value
            .to_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| panic!("{name} must be a decimal integer from 0 to {}", u64::MAX))
    })
}

pub fn config(cases: u32, default_seed: u64, salt: u64) -> Config {
    // A proptest override replays one exact seed. The nightly seed varies by property.
    let base = seed("BLUECRAFTING_PROP_SEED").unwrap_or(default_seed);
    let rng_seed = RngSeed::Fixed(seed("PROPTEST_RNG_SEED").unwrap_or(base ^ salt));
    Config {
        cases,
        max_shrink_iters: 10_000,
        rng_seed,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        ..Config::default()
    }
}
