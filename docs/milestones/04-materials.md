# M04 Building materials and inspection

**Status** Planned

**Depends on** [M03](03-rendering.md)

[Roadmap](../roadmap.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Materials](../specifications/materials.md) · [Rendering](../specifications/rendering.md)

## Objective

Tell the player what each block is and how many finished items to bring for a layer or the whole build.

## Tasks

- [ ] **M04.1** Add Inspect and Measure with leading icons. Outline the picked block and show only its name beside it, including for a missing model. Hide the outline and label when clipped and restore them when visible. Measure spans in blocks.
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

None yet.
