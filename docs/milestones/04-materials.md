# M04 Building materials and inspection

**Status** In progress

**Depends on** [M03](03-rendering.md)

[Roadmap](../roadmap.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Materials](../specifications/materials.md) · [Rendering](../specifications/rendering.md)

## Objective

Tell the player what each block is and how many finished items to bring for a layer or the whole build.

## Tasks

- [x] **M04.1** Add Inspect and Measure with leading icons. Outline the picked block and show only its name beside it, including for a missing model. Hide the outline and label when clipped and restore them when visible. Measure spans in blocks.
- [ ] **M04.2** Convert selected block positions into placeable items on the backend. Account for multipart objects, multiple items in one cell and supported decorative elements.
- [ ] **M04.3** Open Materials on demand from the left, initially closed. In Blocks, switch between This layer and Whole build. Show a 3D block icon, name and one total per item. Omit stack breakdowns and summary counts. Preserve the states of grouped variants.
- [ ] **M04.4** Flag incomplete totals and distinguish unknown item mappings from survival limitations. Identify affected blocks in the model without displaying coordinates. [M07](07-crafting.md) handles unknown recipes separately.

## Acceptance criteria

One door spanning two layers requires one door item. One double slab requires two slab items. Camera movement, clipping and dimming leave whole-build counts unchanged. Stepping layers refreshes only layer-scoped counts. A missing model still contributes its known item.

## Verification

1. On [Harbor Gate](../specifications/materials.md#harbor-gate), inspect the upside-down stair on layer 4, step down to 3 and return. Confirm "Stone Brick Stairs" disappears and returns without an ID or coordinates. Measure a known span.
2. Open and close Materials. Check both scopes against the fixture, including layer 4's 13 bricks and 9 stairs. Repeat with an unsaved crop containing a door, double slab, differently oriented stairs, missing model and unsupported item.
3. Manually audit a small academy layer before recording its totals.

## Evidence

### M04.1 · 2026-12-27 · Inspection and measurement

- Added the approved leading icons from Figma, the pick label beside the projected cell and an independent two-click measurement. Names use the 1.21 English language file when present. Changed the older seam fixture's name expectation from Copper Block to the actual Block of Copper. Kept raw state, positions and properties in the crop.
- Ran `inspect.cjs` with the six exact Harbor Gate layers in Chrome 159 on macOS. Verified 148 positions and the expected materials by construction. Picked Stone Brick Stairs on layer 4, stepped down, returned, switched views and orbited. The name and selection disappeared at 3 and returned at 4. Measured spans of 7 and 3 blocks with 5 and 1 between the endpoints. A 3 by 4 diagonal measured 5.00 blocks between centers. Recovered the inspection after measuring, resized to 820 × 610 and cleared with Escape. Reviewed the screenshots against the Figma viewer.
- Passed 30 workspace tests, formatting and native and Wasm lint. Repeated `models.cjs`, `layers.cjs` and `seams.cjs`. The crossed missing-model marker still reads Chiseled Stone Bricks on its layer and below a cut. The model decoder test also rejects fluid level 8.
- Next, resolve placement counts on the server for the selected positions and decorations.
