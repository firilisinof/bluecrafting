# Blueprint rendering

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Interface](user-interface.md)

Leptos owns the desktop controls. Rust compiled to WebAssembly drives [wgpu](https://wgpu.rs/) directly with WGSL shaders for the 3D model. Use the browser's WebGPU backend on localhost. If [WebGPU](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API) or an adapter is unavailable, explain the requirement and leave the library accessible.

## Shared behavior

Use one [viewer canvas](user-interface.md#viewer-layout) for both views. Preserve the active [selection](extraction.md), horizontal layer and inspected block when switching views. Offer measurements in blocks. Camera movement must never rotate the planned build.

| View | What the player sees |
|---|---|
| Complete model | All included blocks and decorations with orbit, pan and zoom |
| 3D layers | Current layer, nothing above, lower layers shown normally, dimmed or hidden |

At fit, orbit around the center of the crop. When zoomed in, keep the center of the inspected block at the same screen position during the turn if it is on screen and inside the cut. In the absence of an active inspection, including during measurement or tool use, turn around the visible block where the orbit starts. Use the crop center if the drag starts on empty paper. The pivot itself never changes the selection or measurement. Panning and scrolling stay independent.

The [keyboard controls](../guide.md#keyboard-controls) use the center of the view as the pointer position for picks, zoom and the start of an orbit. After a resize keep a visible close inspection at the same fraction of the window width and height. Otherwise keep the same point at the center. Store pan in projected blocks so resizing back to the original dimensions restores the projection without rounding the pan on each resize.

Number layers over the [occupied height](blueprint-format.md#selection-semantics). A layer includes a block or decoration by its anchor. Keep individual models intact even when they extend into the next space, such as a fence post, a tall armor stand or a painting anchored beside a seam. A door or bed has distinct block positions, so each part appears at its own elevation.

Support stepping through layers and scrubbing with a slider without marking anything built. Keep both usable for builds with hundreds of layers. Make the current layer distinct from its context. There is no 2D grid, as recorded in [D10](../decisions/README.md#d10-inspect-layers-in-3d-only). Offer vanilla textures and a simplified color view. Draw true block shapes in both, so orbiting shows which way stairs face and whether a slab occupies the upper or lower half. Add no direction marks.

Picking must resolve the visible shape under the pointer, including non-cubic geometry. Return the block identifier, readable name, full properties and source position. The viewer shows [only the name](../decisions/README.md#d14-show-only-what-the-player-needs-in-the-viewer). Hide that label when the block is above the current layer, and restore it when the block is visible again. Respect clipping and selection so hidden blocks cannot intercept picks.

Measure takes two visible block picks. Show the inclusive span and the intervening space along one axis. For diagonal picks give the straight line between block centers, rounded to hundredths of a block. Keep the two endpoints fixed as the camera moves. Picking another block starts a fresh measurement. Escape or a click on empty space clears the active tool. Switching to Inspect recovers the earlier selection.

## Fidelity

Resolve block states, geometry and textures from the local client matching the world or saved build. For example, [stone brick stairs](https://raw.githubusercontent.com/misode/mcmeta/1.21-assets/assets/minecraft/blockstates/stone_brick_stairs.json) use facing, half and shape together. Preserve connections, transparent surfaces, fluid levels and waterlogging. Render the supported decorations and block details listed in [world import](world-import.md). Show stored redstone states without simulating updates.

The Java 1.21 client supplies entity textures for heads and containers. The renderer uses the [chest atlas orientation](https://mojira.dev/MC-161338) and adapts the [Deepslate special renderer](https://github.com/misode/deepslate/blob/main/src/render/SpecialRenderer.ts) layouts for the dragon head and decorated pot. See its [license](../../crates/minecraft/DEEPSLATE-LICENSE). No skin lookup or block animation is required.

Draw a crossed white block for a missing model. Keep it pickable by name and retain its identifier and coordinates internally. A rendering failure must never remove a block from [material counts](materials.md).

### Java 1.21 block entities

Use the placed state for a static guide. Keep every detail on its block's selection key, even where it extends into a neighboring cell. The carried item picture can differ from the placed model.

| Block | Treatment |
| --- | --- |
| Sign, hanging sign | Draw the wood, post, chains or bar from the sign skin. Draw both text faces. The local ASCII font uses a question mark for unsupported characters. |
| Chest, trapped chest, ender chest | Draw closed halves, including the lid exterior and front latch. No seasonal skin or inventory. |
| Head, skull | Draw the corresponding skin and head shape. Use the local default player skin. The dragon jaw and piglin ears stay still. |
| Banner | Draw the pole, crossbar, dyed cloth and supported patterns. No wind. |
| Shulker box | Draw an overlapping lid and base in the stored direction. Keep it closed. |
| Bed | Draw each half with its own sides, top, end, underside and legs. |
| Conduit | Draw the inactive shell. Activation effects depend on live world conditions. |
| Bell | Combine each support model with a stationary gold body and rim. |
| Decorated pot | Draw the 14 × 16 × 14 body, neck, rim and up to four stored sherd patterns. The front is opposite the direction of placement in [Java 1.21](https://mojira.dev/MC-308303). Leave an unavailable pattern plain. Omit the contents. |
| Enchanting table, lectern | Add a static open book to the table and to a lectern with a book. Omit text, particles and page motion. |
| Campfire, soul campfire | Use the block model and the first flame frame when lit. Omit cooking items and smoke. |
| Beacon | Use the base, crystal and glass model. Omit the beam. |
| End portal, end gateway | Use static portal textures and the appropriate height. Omit the animated sky and beams. |
| Spawner, trial spawner, vault | Use the block state model. Omit spinning mobs, reward previews and particles. |
| Brushable sand and gravel | Use the saved dust level. Omit the transient item emerging while brushing. |
| Structure block | Use the saved mode model. Omit the operator's editing bounds. |
| Moving piston | Mark this transient state with the crossed placeholder and a survival notice. The moving block cannot be inferred from its block state alone. Ordinary pistons and extended heads use the game models. |

## Rendering strategy

### Changes after Java 1.21

Resolve each model against the client's own files. Support variant rotations about Z, element rotations about multiple axes and texture entries that name a sprite and request translucency. Use the connected ice models where the release provides them. Keep the placed block independent of its inventory picture.

For item definitions from 1.21.4 onward, show the idle model. For a display context selection, use the case containing `gui`, including a list of contexts. For other selections and ranges use the fallback or first available case. Follow the inactive branch for conditions, the base for special renderers and the first usable layer for a composite. An icon can therefore omit a dynamic overlay.

For items in a frame or on a stand, prefer a flat item or block picture or the first layer of the idle model. When those are absent, scale the inventory model to fit. A plain shield uses its plate and handle. For leather equipment, tint only the base and keep the overlay’s original colors. Use undyed brown in Materials and the stored dye when the item is displayed or worn. Clocks and compasses show a fixed image. Painting dimensions come from their variant in the client.

Elytra worn by an armor stand are absent from the preview. On an armor stand draw worn heads at the neck pivot with the stand’s scale and pose. Use the actual skull geometry at 1.1875 times its block size. Center an ordinary block four model pixels above the neck at 0.625 times its size. These factors match the Java 1.21 client’s [head layer](https://mappings.dev/1.21.1/net/minecraft/client/renderer/entity/layers/CustomHeadLayer.html).

Use the corresponding stage of oxidation for copper chests and statues. Approximate the four static copper golem poses with the atlas layout adapted from the [Deepslate special renderer](https://github.com/misode/deepslate/blob/main/src/render/SpecialRenderer.ts) under its [MIT license](../../crates/minecraft/DEEPSLATE-LICENSE). Waxing preserves the skin. Use the regular bed and sign models from 26.2 onward. Sign text remains attached to the same selection key.

The full property report includes combinations with no model faces. In Java 1.21 these are moving pistons, wall blocks with neither a post nor a connected side, and the upper half of a pitcher crop at ages 0 through 2. Keep the crossed placeholder if a save contains one. For scaffolding, treat the legacy `bottom` face direction as `down`.

### Mesh updates

- The [mesher](../../crates/renderer/src/mesh.rs) groups the expanded grid into 64 × 32 × 64 batches in X, Y, Z order. These are independent of the source world's chunk boundaries. Each batch shares the model and texture data and records the start of each elevation for opaque and translucent faces. After at least 8 ms of work, the browser yields between batches and checks for cancellation.
- Cull a face only when its neighbor covers it. Rebuild edited batches and neighbors affected across a boundary. Keep the original volume independent of all meshes.
- For a layer change, the [scene](../../crates/renderer/src/scene.rs) uses the existing lower ranges and rebuilds just the active plane, including surfaces exposed across seams. Omit lower ranges when hidden. The plane uses a reusable vertex buffer with separate ranges for each batch and opacity group. Returning to the complete model releases this buffer.
- The complete mesh and each active plane have separate limits of 16 million face instances. A detailed crop can reach a limit even within the [volume limits](blueprint-format.md#file-format-1). The player can reduce the outline or height. See the [performance checks](../milestones/archive/08-performance.md#evidence) for measured examples.

## Verification

1. Slice a solid column at each height. Its new top face must be visible and selectable. Repeat across chunk boundaries.
2. Place an upside-down corner stair, bottom slab, pane, fence, waterlogged block and two-block door in a fixture. Compare the model and cutaway with the vanilla reference from several camera angles. Pick through a stair's empty corner.
3. Orbit a full turn and confirm that block positions and facings do not change. Check that the inspected block stays selected when switching between the complete model and its layer.
4. Measure desktop navigation against **60 FPS** and loaded-layer switching against **under 100 ms**. Use Raya Lucaria and a controlled scene with millions of blocks. Record device, browser, viewport, block count, camera path, memory and timing distribution. Time from input to the first correct frame. Report cold loading separately. See the [version 1.0 measurements](../milestones/archive/08-performance.md#measurements-after-review) for the observed times and missed targets.
