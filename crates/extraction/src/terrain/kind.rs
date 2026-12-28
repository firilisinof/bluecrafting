use blueprint::State;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Outside,
    Air,
    Stone,
    Earth,
    Ground,
    Built,
    Upright,
    Plant,
    Wood,
    Leaf,
    Cover,
    Ambiguous,
}

impl Kind {
    pub fn natural(self) -> bool {
        matches!(self, Self::Stone | Self::Ground | Self::Earth)
    }

    pub fn wall(self) -> bool {
        matches!(self, Self::Built | Self::Upright)
    }

    pub fn open(self) -> bool {
        matches!(self, Self::Air | Self::Plant | Self::Cover)
    }
}

// materials supply evidence, the local geometry determines membership
pub(super) fn kind(state: &State) -> Kind {
    if state.air() {
        return Kind::Air;
    }
    let id = state.id();
    match id {
        "sulfur" | "cinnabar" | "stone" | "deepslate" | "tuff" | "granite" | "diorite"
        | "andesite" | "calcite" | "sandstone" | "red_sandstone" | "terracotta" | "basalt"
        | "smooth_basalt" => Kind::Stone,
        "dirt" | "grass_block" | "coarse_dirt" | "rooted_dirt" | "podzol" | "mycelium" | "mud"
        | "pale_moss_block" | "moss_block" => Kind::Earth,
        "potent_sulfur" | "bedrock" | "clay" | "gravel" | "sand" | "red_sand"
        | "dripstone_block" | "snow_block" | "amethyst_block" | "budding_amethyst" => Kind::Ground,
        _ if id.ends_with("_ore") => Kind::Ground,
        "bush" | "cactus_flower" | "closed_eyeblossom" | "open_eyeblossom" | "wildflowers"
        | "short_dry_grass" | "tall_dry_grass" | "firefly_bush" | "leaf_litter"
        | "golden_dandelion" | "pale_moss_carpet" | "red_shrub" | "short_grass" | "tall_grass"
        | "fern" | "large_fern" | "bamboo" | "seagrass" | "tall_seagrass" | "sugar_cane"
        | "lily_pad" | "kelp" | "kelp_plant" | "cactus" | "cornflower" | "dandelion" | "poppy"
        | "blue_orchid" | "allium" | "azure_bluet" | "oxeye_daisy" | "lily_of_the_valley"
        | "wither_rose" | "sunflower" | "lilac" | "rose_bush" | "peony" | "pink_petals"
        | "dead_bush" | "sweet_berry_bush" | "red_mushroom" | "brown_mushroom" | "azalea"
        | "flowering_azalea" | "snow" | "moss_carpet" => Kind::Plant,
        _ if !id.starts_with("potted_") && (id.ends_with("_sapling") || id.ends_with("_tulip")) => {
            Kind::Plant
        }
        "pale_hanging_moss"
        | "resin_clump"
        | "sulfur_spike"
        | "shelf_mushroom"
        | "ice_crystal"
        | "icicle"
        | "vine"
        | "pointed_dripstone"
        | "glow_lichen"
        | "hanging_roots"
        | "spore_blossom"
        | "cave_vines"
        | "cave_vines_plant"
        | "amethyst_cluster"
        | "small_amethyst_bud"
        | "medium_amethyst_bud"
        | "large_amethyst_bud" => Kind::Cover,
        _ if id.ends_with("_leaves") && state.property("persistent") != "true" => Kind::Leaf,
        _ if id.ends_with("_log")
            && !id.starts_with("stripped_")
            && matches!(state.property("axis"), "" | "y") =>
        {
            Kind::Wood
        }
        "creaking_heart" if state.property("natural") == "true" => Kind::Wood,
        "brittle_ice" | "water" | "lava" | "ice" | "packed_ice" => Kind::Ambiguous,
        _ if id.ends_with("_leaves") || id.ends_with("_log") && !id.starts_with("stripped_") => {
            Kind::Ambiguous
        }
        _ => Kind::Built,
    }
}
