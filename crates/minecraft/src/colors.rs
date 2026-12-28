// share the dye palette with sign text and banners
pub(crate) fn dye(name: &str) -> Option<u32> {
    Some(match name {
        "orange" => 0xf9801d,
        "magenta" => 0xc74ebd,
        "light_blue" => 0x3ab3da,
        "yellow" => 0xfed83d,
        "lime" => 0x80c71f,
        "pink" => 0xf38baa,
        "gray" => 0x474f52,
        "light_gray" => 0x9d9d97,
        "cyan" => 0x169c9c,
        "purple" => 0x8932b8,
        "blue" => 0x3c44aa,
        "brown" => 0x835432,
        "green" => 0x5e7c16,
        "red" => 0xb02e26,
        "black" => 0x1d1d21,
        "white" => 0xf9fffe,
        _ => return None,
    })
}

// only apply dye colors to dyed families, never to red sandstone or blue ice
fn dyed(id: &str) -> Option<u32> {
    let (color, kind) = if let Some(kind) = id.strip_prefix("light_gray_") {
        ("light_gray", kind)
    } else if let Some(kind) = id.strip_prefix("light_blue_") {
        ("light_blue", kind)
    } else {
        id.split_once('_')?
    };
    match kind {
        "terracotta" => Some(match color {
            "white" => 0xd2b5a2,
            "orange" => 0xa65730,
            "magenta" => 0x96586f,
            "light_blue" => 0x746e88,
            "yellow" => 0xbd8427,
            "lime" => 0x687632,
            "pink" => 0xa14f50,
            "gray" => 0x3e302b,
            "light_gray" => 0x86685f,
            "cyan" => 0x56595a,
            "purple" => 0x78495a,
            "blue" => 0x49405a,
            "brown" => 0x513629,
            "green" => 0x4c542b,
            "red" => 0x933e32,
            "black" => 0x291913,
            _ => return None,
        }),
        "wool" | "wool_slab" | "wool_stairs" | "carpet" | "concrete" | "concrete_slab"
        | "concrete_stairs" | "concrete_powder" | "bed" | "banner" | "wall_banner"
        | "stained_glass" | "stained_glass_pane" | "glazed_terracotta" | "shulker_box"
        | "candle" | "candle_cake" => dye(color),
        _ => None,
    }
}

// average surface colors include the stone around the mineral
fn ore_color(name: &str) -> Option<u32> {
    Some(match name {
        "gold" => 0x91866b,
        "lapis" => 0x6b768d,
        "iron" => 0x88817b,
        "copper" => 0x7d7e78,
        "diamond" => 0x798d8d,
        "redstone" => 0x8c6e6e,
        "emerald" => 0x6c8874,
        "coal" => 0x6a6a69,
        "deepslate_gold" => 0x73674e,
        "deepslate_lapis" => 0x505b73,
        "deepslate_iron" => 0x6b645f,
        "deepslate_copper" => 0x5c5d59,
        "deepslate_diamond" => 0x536a6b,
        "deepslate_redstone" => 0x69494b,
        "deepslate_emerald" => 0x4e6858,
        "deepslate_coal" => 0x4a4a4c,
        "nether_quartz" => 0x76423e,
        "nether_gold" => 0x73372a,
        _ => return None,
    })
}

fn material(id: &str) -> Option<u32> {
    Some(if let Some(name) = id.strip_suffix("_ore") {
        ore_color(name)?
    } else if id.contains("copper") || id.ends_with("lightning_rod") {
        if id.starts_with("oxidized_") {
            0x4a9283
        } else if id.starts_with("weathered_") {
            0x709b79
        } else if id.starts_with("exposed_") {
            0x9d795e
        } else {
            0xb96548
        }
    } else if id.contains("water") || id == "bubble_column" {
        0x427eaa
    } else if id.contains("lava") || id.contains("magma") {
        0xeb7929
    } else if id.contains("pale_oak") {
        0xd7d5ca
    } else if id.contains("poplar") {
        0xc99761
    } else if id.contains("resin") {
        0xd45d1c
    } else if id.contains("cinnabar") {
        0xac4436
    } else if id.contains("sulfur") {
        0xd5b63b
    } else if id.starts_with("cherry_") || id.starts_with("stripped_cherry_") {
        0xe7b4bd
    } else if id.contains("leaves") || id.contains("vine") || id.contains("azalea") {
        0x436d41
    } else if id.starts_with("mossy_cobblestone") {
        0x6e765f
    } else if id.starts_with("mossy_stone_brick") {
        0x737969
    } else if id.contains("grass") || id.contains("fern") {
        0x84a85c
    } else if id.contains("_coral") {
        match id.split('_').next() {
            Some("tube") => 0x3157cf,
            Some("brain") => 0xcf5b9f,
            Some("bubble") => 0xa51aa2,
            Some("fire") => 0xa4232f,
            Some("horn") => 0xd8c842,
            _ => 0x827b78,
        }
    } else if id.contains("lily_pad") || id.contains("kelp") {
        0x4c8f73
    } else if id.contains("dirt")
        || id.contains("mud")
        || id.contains("path")
        || id.contains("dripstone")
    {
        0x927057
    } else if id.contains("red_sand") || id.contains("acacia") || id.contains("pumpkin") {
        0xc36a3a
    } else if id.contains("soul_") {
        0x604e40
    } else if id.contains("sand") || id.contains("end_stone") || id.contains("bamboo") {
        0xe5d399
    } else if id.contains("snow") || id.contains("quartz") || id.contains("calcite") {
        0xe6e5df
    } else if id.contains("diorite") || id.starts_with("iron_") {
        0xbfc0bd
    } else if id.contains("glass") || id.contains("ice") {
        0x9dc6cb
    } else if id.contains("warped") || id.contains("prismarine") {
        0x4a9283
    } else if id.contains("deepslate")
        || id.contains("blackstone")
        || id.contains("obsidian")
        || id.contains("basalt")
        || id == "coal_block"
    {
        0x404048
    } else if id.contains("tuff") || id.contains("cobblestone") {
        0x73766e
    } else if id.contains("stone_brick") {
        0x96948c
    } else if id.contains("nether_brick") && !id.starts_with("red_") {
        0x452533
    } else if id.contains("crimson") || id.contains("mangrove") || id.starts_with("red_nether") {
        0x873936
    } else if id.starts_with("brick") || id.contains("granite") || id == "terracotta" {
        0xad6048
    } else if id.contains("hay") || id.contains("torch") || id.contains("lantern") {
        0xe2b654
    } else if id.contains("purpur") || id.contains("amethyst") {
        0x986bb1
    } else if id.contains("birch") {
        0xd7c285
    } else if id.contains("oak") && !id.contains("dark") || id.contains("jungle") {
        0xc4a36a
    } else if id.contains("log")
        || id.contains("spruce")
        || id.contains("dark_oak")
        || id.contains("chest")
        || id.contains("wood")
    {
        0x735138
    } else if id.contains("stone") || id.contains("gravel") || id.contains("andesite") {
        0x838388
    } else {
        return None;
    })
}

// one approximate surface color per column, available before choosing the client JAR
pub(crate) fn map_color(id: &str) -> [u8; 3] {
    known_color(id).unwrap_or([0xb3, 0xad, 0xa2])
}

// keep the fallback for custom blocks out of vanilla coverage checks
pub(crate) fn known_color(id: &str) -> Option<[u8; 3]> {
    let id = id.strip_prefix("waxed_").unwrap_or(id);
    let id = id.strip_prefix("potted_").unwrap_or(id);
    let code = match id {
        "diamond_block" | "beacon" => 0x5edfd4,
        "emerald_block" => 0x28b764,
        "gold_block" => 0xf6d03e,
        "raw_gold_block" => 0xdea92f,
        "lapis_block" => 0x1f438c,
        "end_portal" | "end_gateway" | "sculk" => 0x163537,
        "iron_block" | "sea_lantern" | "bone_block" | "white_tulip" | "oxeye_daisy"
        | "lily_of_the_valley" | "cobweb" => 0xe6e5df,
        "wet_sponge" | "sponge" | "wheat" | "sunflower" | "dandelion" => 0xd7b34d,
        "honey_block" | "honeycomb_block" | "glowstone" | "shroomlight" | "fire"
        | "orange_tulip" | "jack_o_lantern" => 0xe69d3e,
        "farmland" | "podzol" | "brown_mushroom" | "brown_mushroom_block" => 0x795335,
        "moss_block" | "moss_carpet" => 0x596e2d,
        "mud" | "muddy_mangrove_roots" => 0x3c393d,
        "bookshelf" | "chiseled_bookshelf" => 0xa2834f,
        "barrel" => 0x87653a,
        "crafting_table" => 0x78492a,
        "cactus" | "big_dripleaf" | "small_dripleaf" | "sweet_berry_bush" => 0x4c863e,
        "sugar_cane" | "melon" | "slime_block" | "potatoes" | "carrots" => 0x8dbf56,
        "nether_wart_block" | "netherrack" => 0x702d2e,
        "poppy" | "red_tulip" | "redstone_block" | "red_mushroom" | "red_mushroom_block"
        | "rose_bush" | "tnt" => 0xb02e26,
        "pink_tulip" | "pink_petals" | "peony" | "spore_blossom" => 0xf38baa,
        "blue_orchid" | "cornflower" => 0x678ccd,
        "nether_portal" | "chorus_flower" | "chorus_plant" => 0x703392,
        "bedrock" | "netherite_block" | "anvil" | "chipped_anvil" | "damaged_anvil" => 0x4c4a4b,
        "pale_moss_block" | "pale_moss_carpet" | "pale_hanging_moss" | "pale_oak_leaves"
        | "pale_oak_sapling" => 0x93988a,
        "creaking_heart" => 0x725947,
        "open_eyeblossom" | "leaf_litter" | "shelf_mushroom" => 0xba6d33,
        "closed_eyeblossom" | "dried_ghast" => 0x969187,
        "short_dry_grass" | "tall_dry_grass" | "dead_bush" | "hanging_roots" => 0xab8453,
        "firefly_bush" | "bush" | "big_dripleaf_stem" | "creeper_head" | "creeper_wall_head" => {
            0x518744
        }
        "cactus_flower" => 0xdf5b97,
        "wildflowers" | "golden_dandelion" | "yellow_poplar_leaves" | "poplar_sapling" => 0xe7b52d,
        "orange_poplar_leaves" => 0xd9832d,
        "red_poplar_leaves" | "red_shrub" => 0xa63826,
        "straw_bed" | "scaffolding" | "bee_nest" => 0xd8ae5e,
        "icicle" | "ice_crystal" => 0x90dafa,
        "brittle_ice" => 0x779ed2,
        "chiseled_soulshale" | "ancient_debris" => 0x64463f,
        "allium" | "lilac" | "shulker_box" => 0xb282c0,
        "azure_bluet" | "cake" | "candle_cake" | "end_rod" | "candle" | "turtle_egg" => 0xe8dfc7,
        "honeycomb"
        | "bell"
        | "light_weighted_pressure_plate"
        | "light"
        | "powered_rail"
        | "campfire" => 0xefbd47,
        "wither_rose"
        | "wither_skeleton_skull"
        | "wither_skeleton_wall_skull"
        | "dragon_head"
        | "dragon_wall_head"
        | "dragon_egg"
        | "respawn_anchor" => 0x272031,
        "skeleton_skull"
        | "skeleton_wall_skull"
        | "mushroom_stem"
        | "heavy_weighted_pressure_plate" => 0xc9c6ba,
        "zombie_head"
        | "zombie_wall_head"
        | "sea_pickle"
        | "melon_stem"
        | "attached_melon_stem" => 0x607243,
        "piglin_head" | "piglin_wall_head" | "raw_iron_block" | "player_wall_head"
        | "player_head" => 0xb78970,
        "flower_pot" | "decorated_pot" | "command_block" => 0x995039,
        "beetroots" | "nether_wart" | "target" | "barrier" | "enchanting_table" => 0x993033,
        "pitcher_crop" | "pitcher_plant" | "calibrated_sculk_sensor" => 0x67679b,
        "nether_sprouts" | "sculk_sensor" | "sculk_vein" | "spawner" | "trial_spawner"
        | "vault" => 0x1b4c53,
        "end_portal_frame" | "sculk_catalyst" | "sculk_shrieker" | "conduit" | "sniffer_egg" => {
            0x487169
        }
        "mycelium"
        | "structure_block"
        | "structure_void"
        | "repeating_command_block"
        | "test_block"
        | "test_instance_block"
        | "jigsaw" => 0x796876,
        "ochre_froglight" => 0xf3da9f,
        "pearlescent_froglight" => 0xe6bfdb,
        "verdant_froglight" | "glow_lichen" | "chain_command_block" => 0x88af95,
        "clay" | "heavy_core" => 0x9ea5b2,
        "blast_furnace" | "furnace" | "smoker" | "observer" | "dispenser" | "dropper"
        | "crafter" | "lever" | "rail" | "activator_rail" | "detector_rail" | "brewing_stand" => {
            0x777574
        }
        "repeater" | "comparator" | "tripwire" | "tripwire_hook" => 0xb6aea7,
        "hopper" | "cauldron" | "chain" | "iron_chain" | "smithing_table" | "frogspawn" => 0x494850,
        "beehive" | "loom" | "ladder" | "fletching_table" | "lectern" | "daylight_detector"
        | "piston" | "piston_head" | "moving_piston" => 0xb69460,
        "sticky_piston" => 0x90a472,
        "jukebox" | "note_block" | "cartography_table" | "item_frame" | "glow_item_frame"
        | "composter" | "cocoa" => 0x754c35,
        _ => dyed(id).or_else(|| material(id))?,
    };
    let [_, r, g, b] = code.to_be_bytes();
    Some([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn new_building_sets_keep_dye_oxidation_and_leaf_colors() {
        for base in [
            "light_blue_wool",
            "red_concrete",
            "pale_oak",
            "poplar",
            "resin_brick",
            "sulfur",
            "cinnabar",
        ] {
            let code = known_color(&format!("{base}_stairs")).unwrap();
            assert_eq!(map_color(&format!("{base}_slab")), code);
        }
        assert_eq!(
            map_color("light_blue_wool_stairs"),
            map_color("light_blue_wool")
        );
        assert_eq!(
            map_color("waxed_oxidized_lightning_rod"),
            map_color("oxidized_copper")
        );
        let distinct: BTreeSet<_> = [
            "yellow_poplar_leaves",
            "red_poplar_leaves",
            "orange_poplar_leaves",
            "pale_oak_leaves",
            "oak_leaves",
        ]
        .map(map_color)
        .into();
        assert_eq!(distinct.len(), 5);
        assert_eq!(map_color("iron_chain"), map_color("chain"));
        assert!(known_color("future_block").is_none());
    }

    #[test]
    fn ores_keep_the_stone_background() {
        for name in [
            "gold", "lapis", "copper", "iron", "coal", "diamond", "redstone", "emerald",
        ] {
            let block = map_color(&format!("{name}_block"));
            let ore = map_color(&format!("{name}_ore"));
            let deep = map_color(&format!("deepslate_{name}_ore"));
            assert_ne!(block, ore, "{name}");
            assert_ne!(block, deep, "{name}");
            for rgb in [ore, deep] {
                assert!(
                    rgb.iter().max().unwrap() - rgb.iter().min().unwrap() < 50,
                    "{name}"
                );
            }
            assert!(
                ore.iter().zip(deep).all(|(&light, dark)| light > dark),
                "{name}"
            );
        }
        assert_ne!(map_color("nether_quartz_ore"), map_color("quartz_block"));
        assert_ne!(map_color("nether_gold_ore"), map_color("gold_block"));
    }

    #[test]
    fn distinguish_paving_from_grass_and_moss() {
        let grass = map_color("grass_block");
        let moss = map_color("moss_block");
        assert_ne!(moss, grass);
        for (root, block) in [
            ("mossy_cobblestone", "mossy_cobblestone"),
            ("mossy_stone_brick", "mossy_stone_bricks"),
        ] {
            let stone = map_color(block);
            assert_ne!(stone, grass);
            assert_ne!(stone, moss);
            for kind in ["slab", "stairs", "wall"] {
                assert_eq!(map_color(&format!("{root}_{kind}")), stone);
            }
        }
        assert_ne!(map_color("mud"), map_color("mud_bricks"));
        let coral = ["tube", "brain", "bubble", "fire", "horn"];
        let live: BTreeSet<_> = coral.map(|c| map_color(&format!("{c}_coral_block"))).into();
        assert_eq!(live.len(), coral.len());
        assert!(!live.contains(&map_color("dead_brain_coral_block")));
    }

    #[test]
    fn roofs_keep_the_material_and_weathering_stage() {
        let mut stages = BTreeSet::new();
        for prefix in ["", "exposed_", "weathered_", "oxidized_"] {
            let color = map_color(&format!("{prefix}cut_copper"));
            assert!(stages.insert(color));
            for kind in [
                "cut_copper_stairs",
                "cut_copper_slab",
                "chiseled_copper",
                "copper_grate",
            ] {
                for wax in ["", "waxed_"] {
                    assert_eq!(map_color(&format!("{wax}{prefix}{kind}")), color);
                }
            }
        }
        let [red, green, _] = map_color("weathered_cut_copper_stairs");
        assert!(green > red);
        assert_ne!(map_color("brick_stairs"), map_color("nether_brick_stairs"));
        assert_ne!(map_color("tuff_bricks"), map_color("bricks"));
        assert_ne!(map_color("cherry_leaves"), map_color("oak_leaves"));
    }

    #[test]
    fn distinguish_dyes_from_natural_material_names() {
        let dyes = [
            "white",
            "orange",
            "magenta",
            "light_blue",
            "yellow",
            "lime",
            "pink",
            "gray",
            "light_gray",
            "cyan",
            "purple",
            "blue",
            "brown",
            "green",
            "red",
            "black",
        ];
        for kind in [
            "wool",
            "carpet",
            "concrete",
            "terracotta",
            "stained_glass",
            "stained_glass_pane",
            "wall_banner",
        ] {
            let palette: BTreeSet<_> = dyes.map(|d| map_color(&format!("{d}_{kind}"))).into();
            assert_eq!(palette.len(), 16, "{kind}");
        }
        for name in dyes {
            let wool = map_color(&format!("{name}_wool"));
            assert_eq!(wool, map_color(&format!("{name}_concrete_powder")));
            assert_ne!(wool, map_color(&format!("{name}_terracotta")));
        }
        assert_eq!(map_color("blue_ice"), map_color("ice"));
        assert_ne!(map_color("red_sandstone_stairs"), map_color("red_wool"));
        assert_eq!(map_color("dark_oak_slab"), map_color("dark_oak_planks"));
    }
}
