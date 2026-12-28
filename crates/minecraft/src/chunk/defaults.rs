// since 26.3 the compact palette form also represents blocks in their default state
use blueprint::{JavaVersion, State};

pub(super) fn expand(state: &mut State, version: JavaVersion) {
    if !state.properties.is_empty() || state.id().contains(':') {
        return;
    }
    for &(key, value) in defaults(state.id(), version) {
        state.properties.insert(key.into(), value.into());
    }
}

macro_rules! props {
    ($($name:ident = $value:tt),+ $(,)?) => {
        &[$((stringify!($name), stringify!($value))),+]
    };
}

fn defaults(id: &str, version: JavaVersion) -> &'static [(&'static str, &'static str)] {
    match id {
        "air" | "stone" | "dirt" | "bamboo_sapling" => &[],
        _ if id.starts_with("potted_") => &[],
        _ if id.ends_with("_slab") => props!(type=bottom, waterlogged=false),
        _ if id.ends_with("_stairs") => props!(
            facing = north,
            half = bottom,
            shape = straight,
            waterlogged = false
        ),
        _ if id.ends_with("_wall") => props!(
            east = none,
            north = none,
            south = none,
            west = none,
            up = true,
            waterlogged = false
        ),
        _ if id.ends_with("_door") => props!(
            facing = north,
            half = lower,
            hinge = left,
            open = false,
            powered = false
        ),
        _ if id.ends_with("_trapdoor") => props!(
            facing = north,
            half = bottom,
            open = false,
            powered = false,
            waterlogged = false
        ),
        _ if id.ends_with("_fence_gate") => props!(
            facing = north,
            in_wall = false,
            open = false,
            powered = false
        ),
        _ if id.ends_with("_fence") || id.ends_with("_bars") || id.ends_with("glass_pane") => {
            props!(
                east = false,
                north = false,
                south = false,
                west = false,
                waterlogged = false
            )
        }
        _ if id.ends_with("_leaves") => {
            props!(distance = 7, persistent = false, waterlogged = false)
        }
        _ if id.ends_with("_sapling") => props!(stage = 0),
        _ if id.ends_with("_bed") => props!(facing = north, occupied = false, part = foot),
        _ if id.ends_with("_shelf") => props!(
            facing = north,
            powered = false,
            side_chain = unconnected,
            waterlogged = false
        ),
        _ if id.ends_with("copper_golem_statue") => props!(
            copper_golem_pose = standing,
            facing = north,
            waterlogged = false
        ),
        _ if id.ends_with("copper_bulb") => props!(lit = false, powered = false),
        _ if id.ends_with("lightning_rod") => {
            props!(facing = up, powered = false, waterlogged = false)
        }
        _ if id.ends_with("_chain") => props!(axis = y, waterlogged = false),
        _ if id.ends_with("_wall_head") || id.ends_with("_wall_skull") => {
            props!(facing = north, powered = false)
        }
        "piston_head" => props!(facing=north, short=false, type=normal),
        _ if id.ends_with("_head") || id.ends_with("_skull") => {
            props!(powered = false, rotation = 0)
        }
        _ if id.ends_with("_wall_sign") || id.ends_with("_wall_hanging_sign") => {
            props!(facing = north, waterlogged = false)
        }
        _ if id.ends_with("_hanging_sign") => {
            props!(attached = false, rotation = 8, waterlogged = false)
        }
        _ if id.ends_with("_sign") => props!(rotation = 8, waterlogged = false),
        _ if id.ends_with("_wall_banner") || id.ends_with("_glazed_terracotta") => {
            props!(facing = north)
        }
        _ if id.ends_with("_banner") => props!(rotation = 8),
        _ if id.ends_with("_coral_wall_fan") => props!(facing = north, waterlogged = true),
        _ if id.ends_with("_coral") || id.ends_with("_coral_fan") || id == "conduit" => {
            props!(waterlogged = true)
        }
        _ if id.ends_with("candle_cake")
            || id.ends_with("redstone_ore")
            || id == "redstone_lamp" =>
        {
            props!(lit = false)
        }
        _ if id.ends_with("shulker_box") || id == "end_rod" => props!(facing = up),
        _ if id.ends_with("candle") => props!(candles = 1, lit = false, waterlogged = false),
        _ if id.ends_with("_button") || id == "lever" => {
            props!(face = wall, facing = north, powered = false)
        }
        "heavy_weighted_pressure_plate" | "light_weighted_pressure_plate" | "target" => {
            props!(power = 0)
        }
        _ if id.ends_with("_pressure_plate") => props!(powered = false),
        _ if id.ends_with("copper_grate")
            || matches!(
                id,
                "barrier" | "hanging_roots" | "heavy_core" | "mangrove_roots"
            ) =>
        {
            props!(waterlogged = false)
        }
        "big_dripleaf_stem" | "ender_chest" | "ladder" => {
            props!(facing = north, waterlogged = false)
        }
        _ if id.ends_with("chest") => props!(facing=north, type=single, waterlogged=false),
        _ if matches!(id, "lantern" | "soul_lantern") || id.ends_with("copper_lantern") => {
            props!(hanging = false, waterlogged = false)
        }
        _ if id.ends_with("_log")
            || id.ends_with("_wood")
            || id.ends_with("_hyphae")
            || id.ends_with("_pillar")
            || id.ends_with("_froglight")
            || id.ends_with("bamboo_block")
            || id.ends_with("warped_stem")
            || id.ends_with("crimson_stem") =>
        {
            props!(axis = y)
        }
        "basalt"
        | "polished_basalt"
        | "bone_block"
        | "hay_block"
        | "deepslate"
        | "infested_deepslate"
        | "muddy_mangrove_roots" => props!(axis = y),
        "anvil"
        | "chipped_anvil"
        | "damaged_anvil"
        | "attached_melon_stem"
        | "attached_pumpkin_stem"
        | "carved_pumpkin"
        | "jack_o_lantern"
        | "loom"
        | "stonecutter"
        | "wall_torch"
        | "copper_wall_torch"
        | "soul_wall_torch" => props!(facing = north),
        "beetroots" | "brittle_ice" | "cactus" | "carrots" | "chorus_flower" | "frosted_ice"
        | "kelp" | "melon_stem" | "nether_wart" | "potatoes" | "pumpkin_stem" | "sugar_cane"
        | "sweet_berry_bush" | "torchflower_crop" | "twisting_vines" | "weeping_vines"
        | "wheat" => props!(age = 0),
        "large_fern" | "lilac" | "peony" | "pitcher_plant" | "rose_bush" | "sunflower"
        | "tall_grass" | "tall_seagrass" => props!(half = lower),
        "amethyst_cluster"
        | "ice_crystal"
        | "small_amethyst_bud"
        | "medium_amethyst_bud"
        | "large_amethyst_bud" => props!(facing = up, waterlogged = false),
        "activator_rail" | "detector_rail" | "powered_rail" => {
            props!(powered = false, shape = north_south, waterlogged = false)
        }
        "blast_furnace" | "furnace" | "smoker" => props!(facing = north, lit = false),
        "brown_mushroom_block" | "mushroom_stem" | "red_mushroom_block" => props!(
            down = true,
            east = true,
            north = true,
            south = true,
            up = true,
            west = true
        ),
        "chain_command_block" | "command_block" | "repeating_command_block" => {
            props!(conditional = false, facing = north)
        }
        "composter" | "lava" | "water" => props!(level = 0),
        "glow_lichen" | "resin_clump" | "sculk_vein" => props!(
            down = false,
            east = false,
            north = false,
            south = false,
            up = false,
            west = false,
            waterlogged = false
        ),
        "grass_block" | "mycelium" | "podzol" => props!(snowy = false),
        "bee_nest" | "beehive" => props!(facing = north, honey_level = 0),
        "campfire" | "soul_campfire" => props!(
            facing = north,
            lit = true,
            signal_fire = false,
            waterlogged = false
        ),
        "cocoa" | "shelf_mushroom" => props!(age = 0, facing = north),
        "dispenser" | "dropper" => props!(facing = north, triggered = false),
        "pink_petals" | "wildflowers" => props!(facing = north, flower_amount = 1),
        "piston" | "sticky_piston" => props!(extended = false, facing = north),
        "pointed_dripstone" | "sulfur_spike" => props!(
            thickness = tip,
            vertical_direction = up,
            waterlogged = false
        ),
        "powder_snow_cauldron" | "water_cauldron" => props!(level = 1),
        "suspicious_gravel" | "suspicious_sand" => props!(dusted = 0),
        "bamboo" => props!(age = 0, leaves = none, stage = 0),
        "barrel" => props!(facing = north, open = false),
        "bell" => props!(attachment = floor, facing = north, powered = false),
        "big_dripleaf" => props!(facing = north, tilt = none, waterlogged = false),
        "brewing_stand" => props!(
            has_bottle_0 = false,
            has_bottle_1 = false,
            has_bottle_2 = false
        ),
        "bubble_column" => props!(drag = true),
        "cake" => props!(bites = 0),
        "calibrated_sculk_sensor" => props!(
            facing = north,
            power = 0,
            sculk_sensor_phase = inactive,
            waterlogged = false
        ),
        "cave_vines" => props!(age = 0, berries = false),
        "cave_vines_plant" => props!(berries = false),
        "chiseled_bookshelf" => props!(
            facing = north,
            slot_0_occupied = false,
            slot_1_occupied = false,
            slot_2_occupied = false,
            slot_3_occupied = false,
            slot_4_occupied = false,
            slot_5_occupied = false
        ),
        "chorus_plant" => props!(
            down = false,
            east = false,
            north = false,
            south = false,
            up = false,
            west = false
        ),
        "comparator" => props!(facing = north, mode = compare, powered = false),
        "crafter" => props!(crafting = false, orientation = north_up, triggered = false),
        "creaking_heart" => props!(axis = y, creaking_heart_state = uprooted, natural = false),
        "daylight_detector" => props!(inverted = false, power = 0),
        "decorated_pot" => props!(cracked = false, facing = north, waterlogged = false),
        "dried_ghast" => props!(facing = north, hydration = 0, waterlogged = false),
        "end_portal_frame" => props!(eye = false, facing = north),
        "farmland" => props!(moisture = 0),
        "fire" => props!(
            age = 0,
            east = false,
            north = false,
            south = false,
            up = false,
            west = false
        ),
        "grindstone" => props!(face = wall, facing = north),
        "hopper" => props!(enabled = true, facing = down),
        "icicle" => props!(
            attached = false,
            thickness = tip,
            vertical_direction = up,
            waterlogged = false
        ),
        "jigsaw" => props!(orientation = north_up),
        "jukebox" if version.data() >= 5136 => props!(has_record = false, playlist_mode = false),
        "jukebox" => props!(has_record = false),
        "leaf_litter" => props!(facing = north, segment_amount = 1),
        "lectern" => props!(facing = north, has_book = false, powered = false),
        "light" => props!(level = 15, waterlogged = false),
        "mangrove_propagule" => props!(age = 0, hanging = false, stage = 0, waterlogged = false),
        "moving_piston" => props!(facing=north, type=normal),
        "nether_portal" => props!(axis = x),
        "note_block" => props!(instrument = harp, note = 0, powered = false),
        "observer" => props!(facing = south, powered = false),
        "pale_hanging_moss" => props!(tip = true),
        "pale_moss_carpet" => props!(
            bottom = true,
            east = none,
            north = none,
            south = none,
            west = none
        ),
        "pitcher_crop" => props!(age = 0, half = lower),
        "potent_sulfur" => props!(potent_sulfur_state = dry),
        "rail" => props!(shape = north_south, waterlogged = false),
        "redstone_torch" => props!(lit = true),
        "redstone_wall_torch" => props!(facing = north, lit = true),
        "redstone_wire" => props!(
            east = none,
            north = none,
            power = 0,
            south = none,
            west = none
        ),
        "repeater" => props!(delay = 1, facing = north, locked = false, powered = false),
        "respawn_anchor" => props!(charges = 0),
        "scaffolding" => props!(bottom = false, distance = 7, waterlogged = false),
        "sculk_catalyst" => props!(bloom = false),
        "sculk_sensor" => props!(
            power = 0,
            sculk_sensor_phase = inactive,
            waterlogged = false
        ),
        "sculk_shrieker" => props!(can_summon = false, shrieking = false, waterlogged = false),
        "sea_pickle" => props!(pickles = 1, waterlogged = true),
        "small_dripleaf" => props!(facing = north, half = lower, waterlogged = false),
        "sniffer_egg" => props!(hatch = 0),
        "snow" => props!(layers = 1),
        "structure_block" => props!(mode = load),
        "test_block" => props!(mode = start),
        "tnt" => props!(unstable = false),
        "trial_spawner" => props!(ominous = false, trial_spawner_state = inactive),
        "tripwire" => props!(
            attached = false,
            disarmed = false,
            east = false,
            north = false,
            powered = false,
            south = false,
            west = false
        ),
        "tripwire_hook" => props!(attached = false, facing = north, powered = false),
        "turtle_egg" => props!(eggs = 1, hatch = 0),
        "vault" => props!(facing = north, ominous = false, vault_state = inactive),
        "vine" => props!(
            east = false,
            north = false,
            south = false,
            up = false,
            west = false
        ),
        _ => &[],
    }
}

#[test]
#[ignore = "requires a matching client and block state report for Java 26.3 or later"]
fn audit_palette_defaults() {
    use crate::assets::GameData;
    use std::{collections::BTreeMap, env, fs, path::Path};

    let jar = env::var_os("BLUECRAFTING_JAR").unwrap();
    let path = env::var_os("BLUECRAFTING_STATES").unwrap();
    let version = GameData::load(Path::new(&jar), |_| Ok(()))
        .unwrap()
        .version();
    assert!(version.data() >= 5023);
    let schema: BTreeMap<String, (serde::de::IgnoredAny, BTreeMap<String, String>)> =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut errors = Vec::new();
    for (id, (_, expected)) in &schema {
        let mut state = State {
            name: format!("minecraft:{id}"),
            properties: BTreeMap::new(),
        };
        expand(&mut state, version);
        if &state.properties != expected {
            errors.push(format!(
                "{id} expected {expected:?}, got {:?}",
                state.properties
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    println!(
        "Java {version} restored all {} default block states",
        schema.len()
    );
}
