use std::collections::{BTreeMap, BTreeSet};

use super::{Batch, Book, Graph, Method, Recipe};

const COLORS: &str = "white orange magenta light_blue yellow lime pink gray light_gray cyan purple blue brown green red black";

fn gather(data: i32) -> BTreeSet<String> {
    let mut ids: BTreeSet<_> = include_str!("gather.txt")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    for coral in ["brain", "bubble", "fire", "horn", "tube"] {
        for prefix in ["", "dead_"] {
            for suffix in ["", "_block", "_fan"] {
                ids.insert(format!("{prefix}{coral}_coral{suffix}"));
            }
        }
    }
    for kind in "bolt coast dune eye flow host raiser rib sentry shaper silence snout spire tide vex ward wayfinder wild".split_whitespace() {
        ids.insert(format!("{kind}_armor_trim_smithing_template"));
    }
    for motif in "angler archer arms_up blade brewer burn danger explorer flow friend guster heart heartbreak howl miner mourner plenty prize scrape sheaf shelter skull snort".split_whitespace() {
        ids.insert(format!("{motif}_pottery_sherd"));
    }
    // keep added drops out of older plans and use recipes when they become available
    for (since, items) in [
        (
            4080,
            "pale_oak_log pale_oak_sapling pale_oak_leaves pale_moss_block pale_hanging_moss",
        ),
        (4189, "open_eyeblossom closed_eyeblossom resin_clump"),
        (
            4325,
            "blue_egg brown_egg bush cactus_flower firefly_bush wildflowers short_dry_grass tall_dry_grass",
        ),
        (4435, "music_disc_tears"),
        (4438, "music_disc_lava_chicken"),
        (4554, "copper_horse_armor"),
        (
            4671,
            "copper_nautilus_armor iron_nautilus_armor golden_nautilus_armor diamond_nautilus_armor",
        ),
        (
            4903,
            "cinnabar sulfur sulfur_spike music_disc_bounce sulfur_cube_bucket",
        ),
        (
            5023,
            "poplar_log poplar_sapling red_shrub shelf_mushroom orange_poplar_leaves yellow_poplar_leaves red_poplar_leaves",
        ),
        (
            5136,
            "brittle_ice icicle ice_crystal ice_ball chiseled_soulshale music_disc_flurry",
        ),
    ] {
        if data >= since {
            ids.extend(items.split_whitespace().map(str::to_string));
        }
    }
    if matches!(data, 4080 | 4082) {
        // the winter drop block predates the resin recipe
        ids.insert("creaking_heart".into());
    }
    if data >= 4435 {
        ids.remove("saddle");
    }
    if data >= 4786 {
        ids.remove("name_tag");
    }
    ids
}

fn ingredient(options: &[String]) -> Option<&str> {
    // alternatives are sets. apply the same preference regardless of JSON or tag order
    const FIRST: &[&str] = &[
        "oak_log",
        "oak_planks",
        "oak_slab",
        "white_wool",
        "shulker_box",
        "bundle",
        "coal",
        "sand",
        "cobblestone",
        "soul_sand",
        "bamboo_block",
        "quartz_block",
        "purpur_block",
        "sandstone",
        "red_sandstone",
        "copper_block",
    ];
    options.iter().map(String::as_str).min_by_key(|&id| {
        let rank = FIRST.iter().position(|&s| s == id).unwrap_or_else(|| {
            let plain =
                !id.starts_with("stripped_") && (id.ends_with("_log") || id.ends_with("_stem"));
            FIRST.len() + usize::from(!plain)
        });
        (rank, id)
    })
}

fn choose<'a>(output: &str, options: &'a [Recipe]) -> Option<&'a Recipe> {
    // never turn a metal block or nuggets back into the ingots they require
    let furnace = matches!(
        output,
        "iron_ingot" | "gold_ingot" | "copper_ingot" | "dried_kelp"
    );
    let preferred = match output {
        "iron_ingot" => "iron_ingot_from_smelting_raw_iron",
        "gold_ingot" => "gold_ingot_from_smelting_raw_gold",
        "copper_ingot" => "copper_ingot_from_smelting_raw_copper",
        "sugar" => "sugar_from_sugar_cane",
        "red_dye" => "red_dye_from_poppy",
        "light_gray_dye" => "light_gray_dye_from_oxeye_daisy",
        _ => output,
    };
    options
        .iter()
        .filter(|r| !furnace || r.method == Method::Smelt)
        .filter_map(|r| {
            let method = match r.method {
                Method::Craft => 0,
                Method::Smelt => 1,
                Method::Smith => 2,
                Method::Cut => 3,
                Method::Blast | Method::Smoke | Method::Campfire => return None,
            };
            Some(((method, r.id != preferred, r.id.as_str()), r))
        })
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, r)| r)
}

impl Recipe {
    fn batch(&self) -> Option<Batch> {
        let mut ingredients = BTreeMap::new();
        for slot in &self.slots {
            *ingredients
                .entry(ingredient(slot)?.to_string())
                .or_default() += 1;
        }
        Some(Batch {
            yield_count: self.yield_count,
            ingredients,
            smelt: self.method == Method::Smelt,
        })
    }
}

impl Book {
    pub fn defaults(&self) -> Graph {
        let data = self.version.unwrap_or(blueprint::JavaVersion::V1_21).data();
        let mut batches: BTreeMap<_, _> = self
            .choices
            .iter()
            .filter_map(|(id, alternatives)| {
                let recipe = choose(id, alternatives)?;
                Some((id.clone(), recipe.batch()?))
            })
            .collect();

        // Java records these as world interactions or special crafting handlers
        let mut convert = |output: String, inputs: &[(&str, u64)]| {
            batches.insert(
                output,
                Batch {
                    yield_count: 1,
                    ingredients: inputs.iter().map(|(id, n)| (id.to_string(), *n)).collect(),
                    smelt: false,
                },
            );
        };
        for log in "oak_log acacia_log birch_log cherry_log dark_oak_log jungle_log mangrove_log spruce_log crimson_stem warped_stem bamboo_block".split_whitespace() {
            convert(format!("stripped_{log}"), &[(log,1)]);
        }
        if data >= 4080 {
            convert("stripped_pale_oak_log".into(), &[("pale_oak_log", 1)]);
        }
        if data >= 5023 {
            convert("stripped_poplar_log".into(), &[("poplar_log", 1)]);
        }
        convert("carved_pumpkin".into(), &[("pumpkin", 1)]);
        if data >= 4554 {
            // wait for the golem to become a statue, scrape to the required stage
            convert(
                "copper_golem_statue".into(),
                &[("carved_pumpkin", 1), ("copper_block", 1)],
            );
            for item in [
                "copper_bars",
                "copper_chain",
                "copper_chest",
                "copper_golem_statue",
                "copper_lantern",
                "lightning_rod",
            ] {
                for stage in ["exposed", "weathered", "oxidized"] {
                    convert(format!("{stage}_{item}"), &[(item, 1)]);
                }
            }
        }
        for stage in ["exposed", "weathered", "oxidized"] {
            for (item, from) in [
                ("copper", "copper_block"),
                ("copper_door", "copper_door"),
                ("copper_trapdoor", "copper_trapdoor"),
            ] {
                convert(format!("{stage}_{item}"), &[(from, 1)]);
            }
        }
        for color in COLORS.split_whitespace() {
            convert(
                format!("{color}_concrete"),
                &[(&format!("{color}_concrete_powder"), 1)],
            );
            if self.special.contains("crafting_special_shulkerboxcoloring") {
                convert(
                    format!("{color}_shulker_box"),
                    &[("shulker_box", 1), (&format!("{color}_dye"), 1)],
                );
            }
        }
        if self.special.contains("crafting_decorated_pot") {
            convert("decorated_pot".into(), &[("brick", 4)]);
        }

        Graph::new(gather(data), batches)
    }
}

#[cfg(test)]
mod tests;
