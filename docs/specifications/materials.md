# Survival materials

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Blueprint format](blueprint-format.md)

Answer two questions separately. What should the player bring to the build? What must they gather and craft to produce those items? The backend computes both from the current confirmed selection and the local game data for the exact Java version of that build. The selection can be an unsaved crop or a saved structure. Never infer quantities from visible surfaces.

## Building materials

The [Materials panel](user-interface.md#viewer-layout) starts closed and opens from the left. Blocks and Raw resources share the same scope, either the whole build or the current layer. Use included block coordinates and distinct decorative entity identities. Count each position and decoration once. Include hidden interior blocks. Excluded terrain, inventory contents and transient previews contribute nothing.

Keep occupied positions, placeable items and raw resources separate. Group items by what the player must carry. Use the item name for supplies, even when it shares an ID with a block. For example, inspect Wheat Crops, plant Wheat Seeds and gather nine Wheat for one Hay Bale. Two stairs with different orientations use the same item. Preserve their orientations for [rendering](rendering.md). Show a small 3D block icon, the name and one total for each item, without a stack breakdown or a summary count, as recorded in [D14](../decisions/README.md#d14-show-only-what-the-player-needs-in-the-viewer).

### Counting rules

Resolve multipart objects in the full extraction before filtering by layer. The [Litematica counting rules](https://github.com/sakura-ryoko/litematica/blob/ea362150b4962d87e55483bfb634e7bccc79bbc4/src/main/java/fi/dy/masa/litematica/materials/MaterialCache.java#L468-L529) illustrate the distinction.

- Attribute one door to its lower half and one bed to its foot. Show both parts. On the upper door layer, reference the placement below. Warn when a crop splits an object.
- Charge two slabs for a double slab and the actual count for stacked candles. Count an item frame separately from its displayed item.
- Identify fluid sources, flowing cells and waterlogged blocks separately. Show source placements without guessing how many reusable buckets the player owns.
- Report unknown mappings, missing chunks and items unavailable in survival. Keep positions for diagnostics and identify affected blocks visually without displaying coordinates in the viewer. Mark affected totals incomplete. Never substitute air, a generic block or a zero cost.

#### Placement details for Java 1.21

These rules also apply to later releases.

| Source | Count |
| --- | --- |
| Doors, beds, large flowers, tall grass, tall seagrass, large fern, pitcher plant, mature pitcher crop and small dripleaf | Charge the base or foot. Check that the selected companion matches even across a section seam. Count a lone half once as an estimate and mark it incomplete. |
| Extended piston | Charge the piston, including its matching head. Flag a split pair. |
| Snow, candles, sea pickles, turtle eggs and pink petals | Use layers, candles, pickles, eggs or flower amount. |
| Vines, glow lichen and sculk veins | One per attached face, with a minimum of one. |
| Potted plant, candle cake or filled cauldron | Count both constituents. Use a single filling for each cauldron. |
| Wall torch, sign, hanging sign, banner, head, skull or coral fan | Use the corresponding carried item. Attached text and patterns do not add another sign or banner. |
| Redstone wire, tripwire, crops, stems, cocoa, berry bushes, kelp and trailing vines | Map to dust, string or the corresponding seeds, produce or plant. |
| Dirt path and farmland | Bring dirt and shape it in place. |
| Water and lava | Count source placements, including a water source for each waterlogged block, kelp or seagrass cell. Report flowing cells separately. |
| Painting, frame or armor stand | One per included entity. Also count each displayed item or occupied equipment slot once. Omit container contents. |
| No matching item or no direct survival placement | Keep separate mapping and survival notices. Give each a location in the original selection. Reject an unreadable or ungenerated chunk before offering any quantities. |

Count the finished item for decorated blocks. This list covers the placed banner and displayed equipment. It does not estimate cosmetic dyes, banner patterns, pottery sherds, armor trims, wear or custom text. Preserve those supported details in the volume.

#### Changes after Java 1.21

Count Wildflowers by `flower_amount`, Leaf Litter by `segment_amount` and Resin Clumps by attached face. Tall Dry Grass occupies one cell. A Pale Moss Carpet can extend up the wall into the cell above its base. Count it once at the floor, with a split warning for an isolated upper part. Straw Beds follow the ordinary two-part bed rule. Wall torches and signs use their standing item. Test blocks and test instance blocks have no survival placement.

## Raw materials

Show one list of resources to gather, each with a 3D icon, a name and a total. Calculate with default recipes. Do not show recipes, steps, leftovers or fuel labels, as recorded in [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes). Show `?` in place of the total for an item without a known recipe. Sort both lists by descending total. Break ties by name and then item ID. Unknown amounts come last.

### Calculation policy

1. Start with no stock. Plan the selected scope together so shared ingredient demand consumes existing surplus before another batch runs.
2. Round production up to whole batches. When an item has several recipes, prefer the crafting table over the stonecutter. Use the furnace where an item needs smelting.
3. Smelt with coal, one per eight items. Combine all smelting in the scope before rounding up. List coal as a resource like any other.
4. Stop at known base resources. Detect cycles such as iron ingots converting to blocks and back. Flag items without a known recipe instead of recursing indefinitely.
5. Recompute when the selection or layer changes. The whole build can cost less than the sum of independent layer plans due to rounding.

### Choosing a conversion

Java 1.21.2 and 1.21.3 kept pale oak and moss recipes in the bundled [Winter Drop experiment](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-2). Read the matching recipes and item tags from that pack when present, preserving any base recipe. Plan these materials only when demanded. For those two versions gather [Creaking Hearts with Silk Touch](https://minecraft.wiki/w/Java_Edition_24w40a). From [1.21.4](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-4), use the ordinary recipes, including the resin recipe for the heart.

The local recipe files contain no popularity data. These are fixed planning assumptions under [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes). The player does not need to choose them.

- Stop at [gathered items](../../crates/materials/src/recipe/gather.txt), plus coral, pottery sherd and template families. These include mined andesite, diorite, granite, quartz, redstone and coal, harvested wheat, white wool, leather and honey bottles. Gather the template for each smithing operation. Duplication would assume an existing template. Include source fluids and filled buckets as requested by the placement count.
- Use the crafting table before the furnace, smithing table and stonecutter. Prefer a recipe whose ID matches the output. For iron, copper and gold ingots smelt the raw metal. Smelt kelp for dried kelp. Craft nuggets from ingots. Never use a smoker, blast furnace, campfire or salvaged equipment in place of the furnace.
- For sugar use sugar cane, for red dye a poppy and for light gray dye an oxeye daisy. For other ties choose the first recipe ID alphabetically. This picks moss blocks for mossy stone, oak planks for ordinary sticks through the two-plank recipe, and the matching wool for beds and carpets.
- For interchangeable slots choose oak logs, planks or slabs, white wool, coal, sand, cobblestone, soul sand and unstripped logs or stems of the required wood. Choose a plain block for bamboo, quartz, purpur, sandstone, red sandstone and copper alternatives. Break any remaining tie by item ID. The [preference order](../../crates/materials/src/recipe/defaults.rs) is independent of archive and tag order. For example, a chiseled sandstone input would lead from a slab back to itself.
- Treat [hardening concrete powder](https://www.minecraft.net/en-us/article/concrete-powder), [stripping logs](https://www.minecraft.net/en-us/article/java-devs-talk-update-aquatic), stems and [bamboo blocks](https://www.minecraft.net/en-us/article/trails-tales-update-out-today-java), [carving pumpkins](https://www.minecraft.net/en-us/article/update-aquatic-out-java) and [oxidizing copper](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21) blocks, doors and trapdoors as one-for-one changes in the world. Exclude reusable tools, the water used for hardening and waiting time.
- Two special handlers have a fixed default here. Dye a [shulker box](https://www.minecraft.net/en-us/article/block-week--shulker-box) with one dye. Use four bricks for a [decorated pot](https://www.minecraft.net/en-us/article/decorated-pot) without pricing cosmetic sherds. Other dynamic or missing conversions and cycles are unknown unless the item is a gathering stop. This includes chipped and damaged anvils.

### Release differences

- Read both the original item and tag objects and [1.21.2 string ingredients](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-2). For a fixed box or bundle recolor, use the uncolored item and one dye. Follow [26.1 result forms](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-1), including counted furnace output. Leave variable map cloning, component transfers that change the product and [brewing](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-3) outside the fixed production plan.
- Add natural materials and drops only when their release introduces them. Use the Saddle recipe from [1.21.6](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-6) and the Name Tag recipe from 26.1. Use Resin Clumps as the gathering stop so the block and its recovery recipe cannot form a cycle.
- Apply the same one-for-one stripping rule to Pale Oak and Poplar. Allow copper chains, bars, lanterns, chests, lightning rods and statues to weather. Price each [Copper Golem Statue](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-9) as a copper block and a carved pumpkin. Allow the golem to oxidize and scrape it to the desired stage. Do not credit its bonus chest against another requested item.

## Verification cases

| Input | Expected result |
|---|---|
| One complete door and one double slab | Three occupied positions, one door and two slabs |
| A build with 70 stone bricks across two layers | 70 for the whole build, and each layer counted alone |
| Nine stone brick stairs | 20 stone, with two bricks and three stairs left over internally |
| Add two placed bricks to the previous case | Still 20 stone, zero spare bricks |

Check the last two cases against the 1.21 [brick](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone_bricks.json) and [stair](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone_brick_stairs.json) recipes. Five batches of four bricks supply three batches of four stairs at six bricks per batch. Expanding the [smelting step](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone.json) replaces 20 stone with 20 cobblestone plus fuel.

### Harbor Gate

Use the approved [Blocks](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=4-1038) rows in M04 and [Raw resources](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=36-3675) rows in M07. Each row is an independent request starting with no stock. The prototype puts coal last. In the app, coal follows the same quantity order as every other item. It comes second in the whole build.

| Scope | Blocks | Raw resources |
| --- | --- | --- |
| Layer 1 | 22 cobblestone, 8 oak planks | 22 cobblestone, 2 oak logs |
| Layer 2 | 22 stone bricks | 24 cobblestone, 3 coal |
| Layer 3 | 13 stone bricks, 9 glass | 16 cobblestone, 9 sand, 4 coal |
| Layer 4 | 13 stone bricks, 9 stone brick stairs | 32 cobblestone, 4 coal |
| Layer 5 | 22 stone bricks | 24 cobblestone, 3 coal |
| Layer 6 | 22 stone bricks, 8 stone brick slabs | 28 cobblestone, 4 coal |
| Whole build | 92 stone bricks, 22 cobblestone, 9 stone brick stairs, 9 glass, 8 oak planks, 8 stone brick slabs | 138 cobblestone, 16 coal, 9 sand, 2 oak logs |

The six layers contain 148 blocks. Separate gathering trips use 146 cobblestone and 18 coal in total. Planning the build together uses 116 stone for bricks, stairs and slabs, plus 22 cobblestone placed directly. Smelting the stone and 9 glass takes 16 coal. Keep this calculation in tests, outside the viewer.
