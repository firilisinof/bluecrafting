use blueprint::{Decoration, NoticeKind, State};
use serde_json::Value;

use super::{Hits, List};
use NoticeKind::{Flowing, Survival, Unknown, Waterlogged};

fn unavailable(id: &str) -> bool {
    matches!(
        id,
        "barrier"
            | "bedrock"
            | "chorus_plant"
            | "light"
            | "test_block"
            | "test_instance_block"
            | "structure_block"
            | "structure_void"
            | "jigsaw"
            | "debug_stick"
            | "command_block"
            | "repeating_command_block"
            | "chain_command_block"
            | "command_block_minecart"
            | "spawner"
            | "trial_spawner"
            | "vault"
            | "budding_amethyst"
            | "end_portal"
            | "end_portal_frame"
            | "end_gateway"
            | "nether_portal"
            | "reinforced_deepslate"
            | "petrified_oak_slab"
            | "knowledge_book"
            | "player_head"
            | "moving_piston"
            | "suspicious_gravel"
            | "suspicious_sand"
            | "frogspawn"
            | "frosted_ice"
            | "infested_stone"
            | "infested_cobblestone"
            | "infested_stone_bricks"
            | "infested_cracked_stone_bricks"
            | "infested_mossy_stone_bricks"
            | "infested_chiseled_stone_bricks"
            | "infested_deepslate"
    ) || id.ends_with("_spawn_egg")
}

fn quantity(s: &State) -> Option<u64> {
    let id = s.id();
    let (field, max) = match id {
        "snow" => ("layers", 8),
        "sea_pickle" => ("pickles", 4),
        "turtle_egg" => ("eggs", 4),
        "pink_petals" | "wildflowers" => ("flower_amount", 4),
        "leaf_litter" => ("segment_amount", 4),
        "candle" => ("candles", 4),
        "vine" | "glow_lichen" | "sculk_vein" | "resin_clump" => {
            let sides = ["up", "down", "north", "south", "west", "east"]
                .into_iter()
                .filter(|side| s.property(side) == "true")
                .count();
            return Some(sides.max(1) as u64);
        }
        id if id.ends_with("_candle") => ("candles", 4),
        id if id.ends_with("_slab") && s.property("type") == "double" => return Some(2),
        _ => return Some(1),
    };
    match s.property(field) {
        "" => Some(1),
        n => n.parse().ok().filter(|n| (1..=max).contains(n)),
    }
}

impl List<'_> {
    fn item(&mut self, id: &str, hits: Hits, n: u64) {
        let id = id.strip_prefix("minecraft:").unwrap_or(id);
        if unavailable(id) {
            self.notice(Survival, id, hits);
        } else if matches!(id, "water" | "lava") || self.game.has_item(id) {
            *self.items.entry(id.to_owned()).or_default() += hits.count * n;
        } else {
            self.notice(Unknown, id, hits);
        }
    }

    pub(super) fn contained_water(&mut self, s: &State, hits: Hits) {
        if hits.count > 0
            && (s.property("waterlogged") == "true"
                || matches!(s.id(), "kelp" | "kelp_plant" | "seagrass" | "tall_seagrass"))
        {
            self.item("water", hits, 1);
            self.notice(Waterlogged, s.id(), hits);
        }
    }

    pub(super) fn block(&mut self, s: &State, hits: Hits) {
        let id = s.id();
        if id.contains(':') {
            self.notice(Unknown, id, hits);
            return;
        }
        let Some(n) = quantity(s) else {
            self.notice(Unknown, id, hits);
            return;
        };
        let alias;
        let item = match id {
            "water" | "lava" => match s.property("level") {
                "0" | "" => id,
                level => {
                    if level.parse::<u8>().is_ok_and(|v| v <= 15) {
                        self.notice(Flowing, id, hits);
                    } else {
                        self.notice(Unknown, id, hits)
                    }
                    return;
                }
            },
            "bubble_column" => "water",
            "powder_snow" => "powder_snow_bucket",
            "water_cauldron" | "lava_cauldron" | "powder_snow_cauldron" => {
                self.item("cauldron", hits, 1);
                match id {
                    "water_cauldron" => "water",
                    "lava_cauldron" => "lava",
                    _ => "powder_snow_bucket",
                }
            }
            "redstone_wire" => "redstone",
            "tripwire" => "string",
            "wall_torch" => "torch",
            "wheat" => "wheat_seeds",
            "carrots" => "carrot",
            "potatoes" => "potato",
            "beetroots" => "beetroot_seeds",
            "sweet_berry_bush" => "sweet_berries",
            "torchflower_crop" => "torchflower_seeds",
            "pitcher_crop" => "pitcher_pod",
            "pumpkin_stem" | "attached_pumpkin_stem" => "pumpkin_seeds",
            "melon_stem" | "attached_melon_stem" => "melon_seeds",
            "cave_vines" | "cave_vines_plant" => "glow_berries",
            "cocoa" => "cocoa_beans",
            "kelp_plant" => "kelp",
            "twisting_vines_plant" => "twisting_vines",
            "weeping_vines_plant" => "weeping_vines",
            "bamboo_sapling" => "bamboo",
            "big_dripleaf_stem" => "big_dripleaf",
            "tall_seagrass" => "seagrass",
            "farmland" | "dirt_path" => {
                self.notice(NoticeKind::InPlace, id, hits);
                "dirt"
            }
            "piston_head" if s.property("type") == "sticky" => "sticky_piston",
            "piston_head" => "piston",
            "fire" | "soul_fire" => {
                self.notice(Survival, id, hits);
                return;
            }
            _ if id.starts_with("potted_") => {
                self.item("flower_pot", hits, 1);
                match &id[7..] {
                    "azalea_bush" => "azalea",
                    "flowering_azalea_bush" => "flowering_azalea",
                    plant => plant,
                }
            }
            _ if id.ends_with("candle_cake") => {
                self.item("cake", hits, 1);
                &id[..id.len() - 5]
            }
            _ if id.contains("_wall_") => {
                alias = id.replace("_wall_", "_");
                &alias
            }
            _ => id,
        };
        self.item(item, hits, n);
    }

    pub(super) fn decoration(&mut self, d: &Decoration, hits: Hits) {
        let id = d.kind.strip_prefix("minecraft:").unwrap_or(&d.kind);
        self.item(id, hits, 1);
        for field in ["Item", "ArmorItems", "HandItems"] {
            let Some(json) = d.details.get(field) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<Value>(json) else {
                self.notice(Unknown, id, hits);
                continue;
            };
            let items = match &value {
                Value::Array(items) => items.as_slice(),
                item => std::slice::from_ref(item),
            };
            for item in items {
                if item.as_object().is_some_and(|obj| obj.is_empty()) {
                    continue;
                }
                if let Some(name) = item["id"].as_str() {
                    if name != "minecraft:air" {
                        // one displayed item per frame or equipment slot
                        self.item(name, hits, 1);
                    }
                } else {
                    self.notice(Unknown, id, hits)
                }
            }
        }
    }
}
