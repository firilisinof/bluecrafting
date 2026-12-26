# M07 Raw materials and crafting

**Status** Planned

**Depends on** [M06](06-extraction.md)

[Roadmap](../roadmap.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Materials and recipe examples](../specifications/materials.md)

## Objective

Turn the building materials into one reproducible list of what to gather.

## Tasks

- [ ] **M07.1** Read vanilla Java 1.21 recipes from local game data. Detect cycles and missing conversions.
- [ ] **M07.2** Use [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes) defaults even if another recipe costs less. Prefer the crafting table over the stonecutter and the furnace for smelting. Record remaining tie-breaks, including interchangeable ingredients.
- [ ] **M07.3** Combine demand across the selected scope, round up to whole batches, reuse surplus and include coal for smelting.
- [ ] **M07.4** Add Raw resources beside Blocks in the existing Materials panel. Keep the same scope when switching tabs. Show only a 3D icon, name and total per row. Use `?` in place of an unknown recipe's total. Recalculate when membership or the requested layer changes.

## Acceptance criteria

Starting with no stock, nine stone brick stairs require 20 stone. Adding two brick placements does not increase stone demand. Coal appears as an ordinary resource. The player sees no recipe controls, steps, leftovers or fuel labels.

## Verification

1. Switch tabs for each [Harbor Gate layer](../specifications/materials.md#harbor-gate) and the whole build. Check the combined plan uses 16 coal while separate layers sum to 18. Change the selection and confirm the totals refresh.
2. Expand stone to cobblestone plus coal. Exercise shared ingredients, reciprocal conversions and an unknown recipe. Confirm the question mark leaves known rows intact.
3. Check a small academy region by hand. Compare the full academy plan with the sum of layer plans. Record differences from rounding and surplus reuse in the evidence.

## Evidence

None yet.
