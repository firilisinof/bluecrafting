# Survival materials

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Blueprint format](blueprint-format.md)

Answer two questions separately. What should the player bring to the build? What must they gather and craft to produce those items? The backend computes both from the current confirmed selection and the local Java 1.21 game data. The selection can be an unsaved crop or a saved structure. Never infer quantities from visible surfaces.

## Building materials

Support the whole build and a single horizontal layer. Use the included block coordinates and distinct decorative entity identities. Count each position and decoration once. Include hidden interior blocks. Excluded terrain, inventory contents and transient previews contribute nothing.

Keep occupied positions, placeable items and raw resources separate. Group items by what the player must carry. Two stairs with different orientations use the same item. Preserve their orientations for [rendering](rendering.md). Show a small 3D block icon, the name and one total for each item, without a stack breakdown or a summary count, as recorded in [D14](../decisions/README.md#d14-show-only-what-the-player-needs-in-the-viewer).

### Proposed counting rules

Resolve multipart objects in the full extraction before filtering by layer. The [Litematica counting rules](https://github.com/sakura-ryoko/litematica/blob/ea362150b4962d87e55483bfb634e7bccc79bbc4/src/main/java/fi/dy/masa/litematica/materials/MaterialCache.java#L468-L529) illustrate the distinction.

- Attribute one door to its lower half and one bed to its foot. Show both parts. On the upper door layer, reference the placement below. Warn when a crop splits an object.
- Charge two slabs for a double slab and the actual count for stacked candles. Count an item frame separately from its displayed item.
- Identify fluid sources, flowing cells and waterlogged blocks separately. Show source placements without guessing how many reusable buckets the player owns.
- Report unknown mappings, missing chunks and items unavailable in survival with their locations. Mark affected totals incomplete. Never substitute air, a generic block or a zero cost.

## Raw materials and crafting breakdown

Show each crafted item with its ingredients, method and any surplus, in the order to make them. The [viewer prototype](user-interface.md#viewer-layout) proposes a flat list of steps instead of a tree. Keep batch counts available to the calculation and show fuel with the raw resources. Prefer efficient recipes by default. Let the player change methods, select interchangeable ingredients and stop expansion at a resource they gather directly. Show the chosen assumptions alongside totals.

### Proposed calculation policy

1. Start with no stock. Plan the selected scope together so shared ingredient demand consumes existing surplus before another batch runs.
2. Round production up to whole batches. When two recipes use the same raw input, prefer the one that consumes less for the requested quantity. Show alternatives when inputs differ.
3. Keep ingredient units separate from fuel. Show the fuel choice and account for its capacity.
4. Stop at explicit gathering choices and known base resources. Detect cycles such as iron ingots converting to blocks and back. Flag unresolved choices without recursing indefinitely.
5. Recompute when the selection or recipe settings change. The whole build can cost less than the sum of independent layer plans due to rounding.

## Verification cases

| Input | Expected result |
|---|---|
| One complete door and one double slab | Three occupied positions, one door and two slabs |
| A build with 70 stone bricks across two layers | 70 for the whole build, and each layer counted alone |
| Harbor Gate sample, all stonecutter | 127 cobblestone, 9 sand, 2 oak logs and 15 coal |
| Harbor Gate sample, stairs at a crafting table and other stone items at a stonecutter | 136 cobblestone, 9 sand, 2 oak logs, 16 coal and 3 spare stairs |
| Nine stone brick stairs, stonecutter | Nine stone, no surplus |
| Same demand, crafting table | 20 stone, two spare bricks and three spare stairs |
| Add two placed bricks to the crafting table case | Still 20 stone, zero spare bricks |

Check the last three cases against the 1.21 [stonecutter](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone_brick_stairs_from_stone_stonecutting.json), [brick](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone_bricks.json) and [stair](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone_brick_stairs.json) recipes. Five batches of four bricks supply three batches of four stairs at six bricks per batch. Expanding the [smelting step](https://raw.githubusercontent.com/misode/mcmeta/1.21-data/data/minecraft/recipe/stone.json) replaces 20 stone with 20 cobblestone plus fuel.
