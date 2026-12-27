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

The source uses X increasing east, Z increasing south and Y increasing up. A player selects inclusive block endpoints in either order. Normalize the smaller coordinate on each axis as the origin. A span from -2 to 2 has five cells. The proposed internal range uses the minimum inclusive and maximum plus one exclusive.

Store block positions relative to the crop origin. Restore source positions by adding the origin. Count the bottom layer as layer 1 in the interface. Keep empty intermediate layers so the height stays accurate.

A build keeps its source position and orientation, as recorded in [D12](../decisions/README.md#d12-keep-the-original-position-and-orientation). Moving the camera must never rotate the blueprint. The viewer does not show coordinates.

## Persistence proposal for M05

Use a versioned header and compressed sections with palette indices. Store membership separately from geometry. Keep thumbnails, meshes, map tiles and calculated totals disposable. Use SQLite for listing and finding entries. Agree on the exact binary encoding, compression and limits after the import and rendering probes.

Write a new file revision, validate it, then commit its reference in SQLite. Keep the previous revision readable until that commit succeeds. Treat an unsupported format version or failed integrity check as a recoverable load error. Never replace the last good copy with a partial decode.

**Round-trip checks.** Save a crop crossing zero with an excluded basement, a directional block and an item frame. Remove access to the source. Reopen, restore the basement and compare states, memberships, item counts and coordinates. Repeat with a truncated copy and an unknown format version. Confirm the original saved revision still loads.
