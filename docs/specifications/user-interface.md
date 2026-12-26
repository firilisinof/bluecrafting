# Interface brief for development

[Product](../product.md) · [M00 prototypes](../milestones/00-foundation.md) · [Decision record](../decisions/README.md)

The desktop app has three workspaces. This is an interaction brief for the M00 Figma prototype. The visual language, theme, controls, shortcuts, layouts and transitions remain open until that design work.

## Workflows to prototype with the Figma MCP

| Workspace | What the player should be able to do | States to demonstrate |
| --- | --- | --- |
| Library | Start an import, find a saved structure, inspect its thumbnail and dimensions, reopen or manage it | First launch, populated library, source no longer attached, unreadable file |
| Extractor | Find a build on the map, bound it in three dimensions, compare terrain suggestions with the original, refine and save | Importing, canceled job, ambiguous terrain, manual override, recovery, empty selection |
| Viewer | Inspect blocks, step through layers, orbit the camera, measure, rename the build and plan materials | Entire build, renaming, cutaway, single layer, missing asset, incomplete material plan |

## Walkthroughs

1. **Find and isolate.** Start with a local ZIP. Find an academy on a top-down map. Select a building and part of a cliff. Inspect uncertain blocks, subtract cliff terrain with the wand, restore the foundation and undo one mistake. Check that temporarily showing excluded blocks never changes the saved selection.
2. **Revisit a saved guide.** Open a saved building with no world attached. Rename it. Return to the library and verify the new name.
3. **Place an awkward block.** Find an upside-down stair inside the structure. Step down to its layer. Switch between the full model and dimmed cutaway. Orbit the camera to see which way it faces and that it is upside down.
4. **Plan a gathering trip.** Compare the current layer with the whole build. Switch between placeable items and raw resources. Change a recipe, inspect fuel and leftovers and identify an unresolved item. No player completion checklist is needed.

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
- A Raw resources tab in the same panel lists what to gather, with fuel labeled. Crafting steps start closed. Opened, they list each item in the order to make it, with its method and ingredients. A step with alternatives lets the player change the recipe, shows any leftovers and updates the totals. This tab is a proposal awaiting the product owner's review.
- The build name in the top bar has a pencil icon. Hovering highlights the name. Clicking it opens a text field with Save and Cancel.

The sample structure, Harbor Gate, has two towers of 80 blocks sharing a 12-block wall, for 148 blocks in total. It uses 92 stone bricks, 22 cobblestone, 9 stone brick stairs, 9 glass, 8 oak planks and 8 stone brick slabs. The inspected block is an upside-down stair on layer 4.

The layer controls, view switch, material scope, Materials panel, raw resources and name editing states respond to clicks. Clicking along the slider jumps to a layer, but dragging it does not work in the prototype. Figma cannot accept typed text, so the name itself does not change. Only the stairs offer a recipe choice, although stone bricks and slabs also have two recipes. Block picking, camera rotation, Measure and Library do not respond.

The first comment review removed selected parts, placement controls, the layer's Y coordinate, stack breakdowns and most block details. The second replaced the numbered layer buttons with the slider and removed the build size, compass and view caption. See [D12, D13 and D14](../decisions/README.md#d12-keep-the-original-position-and-orientation).

The product owner reviews the prototype through comments pinned in the Figma file.

## Design handoff

During M00, create prototypes through the Figma MCP and link the file and relevant frames here. Walk through the four tasks above, record any unresolved interactions and explain what changed. Update related specifications when a design changes behavior. Link the review evidence from the milestone. Preserve decisions in text so future agents can work without opening Figma for every question.
