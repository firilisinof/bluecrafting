# Blueprint format

[Architecture](../architecture.md) · [Extraction](extraction.md) · [Materials](materials.md) · [Roadmap](../roadmap.md)

The durable unit is one extracted structure. Its saved volume includes excluded terrain so a later edit can recover a basement, courtyard or foundation. It must reopen from the local library without access to the original world. Runtime assets can come from the local game data cache.

## Information to preserve

| Record | Required meaning |
| --- | --- |
| Identity and version | Stable structure ID, name, format version, original game data version and source metadata sufficient to explain the import |
| Source volume | Signed origin, dimensions and the exact block state at each position inside the crop, including air |
| Palette | Namespaced block ID and complete state properties, including orientation, shape, half and waterlogging |
| Decorations | Block-linked sign, banner and decorated pot details, plus stable identities, placement and appearance for supported decorative entities |
| Extraction | Original working selection, heuristic class per assessed position and explicit include or exclude edits |

Preserve the original positions even when an edit removes a block from the guide. Never persist player data, container contents, executable commands or a required absolute source path. Unknown block IDs retain their identity and properties for inspection. Report unavailable content explicitly.

## Selection semantics

Bounds describe the saved crop. The active build can be smaller. Show the crop size during editing. On a [library card](user-interface.md#library-and-extractor-layout), show the included structure's occupied dimensions in X × Z × Y order. Compute each span as maximum minus minimum plus one, including internal gaps and ignoring excluded edges. Recompute on save. An empty selection has no occupied bounds and disables Save. Omit the size on a damaged card.

- A manual decision takes precedence over the detector. Outside the rough footprint, positions start excluded and remain recoverable within the crop.
- The active build uses all included positions. Named parts are deferred by [D13](../decisions/README.md#d13-defer-named-parts). Leave room for them in a later format version.
- A single-layer material request further restricts the scope, with [multipart placement rules](materials.md). Hiding a layer for inspection leaves the full selection intact.

## Coordinate contract

The source uses X increasing east, Z increasing south and Y increasing up. A player selects inclusive block endpoints in either order. Normalize the smaller coordinate on each axis as the origin. A span from -2 to 2 has five cells. The stored minimum and maximum are both inclusive.

Store block positions relative to the crop origin. Restore source positions by adding the origin. Count the first occupied elevation as layer 1 in the viewer. End at the highest included block or free decoration anchor. Keep empty intermediate layers so the height stays accurate. Material requests and cuts continue to use zero-based crop offsets. Editing still has access to every saved layer.

A build keeps its source position and orientation, as recorded in [D12](../decisions/README.md#d12-keep-the-original-position-and-orientation). Moving the camera must never rotate the blueprint. The viewer does not show coordinates.

## File format 1

Each save creates an immutable `.mcbp` file in the local `blueprints` directory. All fixed-width numbers use little-endian order. Both the file and the expanded payload are capped at 220 MiB.

| Bytes | Meaning |
| --- | --- |
| 0 to 3 | ASCII `MCBP` |
| 4 to 7 | Unsigned 32-bit file version, currently 1 |
| 8 to 11 | Unsigned 32-bit expanded payload length |
| 12 to 15 | CRC-32 of the remaining compressed bytes |
| 16 onward | One zlib stream with the following fields in order |

1. A 32-bit header length followed by up to 4,096 bytes of UTF-8 JSON. Fields are `id`, `name` at save time, `source` world label, `game_version` (the [Java data version](world-import.md#supported-java-releases) of the source world, 3953 for a build saved in 1.0) and `volume_bytes`.
2. The volume starts with a 32-bit length followed by up to 16 MiB of UTF-8 JSON for bounds, palette and decorations. Entry zero is air. World-aligned 16 × 16 × 16 sections follow in X-fastest, then Z, then Y order, clipped to the bounds. Each has a 16-bit count followed by that many 16-bit palette indices in the same axis order. A uniform section stores a single index.
3. One byte for each cell in crop order, then one per decoration in metadata order. The low two bits give the class (0 unassessed, 1 construction, 2 terrain, 3 uncertain). Bit 2 marks a cell outside the initial selection. Bit 3 forces exclusion, bit 4 inclusion. Setting both is invalid. The remaining bits must be zero. Attached details use the block's decision and leave their extra slot zero. Free decorations contribute their anchor to the occupied bounds.

Decode checks the version, lengths, checksums, game version, structure ID, bounds, sections, palette, decorations, decisions and included dimensions. The same crop limits apply on import and reopen, including 64 million positions, 4,096 chunks, 65,536 palette entries and 65,536 decorations. Corrupt and incompatible files report separate recoverable errors.

## Library publication

SQLite stores the stable ID, current name, edit token, revision, occupied size, whole-file CRC-32, update time and disposable thumbnail. Use the SQLite name for display so renaming never requires a volume rewrite. Keep the database and blueprint files together. Meshes, game assets, map tiles and calculated totals stay outside the file.

A save writes and syncs a temporary file, decodes it and compares the complete draft. It publishes the verified bytes under a fresh revision ID without overwriting an existing file. A single SQLite statement commits the reference in WAL mode with full synchronization. A stale token cannot replace a newer build. The previous revision can be removed only after commit. Interruption can leave unreferenced files. The library ignores them and reads only committed revisions.

**Round-trip checks.** Save a crop crossing zero with an excluded basement, a directional block and an item frame. Remove access to the source. Reopen, restore the basement and compare states, memberships, item counts and coordinates. Repeat with a truncated copy and an unknown format version. Confirm the original saved revision still loads.
