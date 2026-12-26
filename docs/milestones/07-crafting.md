# M07 Raw materials and crafting

**Status** Planned

**Depends on** [M06](06-extraction.md)

[Roadmap](../roadmap.md) · [Materials and recipe examples](../specifications/materials.md)

## Objective

Turn a placement list into a reproducible gathering and crafting plan. Explain how recipe choices, batches and leftovers change the totals.

## Tasks

- [ ] **M07.1** Read vanilla Java 1.21 recipes and ingredient alternatives from local game data. Detect cycles and missing conversions.
- [ ] **M07.2** Prefer resource-efficient methods. Let players change recipes, choose interchangeable ingredients and stop at directly gathered materials.
- [ ] **M07.3** Combine demand across the selected scope, round up to whole batches, reuse surplus and report fuel separately.
- [ ] **M07.4** Present finished items, raw resources and expandable crafting steps. Recalculate after changes to the selection, layer or recipe choices.

## Acceptance criteria

Starting from stone with no stock, nine stone brick stairs require nine stone at a stonecutter or 20 stone through crafting tables. The table route leaves two bricks and three stairs. Adding two brick placements consumes the spare bricks without increasing stone demand.

## Verification

Test both routes against the linked recipe examples. Expand stone to cobblestone plus fuel and collapse it again. Exercise shared ingredients, reciprocal conversions and overlapping parts. Compare a small academy region with a hand calculation for that region. Compare a plan for the full academy with the sum of plans for all its layers. Explain differences due to batch rounding and reused surplus.

## Evidence

None yet.
