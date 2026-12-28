# Extract a structure

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [World import](world-import.md)

The player locates the build, reviews a suggested selection in 3D and corrects it.

## Propose heights

On the map, suggest heights when the player completes a drag or pauses after a valid polygon. Sample only columns inside the footprint. A new outline cancels the last scan. Keep each typed height until the player clears the footprint, including after Back. A reply cannot insert text into a focused field. An unreadable or empty outline leaves the fields available for manual entry.

For each column record the highest surface with at least four continuous blocks of natural material beneath or including it. Use the 20th percentile of these elevations as ground. This leaves room for downhill entrances while ignoring isolated shafts. Follow connected construction downward from ground level or one above. Allow a one-block step and follow each adjoining floor sideways. Include the stone beneath basement walls.

Use the highest nonempty position or free decoration anchor as Top. With no supported ground, use the lowest occupied position as Bottom. For construction above a completely empty gap, start just above the gap. A steep cliff, a hidden room separated from the surface, and walls indistinguishable from rock can still need manual adjustment. The suggestion limits the crop. It makes no membership decisions.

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

### Review a section

The editor marks uncertain positions with short gold and dark strokes along the edges. Zoom in to review them. They fade at a distance so the original textures stay visible. An explicit Add or Remove resolves the mark. Revealed exclusions have long red strokes in the opposite direction. Inspect a position for its status. The viewer, thumbnails and item pictures omit these marks.

In View options choose a horizontal Y section or a vertical X or Z section. Start at the inspected block or the middle of the crop. Move with the slider, arrow keys or a signed world coordinate. Show below includes lower blocks under a Y section. Otherwise each section is one block thick with both sides exposed. Orbit, zoom and pick on the same canvas. The editor remembers the cut across Preview. A saved guide opens on the complete selection.

### Terrain detection

Detect terrain starts checked on the map. Uncheck it to start with the whole footprint. Skip stops the initial pass. Terrain options in the extractor lets the player rerun detection or clear suggestions while retaining the footprint and every manual decision. Each pass makes a separate proposal. A result from a canceled or superseded pass cannot replace the selection.

The native worker finds the depth of continuous natural material from the bottom of each column inside the footprint. A candidate for terrain needs at least two blocks of depth and two face neighbors with support up to the level below. It checks both horizontal axes across section boundaries. A level surface between walls, the top beneath or beside masonry, thin upright stone walls, their footings and positions between two built neighbors stay uncertain. So does a crop entirely filled by natural material. They remain in the build until the player decides. Manufactured blocks and free decorations count as construction. Attached details follow their block.

Above a gap, require a continuous mass at least four blocks deep with two horizontal neighbors and a path through such blocks to confirmed ground. Avoid thin walls and the area near and above nearby manufactured blocks. A second pass follows excluded supports to wildflowers, grasses, vertical trunks, natural leaves and cave growth. Keep planted areas near construction and leave water uncertain.

These are local estimates. A room made entirely of stone can blend into solid ground, and part of a hillside near a building can stay in the build. Include some space around the building, check the foundation and use Terrain to restore anything missed. Compare the [labeled samples](../milestones/archive/06-extraction.md#evidence) before changing thresholds.

[CraftAssist’s ground estimator](https://github.com/facebookresearch/craftassist/blob/master/python/craftassist/heuristic_perception.py#L310-L329) documents failure cases involving buried objects. Test against hand-labeled samples before choosing thresholds. Measure both missing construction and unwanted terrain. Prioritize retaining construction.

## Polygon footprints

On the map drag a rectangle or choose Polygon and click 3 to 256 corners. The last edge runs back to the first point. Continue accepts the outline. Reject crossing edges, repeated corners and a line with no area. Undo point removes the last corner. Switching to rectangle and back preserves an unfinished outline.

The outline passes through block centers. Include centers inside and on an edge. At four or more pixels per block, shade the actual excluded columns on the map. Retain the smallest enclosing rectangle over the complete height range. Its size determines crop limits. At a sharp corner, the detector can still use ground height in a neighboring column of the rectangle. Outside columns cannot suggest a floor or receive a class. Free decorations use their anchor column. Save the original footprint mask separately from suggestions and overrides. Explicit Add works on an excluded column. Clearing that addition restores the original boundary.

## Selection tools

Choose Wand, Brush or Box, followed by Add or Remove. A material filter in the active tool's options restricts all three tools to one block ID. Clear override in the same menu returns the targets to their current suggestions, including any exclusion outside the polygon. Use right-drag to orbit with a tool active. Shift-drag still pans. Press Escape to stop a stroke or cancel a preview.

The current section bounds the tools. Without a section they can reach the complete crop. Hidden exclusions do not participate. Turn on Terrain to reach them, or choose Add or Clear override. The preview outlines the visible perimeter of each matching group at every zoom level. During a Box drag the outline spans the two corners. Its count also includes matching blocks behind the surface. Apply commits the preview in one edit. Cancel has no effect on membership.

Brush follows the original visible surface until release. A fast drag samples intermediate pixels. Passing over the same block twice changes it only once. Box uses two picked corners, a drag between blocks or two signed X, Y, Z addresses. Include both endpoints, the interior and free decorations by anchor. Ignore air.

Wand starts at a clicked block and follows connected faces. Toggle any of the six directions. The default limit is 4,096 blocks, adjustable from 1 to 1,000,000. Stop at the first extra match and warn that more blocks match. Only a connected match within the current bounds can trigger the warning. [Axiom’s Magic Select](https://axiomdocs.moulberry.com/tools/selection/magicselect.html) illustrates connected selection.

| Wand mode | Match |
| --- | --- |
| Same material | Same block ID across orientations and other states |
| Same state | Same ID and every property |
| Material family | Related blocks such as stone bricks, stairs, slabs and walls |
| Any solid block | Connected solid blocks across materials |

Partial structural blocks and glass count as solid. Fluids, many plants and small attachments such as torches do not. Families are sets of related building materials. Some decorative or natural blocks only match their own ID.

A stroke or accepted preview is one undoable edit. Preserve the previous override for each affected position. Recompute membership from the current suggestion when restoring an unset override. Keep up to 256 operations or 32 MiB of change records, dropping the oldest whole operations first. Saving preserves decisions. History lasts for the editing session.

## Named parts

Deferred by [D13](../decisions/README.md#d13-defer-named-parts). A player who wants a smaller build extracts it separately.

## Verification cases

- Join a stone foundation to a cliff. Check bounded wand traversal, rerun detection after manual corrections, undo and redo, then reopen without the world.
- Verify that same-state selection separates opposite stair facings while same-material selection joins them.
- Review the academy’s cliff, courtyard and underground boundaries where present. Compare against a hand-selected sample. Record disagreements and corrections without committing world data.
