use blueprint::State;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Outside,
    Air,
    Stone,
    Earth,
    Moss,
    Meadow,
    Path,
    Ground,
    Built,
    Paving,
    Upright,
    Support,
    Plant,
    Wood,
    Leaf,
    Hedge,
    Cover,
    Water,
    Lava,
    Ambiguous,
}

impl Kind {
    pub fn natural(self) -> bool {
        matches!(
            self,
            Self::Stone | Self::Ground | Self::Earth | Self::Moss | Self::Path
        )
    }

    pub fn placed(self) -> bool {
        matches!(self, Self::Built | Self::Paving)
    }

    pub fn fluid(self) -> bool {
        matches!(self, Self::Water | Self::Lava)
    }

    pub fn rock(self) -> bool {
        matches!(self, Self::Stone | Self::Upright | Self::Support)
    }

    pub fn wall(self) -> bool {
        self.placed() || self == Self::Upright
    }

    pub fn open(self) -> bool {
        matches!(self, Self::Air | Self::Plant | Self::Meadow | Self::Cover)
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
        "dirt_path" => Kind::Path,
        "dirt" | "grass_block" | "coarse_dirt" | "rooted_dirt" | "podzol" | "mycelium" | "mud" => {
            Kind::Earth
        }
        "pale_moss_block" | "moss_block" => Kind::Moss,
        "potent_sulfur" | "bedrock" | "clay" | "gravel" | "sand" | "red_sand"
        | "dripstone_block" | "snow_block" | "amethyst_block" | "budding_amethyst" => Kind::Ground,
        _ if id.ends_with("_ore") => Kind::Ground,
        "short_grass" | "tall_grass" | "fern" | "large_fern" | "moss_carpet"
        | "pale_moss_carpet" => Kind::Meadow,
        "bush" | "cactus_flower" | "closed_eyeblossom" | "open_eyeblossom" | "wildflowers"
        | "short_dry_grass" | "tall_dry_grass" | "firefly_bush" | "leaf_litter"
        | "golden_dandelion" | "red_shrub" | "bamboo" | "sugar_cane" | "lily_pad" | "cactus"
        | "cornflower" | "dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet"
        | "oxeye_daisy" | "lily_of_the_valley" | "wither_rose" | "sunflower" | "lilac"
        | "rose_bush" | "peony" | "pink_petals" | "dead_bush" | "sweet_berry_bush"
        | "red_mushroom" | "brown_mushroom" | "azalea" | "flowering_azalea" | "snow" => Kind::Plant,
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
        // submerged plants occupy water cells and do not split the surrounding sheet
        "water" | "seagrass" | "tall_seagrass" | "kelp" | "kelp_plant" | "bubble_column" => {
            Kind::Water
        }
        "lava" => Kind::Lava,
        "brittle_ice" | "ice" | "packed_ice" | "blue_ice" | "frosted_ice" => Kind::Ambiguous,
        _ if id.ends_with("_leaves") => Kind::Hedge,
        _ if id.ends_with("_log") && !id.starts_with("stripped_") => Kind::Ambiguous,
        // common path and boundary materials can also be structural
        _ if id.ends_with("_terracotta") && !id.ends_with("_glazed_terracotta") => Kind::Paving,
        "mossy_stone_bricks"
        | "cracked_stone_bricks"
        | "stone_bricks"
        | "mossy_cobblestone"
        | "cobblestone"
        | "stone_button" => Kind::Paving,
        _ if id.ends_with("_fence")
            || id.ends_with("_wall")
            || id.ends_with("_slab")
            || id.ends_with("_stairs") =>
        {
            Kind::Paving
        }
        _ => Kind::Built,
    }
}
