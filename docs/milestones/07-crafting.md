# M07 Raw materials and crafting

**Status** In progress

**Depends on** [M06](06-extraction.md)

[Roadmap](../roadmap.md) · [Viewer layout](../specifications/user-interface.md#viewer-layout) · [Materials and recipe examples](../specifications/materials.md)

## Objective

Turn the building materials into one reproducible list of what to gather.

## Tasks

- [x] **M07.1** Read vanilla Java 1.21 recipes from local game data. Detect cycles and missing conversions.
- [x] **M07.2** Use [D15](../decisions/README.md#d15-show-raw-totals-from-default-recipes) defaults even if another recipe costs less. Prefer the crafting table over the stonecutter and the furnace for smelting. Record remaining tie-breaks, including interchangeable ingredients.
- [ ] **M07.3** Combine demand across the selected scope, round up to whole batches, reuse surplus and include coal for smelting.
- [ ] **M07.4** Add Raw resources beside Blocks in the existing Materials panel. Keep the same scope when switching tabs. Show only a 3D icon, name and total per row. Use `?` in place of an unknown recipe's total. Recalculate when membership or the requested layer changes.

## Acceptance criteria

Starting with no stock, nine stone brick stairs require 20 stone. Adding two brick placements does not increase stone demand. Coal appears as an ordinary resource. The player sees no recipe controls, steps, leftovers or fuel labels.

## Verification

1. Switch tabs for each [Harbor Gate layer](../specifications/materials.md#harbor-gate) and the whole build. Check the combined plan uses 16 coal while separate layers sum to 18. Change the selection and confirm the totals refresh.
2. Expand stone to cobblestone plus coal. Exercise shared ingredients, reciprocal conversions and an unknown recipe. Confirm the question mark leaves known rows intact.
3. Check a small academy region by hand. Compare the full academy plan with the sum of layer plans. Record differences from rounding and surplus reuse in the evidence.

## Evidence

### M07.1 · 2026-12-28 · Read the local recipe book and isolate cycles

- Read the recipe JSON and nested item tags from the existing 1.21 cache. The parser preserves repeated slots, alternatives, output counts and methods. It rejects missing and recursive tags, bad shapes, empty inputs and invalid yields. Dynamic recipes cannot supply fixed quantities by themselves.
- Ran `cargo test --locked -p materials audit_client_recipes -- --ignored --nocapture` against the local Java 1.21 client. Of 1,290 records, 1,258 were fixed recipes for 837 outputs and 32 were dynamic. All fixed inputs and outputs, including alternatives from tags, resolved to items. No invalid records. Checked the stone, brick and stair inputs against the [linked 1.21 recipes](../specifications/materials.md#verification-cases).
- A first traversal missed one member of two intertwined cycles. Used two passes over the chosen conversions and compared with reachability for all 512 directed graphs on three nodes. Tests distinguish a missing conversion, an explicit gathering stop and a cycle. They check that all consumers come before shared ingredients. Formatting, all 69 workspace tests, native and WebAssembly Clippy and the diff check passed.
- Next, choose one default for each output and document interchangeable ingredients and ties.

### M07.2 · 2026-12-28 · Choose one default per output

- Documented [gathering stops, defaults and remaining ties](../specifications/materials.md#choosing-a-conversion). Tested reversed ordering and a more productive stonecutter recipe. The table still wins. The choices use the furnace for raw metals and kelp, ingots for nuggets, white wool to start other colors, plain sandstone for slabs and stairs, and oak for interchangeable wood.
- Both local client recipe audits passed. The intact Java 1.21 archive gave 358 gathering stops and 850 conversions including the in-world and special cases. Every chosen fixed batch matched a valid set of recipe slots and yield. No unresolved cycles, invalid IDs or missing ingredients. Repeated the full block mapping audit. Of 899 distinct placement items, only chipped and damaged anvils lack a predictable conversion. Both remain unknown.
- The gathering rules are assumptions about how to obtain materials. The app has no data on the popularity of individual recipes. Formatting, 71 workspace tests, native and WebAssembly Clippy, the two archive tests and the diff check passed.
- Next, combine demand, round batches and pool furnace fuel across the selected scope.
