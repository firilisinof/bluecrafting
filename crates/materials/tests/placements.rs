use std::{collections::BTreeMap, fs::File, io::Write};

use blueprint::{
    Bounds, Decoration, MaterialRequest, Materials, NoticeKind, Selection, State, Volume,
};
use materials::recipe::Book;
use minecraft::assets::GameData;
use zip::{ZipWriter, write::SimpleFileOptions};

// a data-only item registry with no usable block meshes or installed game files
fn game() -> GameData {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("input.jar");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    for name in [
        "version.json",
        "assets/minecraft/blockstates/stone.json",
        "assets/minecraft/models/block/stone.json",
        "assets/minecraft/textures/block/stone.png",
        "data/minecraft/recipe/stone.json",
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        if name == "version.json" {
            zip.write_all(br#"{"id":"1.21","world_version":3953}"#)
                .unwrap()
        }
    }
    for id in "stone oak_door blue_bed piston sticky_piston oak_slab oak_sign blue_banner torch redstone_torch
      skeleton_skull horn_coral_fan redstone string wheat_seeds carrot cocoa_beans glow_berries melon_seeds kelp seagrass twisting_vines
      wildflowers resin_clump leaf_litter straw_bed pale_moss_carpet copper_torch poplar_hanging_sign
      pale_oak_sign golden_dandelion red_concrete_slab black_wool_slab shelf_mushroom tall_dry_grass
      potato beetroot_seeds sweet_berries torchflower_seeds pitcher_pod pumpkin_seeds weeping_vines bamboo big_dripleaf
      snow pink_petals sea_pickle turtle_egg vine glow_lichen sculk_vein candle white_candle cake flower_pot dandelion
      sunflower large_fern small_dripleaf pitcher_plant cauldron powder_snow_bucket dirt stone_bricks stone_brick_stairs
      item_frame glow_item_frame armor_stand diamond diamond_helmet painting rabbit_foot written_book hay_block".split_whitespace() {
        zip.start_file(format!("assets/minecraft/models/item/{id}.json"),SimpleFileOptions::default()).unwrap();
    }
    for (name, data) in [
        (
            "assets/minecraft/lang/en_us.json",
            r#"{
            "block.minecraft.wheat":"Wheat Crops","item.minecraft.wheat":"Wheat",
            "block.minecraft.hay_block":"Hay Bale",
            "item.minecraft.potato":"A tuber",
            "item.minecraft.carrot":"Root",
            "item.minecraft.beetroot_seeds":"Root"
        }"#,
        ),
        (
            "data/minecraft/recipe/hay_block.json",
            r#"{
            "type":"minecraft:crafting_shaped","pattern":["www","www","www"],
            "key":{"w":{"item":"minecraft:wheat"}},"result":{"id":"minecraft:hay_block"}
        }"#,
        ),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    GameData::load(&path, |_| Ok(())).unwrap()
}

fn state(text: &str) -> State {
    let mut parts = text.split_whitespace();
    let id = parts.next().unwrap();
    State {
        name: if id.contains(':') {
            id.to_owned()
        } else {
            format!("minecraft:{id}")
        },
        properties: parts
            .map(|p| {
                let (k, v) = p.split_once('=').unwrap();
                (k.to_string(), v.to_string())
            })
            .collect(),
    }
}

fn volume(blocks: &[&str], width: u32) -> Volume {
    volume_with_depth(blocks, width, 1)
}

fn volume_with_depth(blocks: &[&str], width: u32, depth: u32) -> Volume {
    let h = blocks.len() as u32 / (width * depth);
    let bounds = Bounds::from_corners(
        [0, 0],
        [width as i32 - 1, depth as i32 - 1],
        0,
        h as i32 - 1,
    );
    assert_eq!(bounds.volume() as usize, blocks.len());
    let mut palette = vec![state("air")];
    let mut sections = vec![];
    for i in 0..bounds.sections().volume() {
        let section = bounds.section(i);
        sections.push(
            (0..section.volume())
                .map(|local| {
                    let text = blocks[bounds.offset(section.point(local)) as usize];
                    if text == "air" {
                        return 0;
                    }
                    let value = state(text);
                    if let Some(idx) = palette.iter().position(|v| v == &value) {
                        return idx as u16;
                    }
                    palette.push(value);
                    (palette.len() - 1) as u16
                })
                .collect(),
        )
    }
    let v = Volume {
        palette,
        bounds,
        decorations: vec![],
        sections,
    };
    v.validate().unwrap();
    v
}

fn report(v: &Volume, g: &GameData, layer: Option<u32>) -> Materials {
    materials::count(
        v,
        &Selection::default(),
        g,
        &Book::read(g).defaults(),
        MaterialRequest { layer, after: None },
        || Ok(()),
    )
    .unwrap()
}
fn totals(r: &Materials) -> BTreeMap<&str, u64> {
    r.items
        .iter()
        .map(|row| (row.id.as_str(), row.total))
        .collect()
}

#[test]
fn placement_table() {
    let g = game();
    for (input, expected) in [
        ("oak_slab type=double", "oak_slab:2"),
        ("snow layers=7", "snow:7"),
        ("candle candles=3", "candle:3"),
        ("white_candle candles=4", "white_candle:4"),
        ("sea_pickle pickles=2", "sea_pickle:2"),
        ("turtle_egg eggs=3", "turtle_egg:3"),
        ("pink_petals flower_amount=4", "pink_petals:4"),
        ("vine west=true east=true south=true", "vine:3"),
        ("sculk_vein up=true north=true", "sculk_vein:2"),
        ("glow_lichen east=true down=true up=true", "glow_lichen:3"),
        ("potted_dandelion", "flower_pot:1 dandelion:1"),
        ("white_candle_cake", "cake:1 white_candle:1"),
        ("redstone_wall_torch", "redstone_torch:1"),
        ("wall_torch", "torch:1"),
        ("oak_wall_sign", "oak_sign:1"),
        ("blue_wall_banner", "blue_banner:1"),
        ("skeleton_wall_skull", "skeleton_skull:1"),
        ("horn_coral_wall_fan", "horn_coral_fan:1"),
        ("tripwire", "string:1"),
        ("redstone_wire", "redstone:1"),
        ("wheat", "wheat_seeds:1"),
        ("carrots", "carrot:1"),
        ("potatoes age=7", "potato:1"),
        ("beetroots", "beetroot_seeds:1"),
        ("sweet_berry_bush", "sweet_berries:1"),
        ("torchflower_crop", "torchflower_seeds:1"),
        ("pitcher_crop age=2 half=lower", "pitcher_pod:1"),
        ("pumpkin_stem", "pumpkin_seeds:1"),
        ("attached_pumpkin_stem", "pumpkin_seeds:1"),
        ("attached_melon_stem", "melon_seeds:1"),
        ("cocoa", "cocoa_beans:1"),
        ("cave_vines_plant", "glow_berries:1"),
        ("twisting_vines_plant", "twisting_vines:1"),
        ("weeping_vines_plant", "weeping_vines:1"),
        ("bamboo_sapling", "bamboo:1"),
        ("big_dripleaf_stem", "big_dripleaf:1"),
        ("kelp_plant", "kelp:1 water:1"),
        ("seagrass", "seagrass:1 water:1"),
        ("bubble_column", "water:1"),
        ("powder_snow", "powder_snow_bucket:1"),
        ("piston facing=up extended=false", "piston:1"),
        ("water_cauldron", "cauldron:1 water:1"),
        ("lava_cauldron", "cauldron:1 lava:1"),
        ("powder_snow_cauldron", "cauldron:1 powder_snow_bucket:1"),
        ("farmland", "dirt:1"),
        ("dirt_path", "dirt:1"),
        ("oak_slab waterlogged=true", "water:1 oak_slab:1"),
    ] {
        let r = report(&volume(&[input], 1), &g, None);
        let expected = expected
            .split_whitespace()
            .map(|s| {
                let (id, n) = s.split_once(':').unwrap();
                (id, n.parse().unwrap())
            })
            .collect();
        assert_eq!(totals(&r), expected, "{input}");
        assert!(!r.notices.iter().any(|n| n.kind.incomplete()), "{input}");
    }
}

#[test]
fn multipart_uses_full_selection_and_crosses_section_seams() {
    let g = game();
    for id in [
        "oak_door",
        "sunflower",
        "large_fern",
        "small_dripleaf",
        "pitcher_plant",
    ] {
        let lower = format!("{id} half=lower");
        let upper = format!("{id} half=upper");
        let mut blocks = vec!["air"; 15];
        blocks.extend([lower.as_str(), upper.as_str()]);
        let v = volume(&blocks, 1);
        assert_eq!(totals(&report(&v, &g, None)), BTreeMap::from([(id, 1)]));
        assert_eq!(totals(&report(&v, &g, Some(15))), BTreeMap::from([(id, 1)]));
        let top = report(&v, &g, Some(16));
        assert!(top.items.is_empty());
        assert_eq!(top.notices[0].kind, NoticeKind::FromBelow);
        let mut selection = Selection::new(&v);
        selection.set_override(15, Some(false));
        let split = materials::count(
            &v,
            &selection,
            &g,
            &Book::read(&g).defaults(),
            MaterialRequest::default(),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(split.notices[0].kind, NoticeKind::Split);
        assert_eq!(split.notices[0].key, 16);
        assert_eq!(split.items[0].total, 1);
    }
    let v = volume(
        &[
            "blue_bed facing=east part=foot",
            "blue_bed facing=east part=head",
            "sticky_piston extended=true facing=east",
            "piston_head type=sticky facing=east",
        ],
        4,
    );
    let r = report(&v, &g, None);
    assert_eq!(
        totals(&r),
        BTreeMap::from([("blue_bed", 1), ("sticky_piston", 1)])
    );
    assert!(r.notices.is_empty());
    let split = report(
        &volume(
            &[
                "blue_bed facing=north part=foot",
                "blue_bed facing=east part=head",
            ],
            2,
        ),
        &g,
        None,
    );
    assert_eq!(split.notices[0].kind, NoticeKind::Split);
}

#[test]
fn bed_feet_and_pistons_use_the_facing_neighbor_even_after_a_selection_edit() {
    let g = game();
    let graph = Book::read(&g).defaults();
    // x is fastest, then z, then y in the 3 × 3 × 3 crop, with the base at 13
    for (facing, other) in [
        ("west", 12),
        ("east", 14),
        ("north", 10),
        ("south", 16),
        ("down", 4),
        ("up", 22),
    ] {
        for (item, first, second) in [
            ("piston", "piston extended=true", "piston_head type=normal"),
            (
                "sticky_piston",
                "sticky_piston extended=true",
                "piston_head type=sticky",
            ),
            ("blue_bed", "blue_bed part=foot", "blue_bed part=head"),
        ] {
            if item == "blue_bed" && matches!(facing, "up" | "down") {
                continue;
            }
            let mut blocks = ["air"; 27];
            let base = format!("{first} facing={facing}");
            let head = format!("{second} facing={facing}");
            blocks[13] = &base;
            blocks[other] = &head;
            let v = volume_with_depth(&blocks, 3, 3);
            let full = report(&v, &g, None);
            assert_eq!(totals(&full), BTreeMap::from([(item, 1)]), "{base}");
            assert!(full.notices.is_empty(), "{base}");

            for (excluded, kept) in [(13, other), (other, 13)] {
                let mut selection = Selection::new(&v);
                selection.set_override(excluded as u32, Some(false));
                let split = materials::count(
                    &v,
                    &selection,
                    &g,
                    &graph,
                    MaterialRequest::default(),
                    || Ok(()),
                )
                .unwrap();
                assert_eq!(
                    totals(&split),
                    BTreeMap::from([(item, 1)]),
                    "{base}, kept {kept}"
                );
                assert_eq!(split.notices.len(), 1, "{base}, kept {kept}");
                let notice = &split.notices[0];
                assert_eq!(
                    (notice.kind, notice.key, notice.multiple),
                    (NoticeKind::Split, kept as u32, false),
                    "{base}"
                );
            }
        }
    }
}

#[test]
fn adjacent_but_mismatched_parts_do_not_hide_split_notices() {
    let g = game();
    for (base, next, width) in [
        ("piston extended=true", "piston_head type=normal", 2),
        (
            "blue_bed facing=up part=foot",
            "blue_bed facing=up part=head",
            2,
        ),
        (
            "piston extended=true facing=east",
            "piston_head type=sticky facing=east",
            2,
        ),
        (
            "piston extended=true facing=east",
            "piston_head type=normal facing=west",
            2,
        ),
        (
            "piston extended=false facing=east",
            "piston_head type=normal facing=east",
            2,
        ),
        (
            "piston extended=true facing=east",
            "piston extended=false facing=east",
            2,
        ),
        (
            "oak_door half=lower hinge=left facing=east",
            "oak_door half=upper hinge=right facing=east",
            1,
        ),
        (
            "oak_door half=lower facing=east",
            "oak_door half=upper facing=south",
            1,
        ),
        ("oak_door half=lower", "oak_door half=lower", 1),
        ("oak_door half=lower", "oak_door", 1),
        (
            "blue_bed facing=east part=foot",
            "straw_bed facing=east part=head",
            2,
        ),
        (
            "blue_bed facing=east part=foot",
            "blue_bed facing=south part=head",
            2,
        ),
        (
            "blue_bed facing=east part=foot",
            "blue_bed facing=east part=foot",
            2,
        ),
    ] {
        let list = report(&volume(&[base, next], width), &g, None);
        assert_eq!(
            list.items.iter().map(|row| row.total).sum::<u64>(),
            2,
            "{base}, {next}"
        );
        assert!(
            list.notices.iter().any(|n| n.kind == NoticeKind::Split),
            "{base}, {next}"
        );
    }
}

#[test]
fn mature_pitcher_crops_and_wall_moss_need_an_included_base() {
    let g = game();
    let pitcher = volume(
        &[
            "pitcher_crop age=3 half=lower",
            "pitcher_crop age=3 half=upper",
        ],
        1,
    );
    let list = report(&pitcher, &g, None);
    assert_eq!(totals(&list), BTreeMap::from([("pitcher_pod", 1)]));
    assert!(list.notices.is_empty());
    let upper = "pale_moss_carpet bottom=false east=low";
    for (lower, included) in [
        ("stone", true),
        (upper, true),
        ("pale_moss_carpet bottom=true east=tall", false),
    ] {
        let v = volume(&[lower, upper], 1);
        let mut selection = Selection::new(&v);
        if !included {
            selection.set_override(0, Some(false));
        }
        let top = materials::count(
            &v,
            &selection,
            &g,
            &Book::read(&g).defaults(),
            MaterialRequest {
                layer: Some(1),
                after: None,
            },
            || Ok(()),
        )
        .unwrap();
        assert_eq!(
            totals(&top),
            BTreeMap::from([("pale_moss_carpet", 1)]),
            "{lower}"
        );
        assert_eq!(top.notices.len(), 1);
        assert_eq!(
            (top.notices[0].kind, top.notices[0].key),
            (NoticeKind::Split, 1)
        );
    }
}

#[test]
fn orientations_hidden_interiors_and_multiple_decorations() {
    let g = game();
    let mut v = volume(
        &[
            "stone_brick_stairs facing=east",
            "stone_brick_stairs facing=north",
            "oak_wall_sign",
            "blue_wall_banner",
        ],
        4,
    );
    for (i, (kind, key, details)) in [
        ("sign", 2, None),
        ("banner", 3, None),
        ("painting", 1, None),
        (
            "item_frame",
            0,
            Some(("Item", r#"{"id":"minecraft:diamond"}"#)),
        ),
        (
            "glow_item_frame",
            0,
            Some(("Item", r#"{"id":"minecraft:diamond"}"#)),
        ),
        (
            "armor_stand",
            1,
            Some((
                "ArmorItems",
                r#"[{},{},{},{"id":"minecraft:diamond_helmet"}]"#,
            )),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        v.decorations.push(Decoration {
            id: i.to_string(),
            kind: format!("minecraft:{kind}"),
            position: [key as f64, 0., 0.],
            anchor: [key, 0, 0],
            rotation: [0.; 2],
            details: details
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        })
    }
    v.validate().unwrap();
    let r = report(&v, &g, None);
    assert!(r.notices.is_empty());
    assert_eq!(
        totals(&r),
        BTreeMap::from([
            ("stone_brick_stairs", 2),
            ("oak_sign", 1),
            ("blue_banner", 1),
            ("painting", 1),
            ("item_frame", 1),
            ("glow_item_frame", 1),
            ("diamond", 2),
            ("armor_stand", 1),
            ("diamond_helmet", 1)
        ])
    );
    let mut exclude = Selection::new(&v);
    exclude.set_override(v.decoration_key(4), Some(false));
    exclude.set_override(2, Some(false));
    let r = materials::count(
        &v,
        &exclude,
        &g,
        &Book::read(&g).defaults(),
        MaterialRequest::default(),
        || Ok(()),
    )
    .unwrap();
    let items = totals(&r);
    assert_eq!(items["diamond"], 1);
    assert!(!items.contains_key("glow_item_frame") && !items.contains_key("oak_sign"));
    let v = volume(&["stone_bricks"; 70], 35);
    assert_eq!(report(&v, &g, None).items[0].total, 70);
    assert_eq!(report(&v, &g, Some(1)).items[0].total, 35);
}

#[test]
fn one_hay_bale_uses_nine_harvested_items_and_a_crop_uses_seeds() {
    let g = game();
    let v = volume(&["hay_block", "wheat age=7"], 2);
    let r = report(&v, &g, None);
    assert_eq!(g.label("minecraft:wheat"), "Wheat Crops");
    assert_eq!(
        totals(&r),
        BTreeMap::from([("hay_block", 1), ("wheat_seeds", 1)])
    );
    let wheat = r.resources.iter().find(|row| row.id == "wheat").unwrap();
    assert_eq!(wheat.total, Some(9));
    assert_eq!(wheat.name, "Wheat");
}

#[test]
fn a_drop_in_a_frame_has_a_known_cost_even_without_a_recipe() {
    let g = game();
    let mut v = volume(&["air", "air"], 1);
    for (y, name) in [(0, "rabbit_foot"), (1, "written_book")] {
        v.decorations.push(Decoration {
            id: name.into(),
            kind: "minecraft:item_frame".into(),
            position: [0.5, y as f64 + 0.5, 0.5],
            anchor: [0, y, 0],
            rotation: [0.; 2],
            details: BTreeMap::from([("Item".into(), format!(r#"{{"id":"minecraft:{name}"}}"#))]),
        });
    }
    v.validate().unwrap();
    // no frame recipe in this fixture. only the drop has a fixed cost
    for layer in [None, Some(0), Some(1)] {
        let r = report(&v, &g, layer);
        let resources: BTreeMap<_, _> = r
            .resources
            .iter()
            .map(|row| (row.id.as_str(), row.total))
            .collect();
        let mut expected = BTreeMap::from([("item_frame", None)]);
        if layer != Some(1) {
            expected.insert("rabbit_foot", Some(1));
        }
        if layer != Some(0) {
            expected.insert("written_book", None);
        }
        assert_eq!(resources, expected);
    }
}

#[test]
fn supplies_sort_by_total_then_display_name_then_id_with_unknown_costs_last() {
    // one item has no recipe, and two translations in this registry share a label
    let v = volume(
        &[
            "water",
            "bubble_column",
            "water",
            "lava",
            "potatoes",
            "potatoes",
            "carrots",
            "carrots",
            "beetroots",
            "beetroots",
            "oak_slab type=double",
        ],
        11,
    );
    let list = report(&v, &game(), None);
    assert!(list.notices.is_empty());
    let items: Vec<_> = list
        .items
        .iter()
        .map(|row| (row.id.as_str(), row.name.as_str(), row.total))
        .collect();
    assert_eq!(
        items,
        [
            ("water", "Water source", 3),
            ("potato", "A tuber", 2),
            ("oak_slab", "Oak Slab", 2),
            ("beetroot_seeds", "Root", 2),
            ("carrot", "Root", 2),
            ("lava", "Lava source", 1),
        ]
    );
    let raw: Vec<_> = list
        .resources
        .iter()
        .map(|row| (row.id.as_str(), row.total))
        .collect();
    assert_eq!(
        raw,
        [
            ("water", Some(3)),
            ("potato", Some(2)),
            ("beetroot_seeds", Some(2)),
            ("carrot", Some(2)),
            ("lava", Some(1)),
            ("oak_slab", None),
        ]
    );
}

#[test]
fn sources_survival_unknown_and_cycling() {
    let g = game();
    let v = volume(
        &[
            "water level=0",
            "water level=4",
            "oak_slab waterlogged=true",
            "bedrock",
            "missing",
            "bedrock",
            "fire",
        ],
        7,
    );
    let r = report(&v, &g, None);
    assert_eq!(totals(&r), BTreeMap::from([("water", 2), ("oak_slab", 1)]));
    use NoticeKind::*;
    assert_eq!(
        r.notices
            .iter()
            .map(|n| (n.kind, n.key))
            .collect::<Vec<_>>(),
        [
            (Unknown, 4),
            (Survival, 3),
            (Survival, 6),
            (Flowing, 1),
            (Waterlogged, 2)
        ]
    );
    assert!(!r.notices[0].multiple);
    for (after, key) in [(3, 5), (5, 3)] {
        let r = materials::count(
            &v,
            &Selection::default(),
            &g,
            &Book::read(&g).defaults(),
            MaterialRequest {
                layer: None,
                after: Some(after),
            },
            || Ok(()),
        )
        .unwrap();
        assert!(r.notices[1].multiple);
        assert_eq!(r.notices[1].key, key);
    }
    assert!(
        materials::count(
            &v,
            &Selection::default(),
            &g,
            &Book::read(&g).defaults(),
            MaterialRequest {
                layer: Some(1),
                after: None
            },
            || Ok(())
        )
        .is_err()
    );
    assert!(
        materials::count(
            &v,
            &Selection::default(),
            &g,
            &Book::read(&g).defaults(),
            MaterialRequest::default(),
            || anyhow::bail!("cancelled")
        )
        .is_err()
    );
}

#[test]
fn aquatic_cells_hold_water_even_above_the_placement() {
    let g = game();
    let v = volume(
        &[
            "tall_seagrass half=lower",
            "tall_seagrass half=upper",
            "chorus_plant",
        ],
        1,
    );
    let r = report(&v, &g, None);
    assert_eq!(totals(&r), BTreeMap::from([("seagrass", 1), ("water", 2)]));
    assert_eq!(r.notices[0].kind, NoticeKind::Survival);
    assert_eq!(r.notices[0].key, 2);
    assert_eq!(
        totals(&report(&v, &g, Some(1))),
        BTreeMap::from([("water", 1)])
    );
}

#[test]
fn newer_placements_count_faces_segments_paired_blocks_and_wall_aliases() {
    let g = game();
    let v = volume(
        &[
            "wildflowers flower_amount=4",
            "leaf_litter segment_amount=3",
            "resin_clump east=true down=true west=true",
            "shelf_mushroom age=1",
            "copper_wall_torch",
            "poplar_wall_hanging_sign",
            "pale_oak_wall_sign",
            "potted_golden_dandelion",
            "red_concrete_slab type=double",
            "black_wool_slab type=double",
            "tall_dry_grass",
            "straw_bed part=foot facing=east",
            "straw_bed part=head facing=east",
        ],
        13,
    );
    let list = report(&v, &g, None);
    assert!(list.notices.is_empty());
    assert_eq!(
        totals(&list),
        BTreeMap::from([
            ("wildflowers", 4),
            ("leaf_litter", 3),
            ("resin_clump", 3),
            ("shelf_mushroom", 1),
            ("copper_torch", 1),
            ("poplar_hanging_sign", 1),
            ("pale_oak_sign", 1),
            ("flower_pot", 1),
            ("golden_dandelion", 1),
            ("red_concrete_slab", 2),
            ("black_wool_slab", 2),
            ("tall_dry_grass", 1),
            ("straw_bed", 1)
        ])
    );
    let moss = volume(
        &[
            "pale_moss_carpet bottom=true east=tall",
            "pale_moss_carpet bottom=false east=low",
        ],
        1,
    );
    let list = report(&moss, &g, None);
    assert_eq!(totals(&list), BTreeMap::from([("pale_moss_carpet", 1)]));
    assert!(list.notices.is_empty());
    let upper = report(&moss, &g, Some(1));
    assert!(upper.items.is_empty());
    assert_eq!(upper.notices[0].kind, NoticeKind::FromBelow);
    let split = report(
        &volume(&["pale_moss_carpet bottom=false east=low"], 1),
        &g,
        None,
    );
    assert_eq!(split.notices[0].kind, NoticeKind::Split);
    for id in ["test_block", "test_instance_block"] {
        let survival = report(&volume(&[id], 1), &g, None);
        assert!(survival.items.is_empty());
        assert_eq!(survival.notices[0].kind, NoticeKind::Survival);
    }
}

#[test]
fn counting_uniform_sections_checks_for_cancellation_in_batches() {
    let g = game();
    let graph = Book::read(&g).defaults();
    let scan = |depth: i32, cancel_at| {
        let bounds = Bounds::from_corners([0, 0], [0, depth - 1], 0, 15);
        let v = Volume {
            bounds,
            sections: vec![vec![1]; bounds.sections().volume() as usize],
            palette: vec![state("air"), state("stone")],
            decorations: vec![],
        };
        v.validate().unwrap();
        let mut calls = 0;
        let result = materials::count(
            &v,
            &Selection::default(),
            &g,
            &graph,
            MaterialRequest::default(),
            || {
                calls += 1;
                anyhow::ensure!(calls != cancel_at, "cancelled during scan");
                Ok(())
            },
        );
        (calls, result)
    };
    // both requests finish with the same single product. only the larger scan
    // needs extra cancellation checks, bounded by the number of sections
    let (short, small) = scan(16, 0);
    let (long, large) = scan(256, 0);
    assert_eq!(totals(&small.unwrap()), BTreeMap::from([("stone", 256)]));
    assert_eq!(totals(&large.unwrap()), BTreeMap::from([("stone", 4096)]));
    assert!(
        long > short && long <= short + 16,
        "{short} vs {long} checks"
    );

    let (calls, stopped) = scan(256, 2);
    assert_eq!(calls, 2);
    let Err(error) = stopped else {
        panic!("returned a partial count")
    };
    assert_eq!(error.to_string(), "cancelled during scan");
}

#[test]
fn invalid_properties_and_foreign_ids_keep_their_own_warning_positions() {
    let v = volume(
        &[
            "candle candles=0",
            "snow layers=9",
            "water level=16",
            "lava level=bad",
            "example:stone",
            "stone",
        ],
        6,
    );
    let r = report(&v, &game(), None);
    assert_eq!(totals(&r), BTreeMap::from([("stone", 1)]));
    assert_eq!(r.notices.len(), 5);
    let warnings = r
        .notices
        .iter()
        .map(|n| {
            assert_eq!(n.kind, NoticeKind::Unknown);
            assert!(!n.multiple);
            (n.key, n.id.as_str())
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        warnings,
        BTreeMap::from([
            (0, "candle"),
            (1, "snow"),
            (2, "water"),
            (3, "lava"),
            (4, "example:stone")
        ])
    );
}

#[test]
fn damaged_frame_contents_leave_the_frame_and_a_warning() {
    let mut v = volume(&["air", "air"], 2);
    for (x, detail) in [(0, "{"), (1, r#"{"Count":1}"#)] {
        v.decorations.push(Decoration {
            id: x.to_string(),
            kind: "minecraft:item_frame".into(),
            position: [x as f64, 0., 0.],
            anchor: [x, 0, 0],
            rotation: [0.; 2],
            details: BTreeMap::from([("Item".into(), detail.into())]),
        });
    }
    v.validate().unwrap();
    let r = report(&v, &game(), None);
    assert_eq!(totals(&r), BTreeMap::from([("item_frame", 2)]));
    let [warning] = r.notices.as_slice() else {
        panic!("expected one grouped warning")
    };
    assert_eq!(
        (
            warning.kind,
            warning.id.as_str(),
            warning.key,
            warning.multiple
        ),
        (NoticeKind::Unknown, "item_frame", 2, true)
    );
}
