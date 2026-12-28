use blueprint::State;

// families are building sets, never a substring match on the translated name
pub fn family(state: &State) -> &str {
    if !state.name.starts_with("minecraft:") {
        return &state.name;
    }
    let id = state.id();
    if matches!(id, "bamboo" | "melon_stem" | "pumpkin_stem") {
        return &state.name;
    }
    let mut name = id.strip_prefix("stripped_").unwrap_or(id);
    for suffix in [
        "_fence_gate",
        "_pressure_plate",
        "_stairs",
        "_slab",
        "_wall",
        "_planks",
        "_shelf",
        "_log",
        "_wood",
        "_stem",
        "_hyphae",
        "_door",
        "_trapdoor",
        "_fence",
        "_button",
        "_wall_hanging_sign",
        "_wall_sign",
        "_hanging_sign",
        "_sign",
    ] {
        if let Some(base) = name.strip_suffix(suffix) {
            name = base;
            break;
        }
    }
    match name {
        "stone_brick"
        | "stone_bricks"
        | "cracked_stone_bricks"
        | "chiseled_stone_bricks"
        | "mossy_stone_bricks"
        | "mossy_stone_brick" => "stone_bricks",
        "cobblestone" | "mossy_cobblestone" => "cobblestone",
        "brick" | "bricks" => "bricks",
        "resin_brick" | "resin_bricks" | "chiseled_resin_bricks" => "resin_bricks",
        "cinnabar_brick" | "cinnabar_bricks" => "cinnabar_bricks",
        "sulfur_brick" | "sulfur_bricks" => "sulfur_bricks",
        "chiseled_sulfur" => "sulfur",
        "chiseled_cinnabar" => "cinnabar",
        "snow_brick" | "snow_bricks" => "snow_bricks",
        "packed_ice_brick" | "packed_ice_bricks" => "packed_ice_bricks",
        "chiseled_packed_ice" => "packed_ice",
        "polished_calcite_brick" | "polished_calcite_bricks" => "polished_calcite_bricks",
        "calcite_pillar" => "calcite",
        "mud_brick" | "mud_bricks" => "mud_bricks",
        "prismarine_brick" | "prismarine_bricks" => "prismarine_bricks",
        "nether_brick" | "nether_bricks" | "cracked_nether_bricks" | "chiseled_nether_bricks" => {
            "nether_bricks"
        }
        "red_nether_brick" | "red_nether_bricks" => "red_nether_bricks",
        "deepslate_brick" | "deepslate_bricks" | "cracked_deepslate_bricks" => "deepslate_bricks",
        "deepslate_tile" | "deepslate_tiles" | "cracked_deepslate_tiles" => "deepslate_tiles",
        "polished_blackstone_brick"
        | "polished_blackstone_bricks"
        | "cracked_polished_blackstone_bricks" => "polished_blackstone_bricks",
        "end_stone_bricks" | "end_stone_brick" => "end_stone_bricks",
        "quartz" | "quartz_block" | "quartz_pillar" | "chiseled_quartz_block" => "quartz",
        "purpur_block" | "purpur_pillar" | "purpur" => "purpur",
        "cut_sandstone" | "chiseled_sandstone" => "sandstone",
        "cut_red_sandstone" | "chiseled_red_sandstone" => "red_sandstone",
        "smooth_quartz" | "smooth_quartz_block" => "smooth_quartz",
        "glass_pane" => "glass",
        _ if name.ends_with("_stained_glass_pane") => name.trim_end_matches("_pane"),
        _ => name,
    }
}

// for selection, solid includes partial structural shapes and transparent building blocks
pub fn solid(state: &State) -> bool {
    let name = state.id();
    if state.air()
        || matches!(
            name,
            "water"
                | "lava"
                | "bubble_column"
                | "fire"
                | "soul_fire"
                | "nether_portal"
                | "end_portal"
                | "light"
                | "structure_void"
                | "short_grass"
                | "tall_grass"
                | "fern"
                | "large_fern"
                | "vine"
                | "dead_bush"
                | "sugar_cane"
                | "seagrass"
                | "tall_seagrass"
                | "kelp"
                | "kelp_plant"
                | "glow_lichen"
                | "small_dripleaf"
                | "pink_petals"
                | "short_dry_grass"
                | "tall_dry_grass"
                | "firefly_bush"
                | "red_shrub"
                | "bush"
                | "cactus_flower"
                | "open_eyeblossom"
                | "closed_eyeblossom"
                | "resin_clump"
                | "pale_hanging_moss"
                | "wildflowers"
                | "leaf_litter"
                | "golden_dandelion"
                | "shelf_mushroom"
                | "spore_blossom"
                | "cave_vines"
                | "cave_vines_plant"
                | "twisting_vines"
                | "twisting_vines_plant"
                | "weeping_vines"
                | "weeping_vines_plant"
                | "hanging_roots"
                | "nether_sprouts"
                | "cornflower"
                | "dandelion"
                | "poppy"
                | "blue_orchid"
                | "allium"
                | "azure_bluet"
                | "oxeye_daisy"
                | "lily_of_the_valley"
                | "wither_rose"
                | "sunflower"
                | "lilac"
                | "rose_bush"
                | "peony"
                | "torchflower"
                | "pitcher_plant"
                | "pitcher_crop"
                | "torchflower_crop"
                | "red_mushroom"
                | "brown_mushroom"
                | "sweet_berry_bush"
                | "crimson_fungus"
                | "warped_fungus"
                | "nether_wart"
                | "wheat"
                | "beetroots"
                | "potatoes"
                | "carrots"
                | "bamboo_sapling"
                | "melon_stem"
                | "pumpkin_stem"
                | "attached_melon_stem"
                | "attached_pumpkin_stem"
                | "redstone_wire"
                | "tripwire"
                | "tripwire_hook"
                | "lever"
                | "torch"
                | "rail"
                | "sculk_vein"
        )
    {
        return false;
    }
    if name.starts_with("potted_") {
        return true;
    }
    ![
        "_tulip",
        "warped_roots",
        "crimson_roots",
        "_sapling",
        "_torch",
        "_rail",
        "_coral",
        "_coral_fan",
        "_coral_wall_fan",
        "_banner",
        "_button",
        "_pressure_plate",
        "_sign",
    ]
    .iter()
    .any(|suffix| name.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_names_are_not_building_sets() {
        let block = |id: &str| State {
            name: format!("minecraft:{id}"),
            properties: Default::default(),
        };
        for (a, b) in [
            ("bamboo", "bamboo_planks"),
            ("melon_stem", "melon"),
            ("pumpkin_stem", "pumpkin"),
        ] {
            assert_ne!(family(&block(a)), family(&block(b)));
        }
        for (a, b) in [
            ("mossy_cobblestone_wall", "cobblestone"),
            ("brick_stairs", "bricks"),
            ("sulfur", "chiseled_sulfur"),
            ("cinnabar", "chiseled_cinnabar"),
            ("packed_ice", "chiseled_packed_ice"),
            ("calcite", "calcite_pillar"),
            ("mud_brick_slab", "mud_bricks"),
            ("prismarine_brick_stairs", "prismarine_bricks"),
            ("cracked_nether_bricks", "nether_brick_fence"),
            ("red_nether_brick_stairs", "red_nether_bricks"),
            ("cracked_deepslate_bricks", "deepslate_brick_wall"),
            ("cracked_deepslate_tiles", "deepslate_tile_stairs"),
            (
                "polished_blackstone_brick_slab",
                "cracked_polished_blackstone_bricks",
            ),
            ("end_stone_bricks", "end_stone_brick_slab"),
            ("quartz_pillar", "chiseled_quartz_block"),
            ("purpur_pillar", "purpur_block"),
            ("cut_sandstone", "sandstone_stairs"),
            ("chiseled_red_sandstone", "red_sandstone"),
            ("smooth_quartz_block", "smooth_quartz_stairs"),
            ("glass", "glass_pane"),
            ("purple_stained_glass", "purple_stained_glass_pane"),
            ("resin_brick_slab", "chiseled_resin_bricks"),
            ("poplar_shelf", "poplar_planks"),
            ("pale_oak_door", "pale_oak_shelf"),
            ("snow_brick_wall", "snow_bricks"),
            ("red_concrete_stairs", "red_concrete"),
            ("light_gray_wool_slab", "light_gray_wool"),
            ("packed_ice_bricks", "packed_ice_brick_stairs"),
            ("polished_calcite_brick_wall", "polished_calcite_bricks"),
            ("sulfur_brick_wall", "sulfur_bricks"),
            ("cinnabar_brick_slab", "cinnabar_bricks"),
            ("bamboo_stairs", "bamboo_planks"),
            ("oak_wall_sign", "oak_planks"),
            ("oak_wall_hanging_sign", "oak_hanging_sign"),
            ("dark_oak_wall_sign", "dark_oak_log"),
            ("stripped_warped_stem", "warped_fence"),
        ] {
            assert_eq!(family(&block(a)), family(&block(b)));
        }
    }

    #[test]
    fn glass_colors_and_namespaces_stay_separate() {
        let block = |name: &str| State {
            name: name.into(),
            properties: Default::default(),
        };
        for (a, b) in [
            (
                "minecraft:blue_stained_glass_pane",
                "minecraft:purple_stained_glass_pane",
            ),
            ("minecraft:glass", "minecraft:white_stained_glass"),
            ("minecraft:oak_planks", "example:oak_planks"),
            ("example:oak_planks", "example:oak_stairs"),
        ] {
            assert_ne!(family(&block(a)), family(&block(b)), "{a}, {b}");
        }
    }

    #[test]
    fn potted_flowers_and_glass_are_solid_but_attachments_and_water_are_not() {
        let block = |id: &str| State {
            name: format!("minecraft:{id}"),
            properties: Default::default(),
        };
        for id in [
            "potted_orange_tulip",
            "potted_oak_sapling",
            "glass_pane",
            "oak_slab",
            "oak_trapdoor",
        ] {
            assert!(solid(&block(id)), "{id}");
        }
        for id in [
            "orange_tulip",
            "oak_sapling",
            "wall_torch",
            "red_banner",
            "oak_pressure_plate",
            "water",
            "lava",
            "sugar_cane",
            "air",
        ] {
            assert!(!solid(&block(id)), "{id}");
        }
    }
}
