# Extract a structure

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [World import](world-import.md)

The player locates the build, reviews a suggested selection in 3D and corrects it.

## Review a crop

1. Retain the full rectangular volume enclosing the footprint and height range. Use inclusive block endpoints in the editor. Keep the source blocks immutable.
2. Start with the player’s rough selection. Apply suggestions only within it. Retain the rest of the crop for explicit additions. Run terrain detection on the backend with progress and cancellation. Keep manual selection usable when detection fails or the player skips it.
3. Preview the result in the [renderer](rendering.md). In the [extractor](user-interface.md#library-and-extractor-layout), Terrain reveals excluded blocks with dimmed original textures and spaced red pencil strokes for comparison. Support cross sections. A visibility toggle never changes membership or material counts.
4. Record manual inclusion and exclusion separately. An explicit decision wins over a later detection pass. Clearing it restores the underlying suggestion. Canceling a pass leaves the previous selection intact.
5. Disable Save when the selection is empty. Saving the [complete crop and decisions](blueprint-format.md) opens the viewer. Edit from the library reopens the extractor so the player can recover a basement after deleting the download. Expanding beyond the saved bounds requires the source again.

| Suggested class | Initial membership | Review behavior |
| --- | --- | --- |
| Construction | Include | Show normally |
| Terrain | Exclude | Allow inspection and recovery |
| Uncertain | Include | Mark with a hatched outline for review |

### Candidate heuristic to test

Estimate ground elevation per column from common terrain materials and nearby heights. Look for continuity with surrounding ground and evidence of built surfaces. Treat conflicting signals as uncertain. A stone foundation can touch a cliff. A courtyard can contain grass and trees. A material blacklist would discard both.

[CraftAssist’s ground estimator](https://github.com/facebookresearch/craftassist/blob/master/python/craftassist/heuristic_perception.py#L310-L329) documents failure cases involving buried objects. Test against hand-labeled samples before choosing thresholds. Measure both missing construction and unwanted terrain. Prioritize retaining construction.

## Selection tools

Support boxes, polygon footprints, adjustable height limits, material filters, a correction brush, and a magic wand. Let players add or subtract selections and undo or redo edits. The browser previews changes immediately. Apply a brush stroke or wand operation as one undoable edit.

The wand starts at a clicked block. Support directional constraints and a block limit. Constrain traversal to the working bounds, preview the result and indicate when it hits the limit. Start with face adjacency as a proposed default. [Axiom’s Magic Select](https://axiomdocs.moulberry.com/tools/selection/magicselect.html) illustrates connected selection.

| Wand mode | Match |
| --- | --- |
| Same material | Same block ID across orientations and other states |
| Same state | Same ID and every property |
| Material family | Related blocks such as stone bricks, stairs, slabs and walls |
| Any solid block | Connected solid blocks across materials |

## Named parts

Deferred by [D13](../decisions/README.md#d13-defer-named-parts). A player who wants a smaller build extracts it separately.

## Verification cases

- Join a stone foundation to a cliff. Check bounded wand traversal, rerun detection after manual corrections, undo and redo, then reopen without the world.
- Verify that same-state selection separates opposite stair facings while same-material selection joins them.
- Review the academy’s cliff, courtyard and underground boundaries where present. Compare against a hand-selected sample. Record disagreements and corrections without committing world data.
