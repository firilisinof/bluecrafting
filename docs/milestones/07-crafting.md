# M07 Raw materials and crafting

**Status** Planned

**Depends on** [M06](06-extraction.md)

[Roadmap](../roadmap.md) · [Materials and recipe examples](../specifications/materials.md)

## Objective

Turn the building materials into one reproducible list of what to gather.

## Tasks

- [ ] **M07.1** Read vanilla Java 1.21 recipes from local game data. Detect cycles and missing conversions.
- [ ] **M07.2** Choose one default recipe per item with the [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes) rule. Record a default for items the rule leaves ambiguous, including interchangeable ingredients.
- [ ] **M07.3** Combine demand across the selected scope, round up to whole batches, reuse surplus and include coal for smelting.
- [ ] **M07.4** Present raw resources as a plain list with icons and totals. Recalculate after changes to the selection or layer. Mark items without a known recipe.

## Acceptance criteria

Starting with no stock, nine stone brick stairs require 20 stone. Adding two brick placements does not increase stone demand. The list shows no recipes, steps, leftovers or fuel labels.

## Verification

Test the linked recipe examples and the Harbor Gate totals. Expand stone to cobblestone plus coal. Exercise shared ingredients and reciprocal conversions. Compare a small academy region with a hand calculation for that region. Compare a plan for the full academy with the sum of plans for all its layers. Explain differences due to batch rounding and reused surplus.

## Evidence

None yet.
