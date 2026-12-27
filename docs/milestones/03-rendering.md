# M03 Textured models and layers

**Status** In progress

**Depends on** [M02](02-region-selection.md)

[Roadmap](../roadmap.md) · [Rendering](../specifications/rendering.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Recovery](../specifications/user-interface.md#recovery-in-the-running-app)

## Objective

Inspect an unsaved crop as a complete model or a horizontal 3D cutaway on one large canvas. The camera orbits freely while the build keeps its original position and orientation.

## Tasks

- [x] **M03.1** Offer a local file chooser if matching Minecraft 1.21 assets are missing. Read the client JAR as data, adapt Deepslate's model resolution in Rust and cache resources outside Git.
- [ ] **M03.2** Resolve geometry, textures and picking by block state. Cover directional blocks, partial shapes, transparency, fluids and supported decorations. Keep true shapes in the simplified color view. Use a pickable crossed white block for a missing model.
- [ ] **M03.3** Put Complete model and Layers at the top with icons before labels. Put Previous, a clickable and draggable slider and Next at the bottom. Show the current layer and total at bottom right, as in "Layer 4 of 6". Expose cut surfaces and let lower layers remain visible, dimmed or hidden.

M03.4, the 2D grid, was withdrawn by [D10](../decisions/README.md#d10-inspect-layers-in-3d-only). Follow [D11, D12 and D14](../decisions/README.md#d11-use-one-large-canvas-for-the-viewer). Omit coordinates, compass, direction marks, view caption and build size. [M04.1](04-materials.md#tasks) adds the inspection label and Measure.

## Acceptance criteria

Hiding higher layers exposes selectable surfaces without holes. Orbiting reveals a stair's facing and half. Switching views preserves the active layer and picked block. Hidden geometry cannot intercept a pick. Layer numbers start at 1 and include empty intermediate levels.

## Verification

1. Try missing and mismatched assets, choose the correct JAR and reopen offline. Omit one model and pick the placeholder. Check the WebGPU error and return path.
2. Slice a column across a seam, an enclosed room, upside-down stairs, connected fences, water and decorations. Pick through a stair's empty corner. Orbit, switch views, click and drag the slider, reverse rapidly and step to both limits on a tall build.
3. Measure frame times and loaded layer changes on the academy for comparison with [M08](08-performance.md).

## Evidence

### M03.1 · 2026-12-27 · Java resources

- Ran the workspace tests, formatting, native and Wasm Clippy, and nine browser scripts with Chrome 159 on macOS. The new `game.cjs` tried missing files and a mismatched 1.21.1 archive, canceled a local import, then loaded 1.21. It verified a JSON and PNG only cache, restarted offline after removing the temporary source JAR, and recovered from a truncated cache. All 87 world source hashes matched.
- Unset `BLUEPRINTS_JAR`, selected the smaller academy crop and clicked Choose its file. The native Cancel button returned to the file prompt. Reopening the dialog and selecting the verified 1.21 client JAR displayed the same 39 × 42 × 150 preview. The importer never executes the archive or transmits its contents.
- Adapted [BlockDefinition](https://github.com/misode/deepslate/blob/main/src/render/BlockDefinition.ts) and [BlockModel](https://github.com/misode/deepslate/blob/main/src/render/BlockModel.ts) under the [MIT notice](../../crates/minecraft/DEEPSLATE-LICENSE). Tests cover variants, multipart conditions, inherited textures, cycles, cancellation and unsafe paths. Weighted lists use their first alternative.
- Ran `cargo run -p minecraft --example check_models -- "$BLUEPRINTS_JAR" "$BLUEPRINTS_WORLD"` with the academy ZIP. Loading 9,037 resources (3,864,125 uncompressed bytes) took 333 ms. Among 1,184 palette entries in the larger crop, 1,151 resolved to model elements. No references failed. Twelve non-air block types, including fluids, decorative heads and banners, use special models. Rendering them belongs to M03.2.
- Next, draw resolved elements and textures, then verify picking against partial shapes.
