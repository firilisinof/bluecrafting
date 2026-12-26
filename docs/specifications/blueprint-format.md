# Blueprint format and placement

[Architecture](../architecture.md) · [Extraction](extraction.md) · [Materials](materials.md) · [Roadmap](../roadmap.md)

The durable unit is one extracted structure. Its saved volume includes excluded terrain so a later edit can recover a basement, courtyard or foundation. It must reopen from the local library without access to the original world. Runtime assets can come from the local game data cache.

## Information to preserve

| Record | Required meaning |
| --- | --- |
| Identity and version | Stable structure ID, name, format version, original game data version and source metadata sufficient to explain the import |
| Source volume | Signed origin, dimensions and the exact block state at each position inside the crop, including air |
| Palette | Namespaced block ID and complete state properties, including orientation, shape, half and waterlogging |
| Decorations | Block-linked sign and banner details, plus stable identities, placement and appearance for supported decorative entities |
| Extraction | Original working selection, heuristic class per assessed position and explicit include or exclude edits |
| Substructures | Stable ID, user-defined name and selected positions and decorations in parent coordinates |
| Placement | Chosen anchor, destination and rotation, independent of the source data |

Preserve the original positions even when an edit removes a block from the guide. Never persist player data, container contents, executable commands or a required absolute source path. Unknown block IDs retain their identity and properties for inspection. Report unavailable content explicitly.

## Selection semantics

Bounds describe the saved crop. The active build can be smaller. Show both the crop size during editing and the selected structure's occupied dimensions in the viewer. Include gaps between occupied extremes. An empty selection has no occupied bounds.

- A manual decision takes precedence over the detector. Outside the rough footprint, positions start excluded and remain recoverable within the crop.
- With no part filter, use all included positions. With named parts active, intersect the included set with their union. Resolve shared decorations by identity. Parts keep the parent's coordinate system.
- Proposed edit behavior keeps part membership while a block is excluded from the parent. Restoring the parent block restores it to those parts. Removing a part never deletes source blocks.
- A single-layer material request further restricts the scope, with [multipart placement rules](materials.md). Hiding a layer for inspection leaves the full selection intact.

## Coordinate contract

The source uses X increasing east, Z increasing south and Y increasing up. A player selects inclusive block endpoints in either order. Normalize the smaller coordinate on each axis as the origin. A span from -2 to 2 has five cells. The proposed internal range uses the minimum inclusive and maximum plus one exclusive.

Store block positions relative to the crop origin. Restore source positions by adding the origin. A part never resets that origin. Count the bottom layer as layer 1 in the proposed interface and show its actual Y. Keep empty intermediate layers so the height stays accurate.

For a selected source anchor A, destination D and source block P, display the destination block as `D + rotate(P - A)`. Rotation is clockwise looking down from above with north at the top.

| Rotation | Horizontal offset from (x, z) |
| --- | --- |
| 0° | (x, z) |
| 90° | (-z, x) |
| 180° | (-x, -z) |
| 270° | (z, -x) |

Vertical offsets stay unchanged. Rotate facing, axes, connections and decorative orientation with the block. Moving the camera must never rotate the blueprint. Apply placement to inspection, measurements and all selected parts consistently.

**Example.** For A = (-2, 64, 5), D = (120, 64, -340) and P = (-1, 66, 8), a 90° turn maps P to (117, 66, -339). A north-facing stair points east. The anchor remains at D. Four turns restore every original offset and orientation.

## Persistence proposal for M05

Use a versioned header and compressed sections with palette indices. Store membership separately from geometry. Keep thumbnails, meshes, map tiles and calculated totals disposable. Use SQLite for listing and finding entries. Agree on the exact binary encoding, compression and limits after the import and rendering probes.

Write a new file revision, validate it, then commit its reference in SQLite. Keep the previous revision readable until that commit succeeds. Treat an unsupported format version or failed integrity check as a recoverable load error. Never replace the last good copy with a partial decode.

**Round-trip checks.** Save a crop crossing zero with an excluded basement, overlapping parts, a directional block and an item frame. Remove access to the source. Reopen, restore the basement and compare states, memberships, item counts and coordinates. Repeat with a truncated copy and an unknown format version. Confirm the original saved revision still loads.
