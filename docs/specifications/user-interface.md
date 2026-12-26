# Interface brief for development

[Product](../product.md) · [M00 prototypes](../milestones/00-foundation.md) · [Decision record](../decisions/README.md)

The desktop app has three workspaces. The product owner approved the M00 Figma prototype described below on 2026-12-27. Its layouts and controls are the starting point for development. The visual language, theme, shortcuts and transitions remain open.

## Workflows to prototype with the Figma MCP

| Workspace | What the player should be able to do | States to demonstrate |
| --- | --- | --- |
| Library | Start an import, find a saved structure, inspect its thumbnail and dimensions, reopen or manage it | First launch, populated library, source no longer attached, unreadable file |
| Extractor | Find a build on the map, bound it in three dimensions, compare terrain suggestions with the original, refine and save | Importing, canceled job, ambiguous terrain, manual override, recovery, empty selection |
| Viewer | Inspect blocks, step through layers, orbit the camera, measure, rename the build and plan materials | Entire build, renaming, cutaway, single layer, missing asset, item without a known recipe |

## Walkthroughs

1. **Find and isolate.** Start with a local ZIP. Find an academy on a top-down map. Select a building and part of a cliff. Inspect uncertain blocks, subtract cliff terrain with the wand, restore the foundation and undo one mistake. Check that temporarily showing excluded blocks never changes the saved selection.
2. **Revisit a saved guide.** Open a saved building with no world attached. Rename it. Return to the library and verify the new name.
3. **Place an awkward block.** Find an upside-down stair inside the structure. Step down to its layer. Switch between the full model and dimmed cutaway. Orbit the camera to see which way it faces and that it is upside down.
4. **Plan a gathering trip.** Compare the current layer with the whole build. Switch between placeable items and raw resources. Identify an item without a known recipe. No player completion checklist is needed.

## Interaction constraints

- Distinguish what is visible, what is included in the structure and which subset the material totals cover.
- Keep the layer and inspected block consistent across views. Show coordinates only where the player finds and crops a build.
- Give the user a way to inspect hidden blocks and orientations without relying on color alone.
- Make long operations cancelable and failures actionable. Distinguish unsupported WebGPU, missing game assets, unreadable world data and unavailable recipes.
- Keep all runtime workflows on the same computer. Prototype with synthetic content. Keep the private world and extracted game resources out of design files.

## Viewer layout

The [viewer prototype](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=5-2694) uses one large canvas, as recorded in [D11](../decisions/README.md#d11-use-one-large-canvas-for-the-viewer). The grays and the Inter font are placeholders.

- The build fills the window. A bar at the top switches between the complete model and layers. A bar at the bottom changes the layer with a slider and Previous and Next buttons. The current layer number has its own block at the bottom right.
- The inspected block is outlined and labeled beside it with its name. The label disappears when the block is above the current layer.
- Materials start closed and open from the left. They cover the current layer or the whole build. Each row has a 3D block icon, a name and a total.
- A Raw resources tab in the same panel lists what to gather, in the same row style. It has no crafting steps, recipe choices or extra labels, as recorded in [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes).
- The build name in the top bar has a pencil icon. Hovering highlights the name. Clicking it opens a text field with Save and Cancel.

The sample structure, Harbor Gate, has two towers of 80 blocks sharing a 12-block wall, for 148 blocks in total. It uses 92 stone bricks, 22 cobblestone, 9 stone brick stairs, 9 glass, 8 oak planks and 8 stone brick slabs. The inspected block is an upside-down stair on layer 4.

The layer controls, view switch, material scope, Materials panel, raw resources and name editing states respond to clicks. Clicking along the slider jumps to a layer, but dragging it does not work in the prototype. Figma cannot accept typed text, so the name itself does not change. Block picking, camera rotation and Measure do not respond.

The first comment review removed selected parts, placement controls, the layer's Y coordinate, stack breakdowns and most block details. The second replaced the numbered layer buttons with the slider and removed the build size, compass and view caption. The third reduced raw resources to a plain list. See [D12, D13, D14 and D15](../decisions/README.md#d12-keep-the-original-position-and-orientation).

The product owner reviews the prototype through comments pinned in the Figma file.

## Library and extractor layout

The [first launch](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-590), [map](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-592), [extractor](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-593) and [library](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-594) screens follow the minimal approach of the viewer. The product owner reviewed them on 2026-12-26 and asked for button icons and build sizes.

- First launch shows one button, Open a world. Opening a world shows a progress bar and Cancel, which returns to the previous screen.
- The map fills the window. A field accepts X and Z coordinates. Outlining a footprint reveals the bottom and top layers and Continue.
- The extractor shows the suggested build. Uncertain blocks have a hatched outline. The bar at the top offers Wand, Brush and Box, then Add or Remove, then Undo and Redo. A Terrain button shows the excluded blocks dimmed without changing the selection.
- Save opens the build in the viewer. It is disabled when nothing is selected.
- The library shows a thumbnail and a name for each build, with its size below the name in smaller, muted text. The size is the occupied extent in blocks along X, Z and Y, such as 7 × 6 × 6. A damaged file has no size. A menu offers Edit, which reopens the extractor without the world, and Delete, which asks for confirmation. A damaged file keeps its card and says so.
- Open a world, the extractor tools, Terrain and the viewer's view and tool buttons have an icon before the label. The placeholder icons follow the style of the [Lucide](https://lucide.dev) set.

| Error | What the player sees |
| --- | --- |
| Damaged world | The failed chunk and a button to choose another world |
| Minecraft 1.21 not found | A button to choose its file |
| No WebGPU | A message that the browser cannot show 3D and a way back to the library |
| Block without a model | A crossed white block that can still be inspected by name |
| Item without a known recipe | A question mark instead of its total in Raw resources |

Any click on the map outlines the same footprint. The wand responds on the leftover cliff and the hatched foundation. Undo and Redo cover one step. Only the Harbor Gate card opens or has a working menu. Brush, Box, the coordinate field and the layer fields do not respond.

The [wand modes](extraction.md#selection-tools), block limit, polygon footprints, material filters and cross sections are specified but not drawn.

## Design handoff

During M00, create prototypes through the Figma MCP and link the file and relevant frames here. Walk through the four tasks above, record any unresolved interactions and explain what changed. Update related specifications when a design changes behavior. Link the review evidence from the milestone. Preserve decisions in text so future agents can work without opening Figma for every question.
