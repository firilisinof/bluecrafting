# Approved interface and implementation handoff

[Product](../product.md) / [M00 prototypes](../milestones/archive/00-foundation.md) / [Decision record](../decisions/README.md)

The desktop app has three workspaces. The product owner approved the M00 Figma prototype described below on 2026-12-27. The running app follows those layouts and the [blueprint visual direction](../decisions/README.md#d17-give-the-app-the-feel-of-a-physical-blueprint). The [desktop controls](#desktop-controls) include refinements from [M11](../milestones/11-interface.md).

## Workspaces

| Workspace | What the player should be able to do | States to verify in the app |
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

## Desktop controls

- Check the app at 820 × 610, 1,280 × 840, 1,440 × 900 and 1,920 × 1,080. Keep the main tools centered. When space runs short, move the side controls together below them. On short windows place option labels beside their fields.
- Use spacing for coordinates, sizes, hints and actions. Write measurements in words. Keep the amber focus mark visible against any terrain. Put a contrasting edge around the map outline and each corner.
- Tab reaches the map after the coordinate field and shape controls. A ready 3D preview also accepts focus. Show the crosshair when aiming by keyboard. Hide it on pointer movement, clicks and scrolling. Describe how to aim and pick on each canvas for assistive technology. List the full [keyboard controls](../guide.md#keyboard-controls) in the guide.
- Place **Fit** beside **View options** at the bottom right of the editor and top right of the viewer. Keep the inspected block in the same relative position when resizing a close-up. Otherwise retain the point at the center of the view.
- Keep focus inside Delete and Discard confirmations. Focus Cancel first. Give the destructive action the warning color. Escape dismisses the front dialog before any panel behind it. Closing a panel by keyboard returns focus to its button.

## Viewer layout

The [viewer prototype](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=5-2694) uses one large canvas, as recorded in [D11](../decisions/README.md#d11-use-one-large-canvas-for-the-viewer). The grays and the Inter font are placeholders.

- The build fills the window. A bar at the top switches between Complete model and Layers and offers Inspect and Measure. A bar at the bottom changes the layer with a slider and Previous and Next buttons. A separate block at the bottom right reads "Layer 4 of 6" for the example below. Keep coordinates, compass, view caption and dimensions out of the viewer.
- The inspected block is outlined and labeled beside it with its name. The label disappears when the block is above the current layer.
- The Materials panel starts closed and opens from the left. Tab reaches Materials and the view controls before the layer strip. The scope buttons are This layer and Whole build. Each row of the Blocks tab has a 3D block icon, a name and one total. Omit stacks and summary counts.
- A Raw resources tab in the same panel lists what to gather, in the same row style. It has no crafting steps, recipe choices or extra labels, as recorded in [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes).
- Switching tabs keeps the same scope and shows the other totals from the same count. Return to the top of the list on a tab or scope change. Keep the scroll position while stepping through layers when the new list is long enough. Use Left and Right to switch, Home for Blocks or End for Raw resources. Tab moves to the scrolling list. Escape closes the panel and returns focus to Materials.
- A `?` in Raw resources has the accessible name “No known recipe”. Keep Incomplete totals available on both tabs. Show Placement notes on Blocks only.
- The build name in the top bar has a pencil icon. Hovering highlights the name. Clicking it opens a text field with Save and Cancel.

The sample structure, Harbor Gate, has two towers of 80 blocks sharing a 12-block wall, for 148 blocks in total. Use the [six layers and expected totals](materials.md#harbor-gate) as one build. The inspected block is an upside-down stair on layer 4.

The layer controls, view switch, material scope, Materials panel, raw resources and name editing states respond to clicks. Clicking along the slider jumps to a layer, but dragging it does not work in the prototype. Figma cannot accept typed text, so the name itself does not change. Block picking, camera rotation and Measure do not respond.

The first comment review removed selected parts, placement controls, the layer's Y coordinate, stack breakdowns and most block details. The second replaced the numbered layer buttons with the slider and removed the build size, compass and view caption. The third reduced raw resources to a plain list. See [D12, D13, D14 and D15](../decisions/README.md#d12-keep-the-original-position-and-orientation).

## Library and extractor layout

The [first launch](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-590), [map](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-592), [extractor](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-593) and [library](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-594) screens follow the minimal approach of the viewer. The product owner reviewed them on 2026-12-26 and asked for button icons and build sizes.

- The empty library centers **Open a world**. [Importing a world](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=44-591) shows a progress bar and Cancel, which returns to the previous screen.
- The [Mac app](../milestones/12-mac-app.md#tasks) also offers **Import library…** under the primary action while the library is empty. Choose **File → Import Library…** whenever the library is open. The folder chooser explains that the app copies the old library. Cancel or Escape returns to the same search. Success reports new and skipped builds and clears the search so that new cards are visible.
- On Mac, closing the window and quitting both check for an outline, an unsaved crop, edits or a pending rename. Offer **Keep Editing** and **Discard and Quit**. Escape keeps the draft. A saved guide closes without a prompt.
- The map fills the window. A field accepts X and Z coordinates. Outlining a footprint reveals Bottom, Top, Detect terrain and Continue. Show the suggested height for each automatic field even while it has focus. Clearing a typed value restores the estimate. Continue opens the extractor. Library returns to the saved builds.
- The extractor shows the suggested build. Uncertain blocks have hatching along their edges. The bar at the top offers Wand, Brush and Box, then Add or Remove, then Undo and Redo. Terrain reveals excluded blocks without changing the selection. Dim their textures slightly and draw spaced red pencil strokes across the faces, as specified in [D17](../decisions/README.md#d17-give-the-app-the-feel-of-a-physical-blueprint).
- The extractor and viewer share the editable build name. Save in the extractor opens the build in the viewer. It is disabled when [nothing is selected](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-1451).
- The library shows a thumbnail and name for each build. Clicking either opens the viewer. The size appears beneath the name in smaller, muted text. It is the occupied extent in blocks along X, Z and Y, such as 7 × 6 × 6. A damaged file keeps its card with a warning and no size. The menu offers Edit, which reopens the extractor without the world, Rename and Delete. Delete asks for confirmation with Cancel focused. A damaged card offers only Delete. If another tab changes or deletes the build, the editor keeps the draft and offers Save a copy.
- The Library button on the viewer or map returns to the library. The populated library offers the same Open a world action as first launch.
- Open a world, the extractor tools, Terrain and the viewer's view and tool buttons have an icon before the label. The placeholder icons follow the style of the [Lucide](https://lucide.dev) set.

In the prototype, any click on the map outlines the same footprint. The wand responds on the leftover cliff and the hatched foundation. Undo and Redo cover one step. Only the Harbor Gate card opens or has a working menu. Brush, Box, the coordinate field and the layer fields do not respond.

The [wand modes](extraction.md#selection-tools), block limit, polygon footprints, material filters and cross sections are specified but not drawn. The map offers [Polygon](extraction.md#polygon-footprints) in the upper right and Undo point while drawing. The editor offers one-block [cross sections](extraction.md#review-a-section) under View options with the position controls beside Fit. The app adds a search field in the library bar. It matches part of a name in any letter case. Rename uses the same name field, Save and Cancel in each workspace. The extractor sets the name of a new draft locally until the build is saved. Renaming a saved build updates the library immediately.

## Recovery in the running app

M00 reviewed these frames as images. Exercise each failure and recovery in the owning task. If the graphics device fails after loading a crop, Retry preview rebuilds the drawing from memory. Keep the edits, camera, cut and history. For a nonempty draft with unsaved edits, offer Save without thumbnail, even after a failed retry. Ask before discarding unsaved changes on any exit.

| Figma reference | What the player sees | Task |
| --- | --- | --- |
| [Damaged world](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-1429) | The failed chunk and a button to choose another world | [M01.4](../milestones/archive/01-world-import.md#tasks) |
| [Minecraft 1.21 not found](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-1437) | A button to choose the local client JAR | [M03.1](../milestones/archive/03-rendering.md#tasks) |
| [No WebGPU](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-1444) | A message that the browser cannot show 3D and a way back to the library, including its empty state | [M01.3](../milestones/archive/01-world-import.md#tasks), [M05.2](../milestones/archive/05-library.md#tasks) |
| [Block without a model](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-2230) | A crossed white block that can still be inspected by name | [M03.2](../milestones/archive/03-rendering.md#tasks), [M04.1](../milestones/archive/04-materials.md#tasks) |
| [Item without a known recipe](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=45-2230) | A question mark instead of its total in Raw resources | [M07.4](../milestones/archive/07-crafting.md#tasks) |

## Design handoff

Use the reviewed frames for layout and the linked specifications for behavior beyond the demo. Test with real inputs as each control lands. Repeat the [four walkthroughs](#walkthroughs) together in [M08](../milestones/archive/08-performance.md). Record results in the owning milestone. Keep accepted design changes in the [decision record](../decisions/README.md) and update affected tasks and checks together.

## Visual review

The Blueprint style page in [Figma](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=57-1934) supplies the paper, lettering and controls. Follow [D17](../decisions/README.md#d17-give-the-app-the-feel-of-a-physical-blueprint). Use solid square panels, square outlined fields and filled buttons with a 4 px radius. Keep the paper fixed at the top right at three times its native resolution, with deep blue beyond its edges. Keep error text on a panel. The one-block grid moves with the active 3D layer. It stays behind the active blocks and lets lower layers show through.

Review running screens against the following checks, which combine the product owner's list with the [Paralect guidance](https://www.paralect.com/blog/signs-of-ai-slop-in-design). Capture each changed screen using synthetic data in the local review folder. Record each fix or approved exception in a line. Mark the remaining checks as passed only after review.

1. Avoid purple-to-blue and pink gradients.
2. Keep text a solid color.
3. Omit glows, shadows and frosted glass. Only the active 3D layer has a grid.
4. Keep glossy shapes and nebula effects off the first screen.
5. Use a badge or dot only for an actionable state. Keep color meanings consistent.
6. Use purposeful icons without emoji or sparkles.
7. Omit stripes and outlines on panels, buttons and blocks. Group with space and fills. Preserve form, focus and selection outlines.
8. Avoid numbered captions and widely spaced uppercase labels.
9. Keep typography consistent. Reserve monospace for copied values or table comparisons.
10. Avoid formulaic italic emphasis.
11. Group by task and remove elements without a purpose. Avoid uniform card grids for unrelated actions.
12. Use dither only for the chosen paper or to carry information. Omit filler patterns and ASCII art.
13. Show actual content. Make graphics understandable at normal size without explanatory labels. Use real thumbnails or explain their absence.
14. Show content immediately. Limit motion to changes under 300 ms and respect reduced motion.
15. Keep body and secondary text contrast at least 4.5 to 1. Fill active controls.
16. Write short, concrete titles about the action or thing. Use digits for numbers and remove placeholders.
17. Keep conversation and implementation details out of the interface.
18. Only claim verified outcomes.
19. Provide recovery, clear errors and undo for edits.
20. Test forms, semantic controls, keyboard focus, accessible names, images and smaller desktop windows.
