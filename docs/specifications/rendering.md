# Blueprint rendering

[Project guide](../README.md) / [Roadmap](../roadmap.md) / [Interface](user-interface.md)

Leptos owns the desktop controls. Rust compiled to WebAssembly drives [wgpu](https://wgpu.rs/) directly with WGSL shaders for both the grid and the 3D model. Use the browser's WebGPU backend on localhost. If [WebGPU](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API) or an adapter is unavailable, explain the requirement and leave the library accessible.

## Shared behavior

Keep one active [selection](extraction.md), horizontal layer, inspected block and [placement transform](blueprint-format.md) across the three views. Preserve these when switching views. Show dimensions and offer measurements in blocks. Camera movement must never rotate the planned build.

| View | What the player sees |
|---|---|
| Complete model | All included blocks and decorations with orbit, pan and zoom |
| 3D layers | Current layer, nothing above, lower layers shown normally, dimmed or hidden |
| 2D blueprint | Exactly one layer from above, one grid cell per X/Z position, including empty spaces |

Support stepping, jumping and scrubbing through layers without marking anything built. Make the current layer distinct from its context. Offer vanilla textures and a simplified color view. Preserve orientation and vertical placement cues in both, including which way stairs face and whether a slab occupies the upper or lower half.

Picking must resolve the visible shape under the pointer, including non-cubic geometry. Return the block identifier, readable name, full properties, position relative to the structure and destination coordinates when anchored. Match the rotated facing to the destination. Keep source coordinates available for extraction. Respect clipping and selection so hidden blocks cannot intercept picks.

## Fidelity

Resolve models from locally imported Java 1.21 block states, geometry and textures. For example, [stone brick stairs](https://raw.githubusercontent.com/misode/mcmeta/1.21-assets/assets/minecraft/blockstates/stone_brick_stairs.json) use facing, half and shape together. Preserve connections, transparent surfaces, fluid levels and waterlogging. Render the supported decorations and block details listed in [world import](world-import.md). Show stored redstone states without simulating updates.

Flag missing models visibly and retain their identifiers and coordinates. A rendering failure must never remove a block from [material counts](materials.md).

## Proposed rendering strategy

- Share texture resources and block definitions. Draw repeated grid cells in batches and generate 3D meshes in spatial chunks. Keep full block data independent of these caches.
- Omit fully obscured faces only when neighbors actually cover them. When a layer or selection hides a neighbor, generate the exposed surface, including at chunk seams. A simple clipping plane can expose holes in a precomputed mesh.
- Load visible chunks progressively. Keep camera, highlighting and selection previews local to the browser. Invalidate affected geometry and neighboring faces after edits. Discard stale mesh results after rapid layer changes.

## Verification

1. Slice a solid column at each height. Its new top face must be visible and selectable. Repeat across chunk boundaries and with a substructure hidden.
2. Place an upside-down corner stair, bottom slab, pane, fence, waterlogged block and two-block door in a fixture. Compare the model, cutaway, grid and inspection details with the vanilla reference. Pick through a stair's empty corner.
3. Rotate a placed selection four quarter turns. Confirm the anchor stays fixed and all original positions and facings return. Check that a previously selected block maps to the same grid cell as its 3D counterpart.
4. Measure desktop navigation against **60 FPS** and loaded-layer switching against **under 100 ms**. Use Raya Lucaria and a controlled scene with millions of blocks. Record device, browser, viewport, block count, camera path, memory and timing distribution. Time from input to the first correct frame. Report cold loading separately. These are targets awaiting measurement.
