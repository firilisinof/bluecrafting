# Import a Java world

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Extraction](extraction.md)

The importer opens a local vanilla Java Edition save and helps the player find a build without knowing its coordinates. It supplies map tiles and exact block data for a selected volume. It never changes the save.

## Inputs

- Accept a save folder or a ZIP containing one, including an enclosing download directory. Locate `level.dat` and the [Overworld regions](#save-layouts) for that release. If multiple worlds match, identify them and let the player choose.
- Read the world name, spawn and data version. Start with the Overworld. Check each encountered chunk's version as well. Report unsupported versions without upgrading the world.
- Treat a user-selected Minecraft client JAR as a separate setup input. Read the matching vanilla block definitions, models, textures and recipes as data. Cache them locally for [rendering](rendering.md) and [materials](materials.md). Report missing or mismatched assets. Never execute archive contents. Ask for the exact release file, for example `1.21.1.jar`. Check the embedded release ID and data version in `version.json` before storing a cache. A filename alone cannot identify a release.
- Keep reads within the chosen source. Reject unsafe paths, escaping links and malformed archives. Bound decompression, temporary storage and memory use. Clean up temporary files on cancellation or failure. Never send the world or JAR to a remote service.

## Supported Java releases

The [D18](../decisions/README.md#d18-support-java-versions-after-121) target is the exact set below. No stable release since 1.21 is omitted as of 2026-12-28. Older worlds, snapshots, pre-releases, release candidates and unlisted future versions have no verified reader and game data pair. Identify them by release name when present and by data version. Never assume a number between two rows is compatible.

The [official manifest](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json) supplies the releases. Each row links to Mojang’s notes. Data versions match the [protocol index](https://github.com/PrismarineJS/minecraft-data/blob/master/data/pc/common/protocolVersions.json) and the [versioned registry reports](https://github.com/misode/mcmeta/tree/summary). Counts are distinct vanilla IDs, including experimental registrations. Model counts give block and item JSON files separately. The two frame definitions sit outside the block registry. Recipe counts include dynamic and non-building recipes in the base pack. The bundled [Winter Drop recipes](materials.md#choosing-a-conversion) are additional in 1.21.2 and 1.21.3. Each row inherits the preceding folder, chunk and resource formats except where noted. Equal ID sets still require the matching client.

| Java | Data | Blocks | Items | Models, block / item | Recipes | Import changes |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| [1.21](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21) | 3953 | 1060 | 1333 | 2137 / 1754 | 1290 | Root regions. Section palettes, packed indices and separate entities. Object ingredients. |
| [1.21.1](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-1) | 3955 | 1060 | 1333 | 2137 / 1754 | 1290 | Same layout and ID sets. |
| [1.21.2](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-2) | 4080 | 1084 | 1375 | 2192 / 1833 | 1337 | Pale oak and creaking hearts registered for experiments. Bundles. Emissive model layers. Item and tag strings, transmutation. |
| [1.21.3](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-3) | 4082 | 1084 | 1375 | 2192 / 1833 | 1337 | Same layout and ID sets. |
| [1.21.4](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-4) | 4189 | 1095 | 1385 | 2213 / 1076 | 1370 | Pale garden, resin bricks and eyeblossoms. Heart states change. Item definitions move to `items/` and reference models. |
| [1.21.5](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-5) | 4325 | 1104 | 1396 | 2237 / 1165 | 1373 | Native text, hanging anchors and equipment change. New plants, eggs and test blocks. New heart states and flower recipes. |
| [1.21.6](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-6) | 4435 | 1105 | 1415 | 2242 / 1183 | 1407 | Dried ghast, harnesses and dyes. Model elements allow angles between steps of 22.5 degrees. |
| [1.21.7](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-7) | 4438 | 1105 | 1416 | 2242 / 1184 | 1407 | New painting and music disc. Same chunk and recipe formats. |
| [1.21.8](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-8) | 4440 | 1105 | 1416 | 2242 / 1184 | 1407 | Same layout and ID sets. |
| [1.21.9](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-9) | 4554 | 1166 | 1488 | 2390 / 1258 | 1461 | Spawn includes a dimension. Copper variants, shelves and tools. Chain becomes iron chain. Copper trapdoor yield changes. |
| [1.21.10](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-10) | 4556 | 1166 | 1488 | 2390 / 1258 | 1461 | Same layout and ID sets. |
| [1.21.11](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-11) | 4671 | 1166 | 1505 | 2390 / 1283 | 1470 | Spears and riding equipment. Item atlas split, Z variants and multi-axis model rotations. |
| [26.1](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-1) | 4786 | 1168 | 1506 | 2392 / 1284 | 1515 | Dimension folders. Sign and banner defaults change. Golden dandelion, split wall models, short recipe results and new stonecutting paths. |
| [26.1.1](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-1-1) | 4788 | 1168 | 1506 | 2392 / 1284 | 1515 | Same layout and ID sets. |
| [26.1.2](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-1-2) | 4790 | 1168 | 1506 | 2392 / 1284 | 1515 | Same layout and ID sets. |
| [26.2](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-2) | 4903 | 1196 | 1537 | 2657 / 1271 | 1585 | Sulfur and cinnabar masonry. Beds lose block entities. Beds and signs use block models and textures. |
| [26.3](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-3) | 5023 | 1286 | 1658 | 2883 / 1309 | 2042 | Block state keys and pot sherds change. Poplar, colored slabs and stairs. Model shading changes. Brewing gains recipe files. |
| [26.4](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-4) | 5136 | 1311 | 1686 | 2953 / 1314 | 2107 | Chunk status changes from `Status` to `status`. Ice, snow and calcite masonry. Jukebox gains playlist mode. New icicle models, removed `cube_top`. New freezing recipes. |
| [26.4.1](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-4-1) | 5141 | 1311 | 1686 | 2953 / 1314 | 2107 | Same layout and ID sets. |

### Save layouts

- Keep `level.dat` at the save root. Through 1.21.8 use `SpawnX`, `SpawnY` and `SpawnZ`. Read `spawn.pos` and its dimension for newer saves. The map shows only the Overworld. If spawn is elsewhere, center on the Overworld origin and offer Origin in place of Spawn.
- Through 1.21.11 look in `region/` and `entities/` at the root. From 26.1 resolve both under `dimensions/minecraft/overworld/`, including external chunks. Ignore other dimensions, player files and unrelated data.
- Decode each terrain and entity chunk by its own `DataVersion`. Upgraded worlds may contain older supported chunks. Translate old chain IDs, creaking heart states and jukebox properties in memory for the target release. Refuse unrecognized or newer chunks with their coordinates and version. A chunk from before 1.21 gets a suggestion to optimize a copy in Minecraft. Keep the rest of the map usable and refuse any crop through an incompatible chunk. Do not edit the source.
- From 1.21.5, sign components are native NBT, hanging entities use `block_pos`, and stands use named slots in `equipment`. From 26.3 accept `id` and `properties` alongside the earlier `Name` and `Properties` state fields. Read pots in back, left, right, front order from the four named item stacks, using brick for an absent face.
- A 26.3 or later palette can store any block in its default state as a [bare ID](https://github.com/MEMOxiiii/bridger/blob/master/docs/formats/anvil.md), including an ID wrapped under an empty key in a mixed list. [Restore the properties](../../crates/minecraft/src/chunk/defaults.rs) for that chunk’s release before translating it to the world version. An oak log defaults to a vertical axis. A jukebox gains `playlist_mode` only from 26.4. Keep explicit state properties intact.
- Use `Status` through 26.3 and `status` from 26.4. Keep chunks whose status is short of `full` separate from generated ones.
- Keep the 64-level nesting limit for general NBT. When deeply nested sign lines exceed it, read only the visible text, translation and ordered extras with an explicit stack. Bound that stack to 256 frames, each line to 8,192 encoded bytes and each side to four lines. Drop click commands. Preserve ordinary sign components as before.

## Decode on the backend

1. Index region files and available chunks before decoding terrain. Use [fastanvil’s region reader](https://docs.rs/fastanvil/latest/fastanvil/struct.Region.html) and [fastnbt](https://docs.rs/fastnbt/latest/fastnbt/) with a version-specific Rust schema. The [generic JavaChunk type](https://docs.rs/fastanvil/latest/fastanvil/) omits data needed here.
2. Adapt Deepslate’s [block state representation](https://github.com/misode/deepslate/blob/main/src/core/BlockState.ts) and lazy chunk access in Rust. Preserve the [MIT notice](https://github.com/misode/deepslate/blob/main/LICENSE) with adapted code. Decode [section palettes and block entities](https://www.minecraft.net/en-us/article/caves---cliffs--part-ii-out-today-java) from terrain chunks. Preserve the namespaced ID and all properties, including facing, shape, half and waterlogging. Handle a single palette entry without packed indices.
3. Preserve sign text, banner patterns and the four [decorated pot](https://minecraft.wiki/w/Decorated_Pot) sherd IDs in back, left, right and front order. Read paintings, item frames and armor stands from [separate entity regions](https://www.minecraft.net/en-us/article/minecraft-snapshot-20w45a). Preserve their visual details and placement. Omit container inventories, mobs and player data. Treat commands as inert.
4. Use signed block coordinates throughout. X and Z span the map. Y is elevation. Use floor division and Euclidean remainders. Block X = -1 belongs to chunk -1, region -1, local chunk 31 and local block 15.

## Explore and select

Use [Open a world](user-interface.md#library-and-extractor-layout) from first launch or the library. Show progress and let Cancel return to the previous screen. Start near spawn with a full-window top-down map. Support pan, zoom and jumping to signed X and Z. Load visible tiles progressively. The map uses one approximate color per surface block and shading for elevation. Distinguish materials such as weathered copper and brick before the player chooses a client JAR. The 3D preview uses the local textures. Distinguish ungenerated areas from unreadable chunks. For a failed read, show the region, chunk coordinates and reason and offer to choose another world. Never substitute air or publish a complete blueprint across unresolved gaps.

Outlining a footprint fills the editable Bottom and Top fields with [suggested inclusive heights](extraction.md#propose-heights). Continue opens [extraction](extraction.md) with the full enclosing volume, including positions outside an irregular outline for later adjustments. Persist the accepted crop via the [blueprint format](blueprint-format.md).

## Verification cases

- Compare a scratch folder and its nested ZIP. Check matching spawn, visible extent, negative elevations, stair properties and decorations across region boundaries. Confirm unchanged source bytes.
- Exercise missing metadata, truncated chunks, unsupported compression, cancellation and invalid paths. Require a clear diagnosis and no partial library entry.
- Locate the academy in [Ryuunin’s world](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/) using only the map. Record the actual version and bounds during testing. Keep the world private and outside Git.
