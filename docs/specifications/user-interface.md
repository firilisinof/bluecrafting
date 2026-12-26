# Interface brief for development

[Product](../product.md) · [M00 prototypes](../milestones/00-foundation.md) · [Decision record](../decisions/README.md)

The desktop app has three workspaces. This is an interaction brief for the M00 Figma prototype. The visual language, theme, controls, shortcuts, layouts and transitions remain open until that design work.

## Workflows to prototype with the Figma MCP

| Workspace | What the player should be able to do | States to demonstrate |
| --- | --- | --- |
| Library | Start an import, find a saved structure, inspect its thumbnail and dimensions, reopen or manage it | First launch, populated library, source no longer attached, unreadable file |
| Extractor | Find a build on the map, bound it in three dimensions, compare terrain suggestions with the original, refine and save | Importing, canceled job, ambiguous terrain, manual override, recovery, empty selection |
| Viewer | Select parts, inspect blocks, step through layers, measure, rotate placement and plan materials | Entire build, overlapping parts, cutaway, single layer, missing asset, incomplete material plan |

## Walkthroughs

1. **Find and isolate.** Start with a local ZIP. Find an academy on a top-down map. Select a building and part of a cliff. Inspect uncertain blocks, subtract cliff terrain with the wand, restore the foundation and undo one mistake. Check that temporarily showing excluded blocks never changes the saved selection.
2. **Revisit a saved guide.** Open a saved building with no world attached. Define two named parts sharing a wall. Inspect both separately and together. Verify the combined count and the relationship to the parent.
3. **Place an awkward block.** Find an upside-down stair inside the structure. Step down to its layer. Switch between the full model, dimmed cutaway and 2D grid. Verify its facing, height and position after moving the destination anchor and rotating the plan.
4. **Plan a gathering trip.** Compare the current layer with the full selection. Switch between placeable items and raw resources. Change a recipe, inspect fuel and leftovers and identify an unresolved item. No player completion checklist is needed.

## Interaction constraints

- Distinguish what is visible, what is included in the structure and which subset the material totals cover.
- Keep layer, selection and coordinates consistent across views. Make source and destination coordinates unambiguous.
- Give the user a way to inspect hidden blocks and orientations without relying on color alone.
- Make long operations cancelable and failures actionable. Distinguish unsupported WebGPU, missing game assets, unreadable world data and unavailable recipes.
- Keep all runtime workflows on the same computer. Prototype with synthetic content. Keep the private world and extracted game resources out of design files.

## Viewer layout candidates

The [Minecraft Blueprints Figma file](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=0-1) holds three grayscale layouts of the viewer. The product owner has not chosen one yet. The grays and the Inter font are placeholders.

| Layout | Arrangement | Main cost |
| --- | --- | --- |
| [A. Side panels](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=5-1988) | One canvas switches between 3D and grid. Parts sit on the left. Block details and materials stay open on the right. | The grid and the model are never visible together. |
| [B. 3D and grid side by side](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=5-2285) | Both views share one layer control. Details sit in a strip along the bottom. | Each view gets less than half the window. |
| [C. One large canvas](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=5-2694) | The build fills the window. Details appear beside the inspected block. Parts and materials open on demand. | Material totals start hidden, and cards can cover the build. |

All three show the same synthetic structure, Harbor Gate. It has two towers of 80 blocks sharing a 12-block wall, for 148 blocks in total. The inspected block is an upside-down stair on layer 4.

The layer controls, view switches, material scope and layout C's panels respond to clicks. Block picking, part checkboxes, Measure, Change placement and Library do not.

## Design handoff

During M00, create prototypes through the Figma MCP and link the file and relevant frames here. Walk through the four tasks above, record any unresolved interactions and explain what changed. Update related specifications when a design changes behavior. Link the review evidence from the milestone. Preserve decisions in text so future agents can work without opening Figma for every question.
