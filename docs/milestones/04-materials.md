# M04 Building materials and inspection

**Status** Planned

**Depends on** [M03](03-rendering.md)

[Roadmap](../roadmap.md) · [Materials](../specifications/materials.md) · [Rendering](../specifications/rendering.md)

## Objective

Tell the player what to place, where to place it and how many finished items to bring for a layer or the full selection.

## Tasks

- [ ] **M04.1** Show the selected block's name, position and placement properties. Support measuring between blocks and displaying the structure's dimensions.
- [ ] **M04.2** Convert selected block positions into placeable items on the backend. Account for multipart objects, multiple items in one cell and supported decorative elements.
- [ ] **M04.3** Show quantities and stack breakdowns for the full selection and active layer. Keep the placement data available when grouping variants.
- [ ] **M04.4** Distinguish unknown conversions and survival limitations from known requirements. Report affected positions.

## Acceptance criteria

One door spanning two layers requires one door item. One double slab requires two slab items. Changing the viewing angle or dimming lower layers leaves quantities unchanged. A layer change refreshes the scoped counts.

## Verification

Compare an unsaved, hand-counted crop with the totals in the complete model and layer views. Check both door halves, stack boundaries, differently oriented stairs and an unsupported item. Verify dimensions and a measured span against known coordinates. Manually audit a small academy layer before recording its totals.

## Evidence

None yet.
