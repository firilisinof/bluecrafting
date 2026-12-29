# Extract a structure

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [World import](world-import.md)

The player locates the build, reviews a suggested selection in 3D and corrects it.

## Propose heights

On the map, suggest heights when the player completes a rectangle or pauses after a valid polygon. Sample only columns inside the footprint. A new outline cancels the last scan. Keep each typed height across redraws and Back. Clearing one field restores its suggestion for the current outline. Clearing the footprint resets both fields. A reply can show a suggestion in an empty focused field as a placeholder. Continue uses that value without waiting for the field to lose focus. Typing replaces the suggestion. An unreadable or empty outline leaves the fields available for manual entry.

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

The [detector](../../crates/extraction/src/terrain.rs) uses connections across the entire footprint. It never uses an override as evidence about another block. The following steps produce one proposal.

1. Find natural material connected along the bottom to the edge of the footprint. A stone platform surrounded by air can sit on the lowest slice. Keep that platform. A completely solid crop of natural blocks also stays uncertain.
2. Follow the ground up and find narrow upright stone faces, floor spans between walls and shallow footings. Look for air or water openings in more than one direction beneath a stone deck up to four blocks thick. Keep the stone pier down to the bed beside those gaps when the pier and deck together are at least three blocks high. Protect enclosed soil, paths beside paving, thin walls and exposed masonry on a slope.
3. Identify continuous rock beside buried walls and below broad manufactured floors. Follow the hillside horizontally across one or two layers of earth above a ceiling, stopping at paths and walls. Across caves, follow connected rock at least four blocks thick with two horizontal neighbors. Stop near manufactured blocks.
4. Check water and lava one elevation at a time, starting at the top. Exclude a sheet spanning at least six blocks between opposite outline edges when at least four faces meet natural banks and they outnumber walls. Water can also touch just one edge if at least six cells meet at least four bank faces and banks outnumber walls by more than two to one. Count submerged vegetation as water. Follow a sheet down where it covers at least half the next pool and walls do not dominate. Keep enclosed pools, waterlogged blocks and unsupported falls.
5. Follow plants, trunks and leaves from excluded supports. Check detached groups by all six faces. With at least 64 placed blocks in the crop, remove clipped foliage and small pieces of path or soil up to 32 blocks. Keep isolated furnishings. An interior patch of loose stone or soil without paving can be at most eight blocks for this rule.
6. Where elevated stone joins a run of constructed material at the side or above, follow the connected stone near that structure and mark it as construction. Leave detached stone walkways uncertain. Free decorations count as construction. Attached details follow their block.

Treat ice, packed ice, brittle ice, blue ice and frosted ice as uncertain. Keep them in the selection for review. Ice next to a clipped group of leaves does not prove that the group is part of a building.

These are estimates. Check especially where a foundation meets similar natural rock or where a path continues outside the outline. Use Terrain and cross sections to inspect the result. Compare both misses and extras against the [labeled buildings](../milestones/10-selection.md#evidence) before changing the rules.

[CraftAssist’s ground estimator](https://github.com/facebookresearch/craftassist/blob/master/python/craftassist/heuristic_perception.py#L310-L329) documents failure cases involving buried objects. Test against hand-labeled samples before choosing thresholds. Measure both missing construction and unwanted terrain. Prioritize retaining construction.

## Polygon footprints

On the map drag a rectangle or choose Polygon and click 3 to 256 corners. The last edge runs back to the first point. Continue accepts the outline. Reject crossing edges, repeated corners and a line with no area. Undo point removes the last corner. Switching to rectangle and back preserves an unfinished outline.

The outline passes through block centers. Include centers inside and on an edge. At four or more pixels per block, shade the actual excluded columns on the map. Retain the smallest enclosing rectangle over the complete height range. Its size determines crop limits. At a sharp corner, the detector treats the boundary of the polygon as an edge of the ground. Outside columns cannot suggest a floor or receive a class. Free decorations use their anchor column. Save the original footprint mask separately from suggestions and overrides. Explicit Add works on an excluded column. Clearing that addition restores the original boundary.

## Selection tools

Choose Wand, Brush or Box, followed by Add or Remove. A material filter in the active tool's options restricts all three tools to one block ID. Clear override in the same menu returns the targets to their current suggestions, including any exclusion outside the polygon. Use right-drag to orbit with a tool active. Shift-drag still pans. Press Escape to stop a stroke or cancel a preview.

The current section bounds the tools. Without a section they can reach the complete crop. Hidden exclusions do not participate. Turn on Terrain to reach them, or choose Add or Clear override. The preview outlines the visible perimeter of each matching group at every zoom level. During a Box drag the outline spans the two corners. Its count also includes matching blocks behind the surface. Apply commits the preview in one edit. Cancel has no effect on membership.

Brush follows the original visible surface until release. A fast drag samples intermediate pixels. Passing over the same block twice changes it only once. Box uses two picked corners, a drag between blocks or two signed X, Y, Z addresses. Include both endpoints, the interior and free decorations by anchor. Ignore air.

Wand starts at a clicked block. Building part is the default. The other connected modes follow shared block faces. Toggle any of the six directions. The default limit is 4,096 blocks, adjustable from 1 to 1,000,000. Stop at the first extra match and warn that more blocks match. Only a connected match within the current bounds can trigger the warning. [Axiom’s Magic Select](https://axiomdocs.moulberry.com/tools/selection/magicselect.html) illustrates connected selection.

| Wand mode | Match |
| --- | --- |
| Building part | An exposed face, slope, pillar, spire or patch of ground, including changes in material |
| One block | Only the clicked block |
| Same material | Same block ID across orientations and other states |
| Same state | Same ID and every property |
| Material family | Related blocks such as stone bricks, stairs, slabs and walls |
| Any solid block | Connected solid blocks across materials |

Partial structural blocks and glass count as solid. Fluids, many plants and small attachments such as torches do not. Families are sets of related building materials. Some decorative or natural blocks only match their own ID.

The renderer returns the block and the side under the cursor in one read. Building part compares the exposed surfaces in an 11 by 11 window around the pick. Favor the clicked side when it has enough support. Count filled squares to distinguish a broad face from a ledge. A fence gate or open trapdoor in front of masonry can cover part of a continuous wall. Stop a wide panel at a narrow connection to the next panel and a beam where it enters a wider surface. Blocks in a tapered spire can meet along edges. Related blocks must span at least three layers. The [spire search](../../crates/extraction/src/tools/part.rs) allows up to 17 layers including posts, a 5 × 5 footprint and 256 blocks. Beyond those limits, use the normal face search. On soil and bare rock allow one block of relief from the starting plane. On a plant or fluid use Same material. Sections and hidden exclusions bound each search.

Try [roof profiles](../../crates/extraction/src/tools/part/roof.rs) only when the pick has no ceiling within the current section. Allow overhanging leaves and the upper tile of a steep riser. Check for a rise of half, one or two blocks per column. Count bottom slabs at half height, upright stairs between their treads and inverted stairs at full height. Try both ways to stagger a half step. A steep roof can also have two exposed faces in each column. Follow the surface from eaves to ridge, leaving separate beams and trapdoors in place.

First try the dome around the pick and compare the ordinary faces and slopes. Keep a level result exactly as it is, including the block limit and direction settings. Only reconsider a slope or dome when the player clicked the top face and the selection spans more than one height.

Look for a two by two square touching the pick. Three tiles must share a height and the fourth must be within a quarter block of them. A shallow ridge can have two high tiles and two low ones in each square. Keep following the slope there.

From a level square, find the connected tiles of related material within a quarter block of the picked height. Look up to 16 columns away along each horizontal axis. Center a 17 by 17 sample on the midpoint between the lowest and highest coordinates reached on each axis. Round half values toward the smaller coordinate. Even on a wider roof the center stays within eight columns of the pick. Start the search at the pick, so the center can fall in a hole. Center the sample on the pick when the square is missing, another face was clicked or the pick has no face.

In the sample, follow the upper surfaces of related materials up or down by at most one block. The crown consists of the tiles within a quarter block of the highest point. Keep the original result if the pick is below that crown, so an eave keeps its own slope. If the crown covers at least a quarter of the sample, select the exposed horizontal panel. This includes flush log beams and closed hatches. A tile covered by leaves stays out of that panel unless picked directly. A pick on the steps can still select a slope.

A shallow dome has a smaller crown, drops on four sides and has an intermediate course between the rim and the crown. Follow its connected surface beyond the sample, including tiles under leaves. On a small crown, one click can pick the level top and another can pick the dome. Keeping the original level result takes priority there. A section, a hidden block or a material filter can cut the surface short. Direction and size limits apply to the resulting selection.

Grow adds face neighbors in the enabled directions, subject to visibility, section and material filter. Shrink removes an outer ring, ignoring axes with no neighbors on either side so thin panels survive. Add pick and Subtract pick combine the next picks with this preview until toggled off. Changing the options affects new picks. An empty result, a miss or an expansion beyond the limit leaves the last preview available. Cancel discards it. Changing the active section or tool also discards it.

A stroke or accepted preview is one undoable edit. Preserve the previous override for each affected position. Recompute membership from the current suggestion when restoring an unset override. Keep up to 256 operations or 32 MiB of change records, dropping the oldest whole operations first. Saving preserves decisions. History lasts for the editing session.

## Named parts

Deferred by [D13](../decisions/README.md#d13-defer-named-parts). A player who wants a smaller build extracts it separately.

## Verification cases

- Join a stone foundation to a cliff. Check bounded wand traversal, rerun detection after manual corrections, undo and redo, then reopen without the world.
- Verify that same-state selection separates opposite stair facings while same-material selection joins them.
- Review the academy’s cliff, courtyard and underground boundaries where present. Compare against a hand-selected sample. Record disagreements and corrections without committing world data.
