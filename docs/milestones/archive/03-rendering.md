# M03 Textured models and layers

**Status** Done

**Depends on** [M02](02-region-selection.md)

[Roadmap](../../roadmap.md) · [Rendering](../../specifications/rendering.md) · [Viewer layout](../../specifications/user-interface.md#viewer-layout) · [Recovery](../../specifications/user-interface.md#recovery-in-the-running-app)

## Objective

Inspect an unsaved crop as a complete model or a horizontal 3D cutaway on one large canvas. The camera orbits freely while the build keeps its original position and orientation.

## Tasks

- [x] **M03.1** Offer a local file chooser if matching Minecraft 1.21 assets are missing. Read the client JAR as data, adapt Deepslate's model resolution in Rust and cache resources outside Git.
- [x] **M03.2** Resolve geometry, textures and picking by block state. Cover directional blocks, partial shapes, transparency, fluids and supported decorations. Keep true shapes in the simplified color view. Use a pickable crossed white block for a missing model.
- [x] **M03.3** Put Complete model and Layers at the top with icons before labels. Put Previous, a clickable and draggable slider and Next at the bottom. Show the current layer and total at bottom right, as in "Layer 4 of 6". Expose cut surfaces and let lower layers remain visible, dimmed or hidden.

M03.4, the 2D grid, was withdrawn by [D10](../../decisions/README.md#d10-inspect-layers-in-3d-only). Follow [D11, D12 and D14](../../decisions/README.md#d11-use-one-large-canvas-for-the-viewer). Omit coordinates, compass, direction marks, view caption and build size. [M04.1](04-materials.md#tasks) adds the inspection label and Measure.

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
- Adapted [BlockDefinition](https://github.com/misode/deepslate/blob/main/src/render/BlockDefinition.ts) and [BlockModel](https://github.com/misode/deepslate/blob/main/src/render/BlockModel.ts) under the [MIT notice](../../../crates/minecraft/DEEPSLATE-LICENSE). Tests cover variants, multipart conditions, inherited textures, cycles, cancellation and unsafe paths. Weighted lists use their first alternative.
- Ran `cargo run -p minecraft --example check_models -- "$BLUEPRINTS_JAR" "$BLUEPRINTS_WORLD"` with the academy ZIP. Loading 9,037 resources (3,864,125 uncompressed bytes) took 333 ms. Among 1,184 palette entries in the larger crop, 1,151 resolved to model elements. No references failed. Twelve non-air block types, including fluids, decorative heads and banners, use special models. Rendering them belongs to M03.2.
- Next, draw resolved elements and textures, then verify picking against partial shapes.

### M03.2 · 2026-12-27 · State models and visible picking

- Ran the workspace tests (29 passed), native and Wasm Clippy, formatting and the 10 [browser checks](../../verification.md#browser-regression-checks) on macOS and Chrome 159. All 87 source hashes matched. The first Wasm lint run flagged missing space around an assignment in the view macro. Corrected it and reran the suite.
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

### M03.3 · 2026-12-27 · One canvas and horizontal cuts

- Checked the real viewer on one canvas against the Figma layout and D17. Preview and Back preserve the camera, crop, inspection and layer. The extractor keeps the crop boundary. The viewer omits coordinates, dimensions and gesture hints. View options exposes lower layer visibility and the optional simple colors setting. The working grid occupies the base of the active layer and extends 2 cells beyond each side. Its depth-tested draw pass does not bind the pick attachment.
- Ran `layers.cjs` with Chrome 159. Clicked cut surfaces on both sides of X 64 and Y 32. Checked a sealed room, passage through an empty level, the underside with lower layers hidden, water, fence, armor stand and upside-down corner stair. A clipped stair label returned with the same selection when switching modes and stepping back. The single-layer and 384-layer limits, native drag, clicks, keyboard, rapid reversals and late-frame check passed. The Rust mesh test checks 1,206 caps per layer at 6 heights in all 3 lower layer modes.
- Addressed a WGSL vector type error and a Next button markup error caught in the running browser. Captured 11 synthetic screens for [visual review](../../specifications/user-interface.md#visual-review) including fit at 820 × 610. Confirmed contrast, focus, recovery and no background grid. Passed workspace tests, formatting, native and Wasm lint, all 12 browser regressions and 87 source hashes.

#### M03 performance baseline

Ran `node tests/browser/performance.cjs` using [the repeatable protocol](../../verification.md#performance-protocol) on macOS 27.3, Apple M1 Max, 32 GiB, Apple Metal 3, Chrome 159.0.8154.113 headless at 1280 × 840 and scale 1. Used the normal development build with the renderer at optimization level 3. Each case had a fresh database and game cache. The operating system could still cache disk reads. The script counts non-air cells independently of the visible meshes.

| Scene | Occupied blocks | Exposed surfaces | JAR / first map / Continue to preview (ms) | Orbit median / p95 / max (ms) | Mean FPS | Peak sampled RSS server / renderers / GPU (MiB) |
| --- | ---: | ---: | --- | --- | ---: | --- |
| Academy ZIP, (577, 70, 1094) to (761, 319, 1299) | 1,711,461 | 960,744 | 542 / 901 / 1,317 | 16.7 / 17.7 / 24.5 | 60.01 | 91 / 433 / 115 |
| Solid 160 × 160 × 128 | 3,276,800 | 133,120 | 564 / 209 / 333 | 16.7 / 18.4 / 18.9 | 60.02 | 36 / 394 / 111 |

The 175-frame orbit moves 4 pixels per frame through a full turn while varying pitch by 34 pixels. Counts reflect verified GPU submissions at animation frame callbacks. Memory samples every 250 ms include runtime overhead and may miss transient peaks.

For loaded layers, timed slider input through GPU completion and the first subsequent animation frame. The latter is a conservative presentation estimate, without a display sensor. Verified the submitted layer and counter for each input. A separate seam and visibility test checks geometry. Only the active plane is rebuilt. Lower layers reuse GPU ranges.

| Scene | Input | Samples | GPU median / p95 (ms) | Next frame median / p95 / max (ms) |
| --- | --- | ---: | --- | --- |
| Academy | Steps | 60 | 22.2 / 26.1 | 33.3 / 33.5 / 33.6 |
| Academy | Jumps | 40 | 22.5 / 25.7 | 33.3 / 33.9 / 35.9 |
| Academy | Reversals | 40 | 22.9 / 27.8 | 33.3 / 33.6 / 33.7 |
| Solid | Steps | 60 | 21.7 / 24.8 | 33.3 / 35.0 / 35.5 |
| Solid | Jumps | 40 | 21.4 / 25.3 | 33.3 / 34.8 / 35.1 |
| Solid | Reversals | 40 | 21.0 / 24.3 | 33.1 / 34.9 / 35.7 |

- Both averages met the navigation target, with occasional frames above 16.7 ms. None of the 280 layer changes reached 100 ms. M08 repeats this check with the finished app.
- Next, review M03 with Claude Opus 5.6 at high effort before starting M04.

### M03 · 2026-12-27 · Review corrections

- Claude Opus 5.6 at high effort requested changes to `177534f..3b1b52d`. Removed shader outlines from normal, simple and dimmed faces. Kept only the active grid, crop boundary, picked position and missing-model marker. Improved side shading and made View options distinct on hover and when open.
- Reproduced note 19 in a 15 × 9 × 11 solid house. The initial camera showed 180 background pixels in a 320 × 96 wall sample and missed a pick at X 635. Inset the atlas sampling coordinates. `seams.cjs` now sees 0 background pixels and both X 635 and X 804 pick Stone Bricks in both views.
- In `models.cjs` the crossed marker now changes from RGB (255, 255, 255) on its layer to (85, 141, 206) below it. Clicking again identifies Chiseled Stone Bricks. Hiding lower layers clears the label and the hit. Added a mesh test for the exposed ninth of a water column and verified glass and water from above and below a cut. Documented that a tall decoration stays intact on its anchor layer.
- Supplemental checks on the baseline revision used the same academy route at display scale 2. First run averaged 57.39 FPS with a 148.4 ms slowest frame and 1 step out of 140 changes over target at 150.1 ms. The repeat averaged 60 FPS with a 19.3 ms slowest frame and all 140 changes at or below 34.8 ms. Both runs had a 16.7 ms median frame and 95th percentile layer times under 35 ms. Repeat this stress check in M08.
- Reopened the full academy crop 36 times in the same page with 10 layer changes per pass. The pick at (677, 201, 1204) and map identity held. After collecting garbage, the last pass held 223 DOM nodes, 49 listeners and 36.1 MiB of Wasm memory. At passes 1, 12, 24 and 36 renderer RSS was 435, 622, 638 and 647 MiB, respectively. GPU RSS stayed between 112 and 118 MiB at those samples. This records retained process memory, without attributing the increase to a specific allocator.
- Passed 30 Rust tests, formatting, native and Wasm lint, all 13 Chrome 159 browser scripts and 87 source hashes. Recaptured the 11 original screens and added 7 for textures, simple colors, active and dimmed missing picks, loading, wrong version and preview failure. Reviewed all against the interface checks.
- Next, request a second M03 review before M04.

### M03 · 2026-12-27 · complete

- Claude Opus 5.6 at high effort reviewed `3b1b52d..5c295c3`, the prior findings, sources, tests, log and 18 synthetic screenshots. It confirmed the three corrections and the seam fix and returned **GREEN FLAG M03**. The parallel review independently verified the walls at five viewport widths. Both reviews have no outstanding blockers.
- Repeated the standard benchmark on `5c295c3`. The fluid correction added 36 exposed surfaces on the large academy crop, for 960,780 total. At scale 1, the academy averaged 60.05 FPS with a 16.7 ms median frame, 18.5 ms p95 and 20.9 ms maximum. The solid build averaged 60.01 FPS with a 16.7 ms median, 17.2 ms p95 and 18.1 ms maximum. Maximum loaded layer times were 35.2 ms for the academy and 34.2 ms for the solid build. At scale 2, the academy averaged 60.01 FPS, 18.2 ms p95 and 21.8 ms maximum with a slowest layer change of 34.1 ms.
- Checked the smaller academy building in Layers from above with lower layers visible. At cut 69 the roof showed Deepslate Brick Stairs and Deepslate Bricks. At 45 a side room exposed a Flower Pot and Stone Stairs. At 28 the base exposed Stone and Coal Ore. All 87 source hashes still matched.
- Next, add Inspect and Measure, anchor the label beside the picked block and check known spans in Harbor Gate.
