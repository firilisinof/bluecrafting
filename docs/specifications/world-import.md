# Import a Java world

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Extraction](extraction.md)

The importer opens a local vanilla Java Edition 1.21 save and helps the player find a build without knowing its coordinates. It supplies map tiles and exact block data for a selected volume. It never changes the save.

## Inputs

- Accept a save folder or a ZIP containing one, including an enclosing download directory. Locate `level.dat` and its sibling `region/` directory. If multiple worlds match, identify them and let the player choose.
- Read the world name, spawn and data version. Start with the Overworld. Check each encountered chunk's version as well. Report unsupported versions without upgrading the world. Support for 26.1 and later is deferred.
- Treat a user-selected Minecraft client JAR as a separate setup input. Read the matching vanilla block definitions, models, textures and recipes as data. Cache them locally for [rendering](rendering.md) and [materials](materials.md). Report missing or mismatched assets. Never execute archive contents.
- Keep reads within the chosen source. Reject unsafe paths, escaping links and malformed archives. Bound decompression, temporary storage and memory use. Clean up temporary files on cancellation or failure. Never send the world or JAR to a remote service.

## Decode on the backend

1. Index region files and available chunks before decoding terrain. Use [fastanvil’s region reader](https://docs.rs/fastanvil/latest/fastanvil/struct.Region.html) and [fastnbt](https://docs.rs/fastnbt/latest/fastnbt/) with a version-specific Rust schema. The [generic JavaChunk type](https://docs.rs/fastanvil/latest/fastanvil/) omits data needed here.
2. Adapt Deepslate’s [block state representation](https://github.com/misode/deepslate/blob/main/src/core/BlockState.ts) and lazy chunk access in Rust. Preserve the [MIT notice](https://github.com/misode/deepslate/blob/main/LICENSE) with adapted code. Decode [section palettes and block entities](https://www.minecraft.net/en-us/article/caves---cliffs--part-ii-out-today-java) from terrain chunks. Preserve the namespaced ID and all properties, including facing, shape, half and waterlogging. Handle a single palette entry without packed indices.
3. Preserve sign text, banner patterns and the four [decorated pot](https://minecraft.wiki/w/Decorated_Pot) sherd IDs in back, left, right and front order. Read paintings, item frames and armor stands from [separate entity regions](https://www.minecraft.net/en-us/article/minecraft-snapshot-20w45a). Preserve their visual details and placement. Omit container inventories, mobs and player data. Treat commands as inert.
4. Use signed block coordinates throughout. X and Z span the map. Y is elevation. Use floor division and Euclidean remainders. Block X = -1 belongs to chunk -1, region -1, local chunk 31 and local block 15.

## Explore and select

Use [Open a world](user-interface.md#library-and-extractor-layout) from first launch or the library. Show progress and let Cancel return to the previous screen. Start near spawn with a full-window top-down map. Support pan, zoom and jumping to signed X and Z. Load visible tiles progressively. The map uses one approximate color per surface block and shading for elevation. Distinguish materials such as weathered copper and brick before the player chooses a client JAR. The 3D preview uses the local textures. Distinguish ungenerated areas from unreadable chunks. For a failed read, show the region, chunk coordinates and reason and offer to choose another world. Never substitute air or publish a complete blueprint across unresolved gaps.

Outlining a footprint reveals Bottom and Top fields for inclusive heights. Continue opens [extraction](extraction.md) with the full enclosing volume, including positions outside an irregular outline for later adjustments. Persist the accepted crop via the [blueprint format](blueprint-format.md).

## Verification cases

- Compare a scratch folder and its nested ZIP. Check matching spawn, visible extent, negative elevations, stair properties and decorations across region boundaries. Confirm unchanged source bytes.
- Exercise missing metadata, truncated chunks, unsupported compression, cancellation and invalid paths. Require a clear diagnosis and no partial library entry.
- Locate the academy in [Ryuunin’s world](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/) using only the map. Record the actual version and bounds during testing. Keep the world private and outside Git.
