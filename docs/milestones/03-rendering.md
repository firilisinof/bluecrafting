# M03 Textured models and layers

**Status** In progress

**Depends on** [M02](02-region-selection.md)

[Roadmap](../roadmap.md) · [Rendering](../specifications/rendering.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Recovery](../specifications/user-interface.md#recovery-in-the-running-app)

## Objective

Inspect an unsaved crop as a complete model or a horizontal 3D cutaway on one large canvas. The camera orbits freely while the build keeps its original position and orientation.

## Tasks

- [x] **M03.1** Offer a local file chooser if matching Minecraft 1.21 assets are missing. Read the client JAR as data, adapt Deepslate's model resolution in Rust and cache resources outside Git.
- [x] **M03.2** Resolve geometry, textures and picking by block state. Cover directional blocks, partial shapes, transparency, fluids and supported decorations. Keep true shapes in the simplified color view. Use a pickable crossed white block for a missing model.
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

### M03.2 · 2026-12-27 · State models and visible picking

- Ran the workspace tests (29 passed), native and Wasm Clippy, formatting and the 10 [browser checks](../verification.md#browser-regression-checks) on macOS and Chrome 159. All 87 source hashes matched. The first Wasm lint run flagged missing space around an assignment in the view macro. Corrected it and reran the suite.
- In `models.cjs`, omitted the chiseled stone bricks model from a temporary copy of the JAR. Checked the white crossed cube visually. All 40 pick checks passed across original textures and simple colors, including a gold block behind a corner stair's gap, an upper slab, a fence rail and gap, clear pane, low water, waterlogged slab, upper door, placeholder, sign, patterned banner, chest, painting, 2 frames and an equipped armor stand. Decorations have their own pick keys or share the attached block's key.
- On the academy ZIP, `check_models` built 14,189 templates for 1,184 states with no missing models in the large crop. The atlas took 1,245,184 bytes. The local response took 2,706,842 bytes. In Chrome the smaller crop drew 58,133 surfaces and the larger drew 960,744. Checked roofs, stone trim, windows and a pick on the larger tower at (677, 202, 1204).
- Uses the first texture frame and fixed vegetation and water tints. Fluids have levels and submerged columns without animation or sloping corners. Entity models use local skins and simplified geometry. Sign text uses the client ASCII font with a fallback glyph, and displayed items use static sprites. Custom skins, map contents, rich text styling and armor trims are outside this visual approximation. Original supported details remain in the crop.
- Next, apply the approved paper and controls, add layer cuts and measure loaded navigation.

### M03 · 2026-12-27 · Blueprint style

- Followed the Figma Blueprint style frames and local handoff for first launch, progress, map and extractor. Used the supplied 960 × 600 dithered background fixed at 3×, the local Barlow Semi Condensed faces and OFL license, the supplied control colors and a transparent 3D canvas. Kept the map's natural terrain colors and used a neutral shade outside the outline. Ungenerated map areas now show the paper. Damaged chunks keep their hatching and message.
- Passed 29 Rust tests, formatting, native and Wasm lint and 10 Chrome 159 browser checks. Checked first launch and the extractor at 1440 × 900 and a map height error at 820 × 610. Both local font faces loaded. Kept the crop boundary for selection and the map dimensions for verification before Continue.
- Next, verify that translucent surfaces compose correctly when the camera reverses, then test layer changes on the same canvas.

### M03.2 · 2026-12-27 · Glass and water

- Reproduced note 17 in Chrome 159 with `transparency.cjs`. Looking north, a water column in front of red glass produced the same RGB (31, 66, 134) as water alone. Blue glass showed the same fault. Sort translucent chunks and cells from far to near whenever a camera axis reverses.
- After the correction the water sample was (48, 65, 122) and the blue glass sample (55, 57, 117). Both rear surfaces changed the composite from both sides. All nearest-block picks, the 40 model checks and Wasm lint passed.
- Next, keep that ordering while changing layer ranges and exposing cut surfaces.

### M03 · 2026-12-27 · Panel contrast

- Confirmed the darkest part of the old paper shared a color with the panels. Applied the revised handoff from note 18, including the initial background and renderer ink. Sampled every background pixel in Chrome 159. Worst-case contrast against the paper was 6.5 to 1 for normal text, 4.7 for muted text, 3.4 for field borders and 5.4 for focus. Kept errors on deep blue panels.
- Recaptured the 7 first launch, opening, map, invalid bounds, setup, preview and GPU recovery screens using synthetic data.
