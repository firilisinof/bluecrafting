# M07 Raw materials and crafting

**Status** Done

**Depends on** [M06](06-extraction.md)

[Roadmap](../../roadmap.md) · [Viewer layout](../../specifications/user-interface.md#viewer-layout) · [Materials and recipe examples](../../specifications/materials.md)

## Objective

Turn the building materials into one reproducible list of what to gather.

## Tasks

- [x] **M07.1** Read vanilla Java 1.21 recipes from local game data. Detect cycles and missing conversions.
- [x] **M07.2** Use [D15](../../decisions/README.md#d15-show-raw-totals-from-default-recipes) defaults even if another recipe costs less. Prefer the crafting table over the stonecutter and the furnace for smelting. Record remaining tie-breaks, including interchangeable ingredients.
- [x] **M07.3** Combine demand across the selected scope, round up to whole batches, reuse surplus and include coal for smelting.
- [x] **M07.4** Add Raw resources beside Blocks in the existing Materials panel. Keep the same scope when switching tabs. Show only a 3D icon, name and total per row. Use `?` in place of an unknown recipe's total. Recalculate when membership or the requested layer changes.

## Acceptance criteria

Starting with no stock, nine stone brick stairs require 20 stone. Adding two brick placements does not increase stone demand. Coal appears as an ordinary resource. The player sees no recipe controls, steps, leftovers or fuel labels.

## Verification

1. Switch tabs for each [Harbor Gate layer](../../specifications/materials.md#harbor-gate) and the whole build. Check the combined plan uses 16 coal while separate layers sum to 18. Change the selection and confirm the totals refresh.
2. Expand stone to cobblestone plus coal. Exercise shared ingredients, reciprocal conversions and an unknown recipe. Confirm the question mark leaves known rows intact.
3. Check a small academy region by hand. Compare the full academy plan with the sum of layer plans. Record differences from rounding and surplus reuse in the evidence.

## Evidence

### M07.1 · 2026-12-28 · Read the local recipe book and isolate cycles

- Read the recipe JSON and nested item tags from the existing 1.21 cache. The parser preserves repeated slots, alternatives, output counts and methods. It rejects missing and recursive tags, bad shapes, empty inputs and invalid yields. Dynamic recipes cannot supply fixed quantities by themselves.
- Ran `cargo test --locked -p materials audit_client_recipes -- --ignored --nocapture` against the local Java 1.21 client. Of 1,290 records, 1,258 were fixed recipes for 837 outputs and 32 were dynamic. All fixed inputs and outputs, including alternatives from tags, resolved to items. No invalid records. Checked the stone, brick and stair inputs against the [linked 1.21 recipes](../../specifications/materials.md#verification-cases).
- A first traversal missed one member of two intertwined cycles. Used two passes over the chosen conversions and compared with reachability for all 512 directed graphs on three nodes. Tests distinguish a missing conversion, an explicit gathering stop and a cycle. They check that all consumers come before shared ingredients. Formatting, all 69 workspace tests, native and WebAssembly Clippy and the diff check passed.
- Next, choose one default for each output and document interchangeable ingredients and ties.

### M07.2 · 2026-12-28 · Choose one default per output

- Documented [gathering stops, defaults and remaining ties](../../specifications/materials.md#choosing-a-conversion). Tested reversed ordering and a more productive stonecutter recipe. The table still wins. The choices use the furnace for raw metals and kelp, ingots for nuggets, white wool to start other colors, plain sandstone for slabs and stairs, and oak for interchangeable wood.
- Both local client recipe audits passed. The intact Java 1.21 archive gave 358 gathering stops and 850 conversions including the in-world and special cases. Every chosen fixed batch matched a valid set of recipe slots and yield. No unresolved cycles, invalid IDs or missing ingredients. Repeated the full block mapping audit. Of 899 distinct placement items, only chipped and damaged anvils lack a predictable conversion. Both remain unknown.
- The gathering rules are assumptions about how to obtain materials. The app has no data on the popularity of individual recipes. Formatting, 71 workspace tests, native and WebAssembly Clippy, the two archive tests and the diff check passed.
- Next, combine demand, round batches and pool furnace fuel across the selected scope.

### M07.3 · 2026-12-28 · Plan the complete scope and replay production

- The server now counts both lists in one worker from one confirmed selection. Resolve shared demand before rounding a product to whole batches. Add one coal for each eight smelts, rounded up after combining all furnace work. Missing and cyclic conversions remain unknown. Checked arithmetic also prevents a corrupt recipe from wrapping a large total into a smaller number.
- Ran `check_plan` with the Java 1.21 archive. An inventory simulation consumed exactly the listed supplies on 2,550 individual requests, then all 850 products together in both orders. Nine stone brick stairs consumed 20 cobblestone and 3 coal with 3 stairs and 2 bricks left. Adding 2 placed bricks used that surplus. The 74 workspace tests, both Clippy checks, formatting and the diff check passed.
- In Chrome 159 on the M1 Max, resources.cjs checked the tower at Y 168. Eight deepslate bricks and four polished walls need 14 polished deepslate, so four batches use 16 cobbled deepslate. Four andesite walls need one batch of 6 andesite. Three stone need 3 cobblestone and 1 coal. All four totals matched the 19 hand-counted positions.
- Compared the complex at X 577 to 761, Z 1,094 to 1,299, Y 70 to 319. For the entire rectangle the combined vs separate layer plans used 1,374,181 vs 1,375,606 cobblestone and 173,317 vs 173,951 coal. The 253 item types expanded to 94 resources.
- After detection, saved the unedited proposal and restarted without either input. All 252 item types, 93 resources and notices matched. The combined plan used 173,374 vs 174,799 cobblestone, 26,166 vs 27,184 andesite, 13,355 vs 18,923 clay balls and 23,193 vs 23,828 coal. Of that combined coal, 20,804 covers 166,425 smelts. Pooling batches and furnace capacity lowered 33 resource totals in each comparison. The others stayed equal. The combined results matched a separate calculation for seven sampled resources.
- Both runs replayed all 502 reports with no unused or missing raw supplies. Counts, Materials and the existing offline round trip also passed. All 87 source hashes matched. These are supply estimates for the selected positions, including any selection mistakes.
- Next, add Raw resources to Materials and check the approved rows, scopes and recovery cases.

### M07.4 · 2026-12-28 · Show both lists for the same scope

- Checked the [Raw resources frames](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=36-3675) and all 12 layer and scope states in Chrome 159 on the M1 Max. Each tab switch kept the requested scope without another count. Harbor Gate took 138 cobblestone and 16 coal together, 146 and 18 separately. The camera, lower layers and complete view did not change whole-build totals.
- Removed all 22 positions on layer 4. That layer became empty and the whole build fell to 110 cobblestone and 13 coal. Undo restored the original figures. Tested out-of-order counts and picture errors, Retry, returning focus on Escape, tab navigation and scrolling with the keyboard. Fixed a double progress message after switching tabs during a slow count.
- Removed the Chiseled Stone Bricks model and all recipes for it in a temporary data copy. Saw a crossed placeholder and one accessible `?` for the whole build and layer 6. The mark disappeared on layer 5. All known totals stayed unchanged. Of 245 distinct raw or unresolved rows in the registry check, only the two worn anvils had unknown quantities. All pictures passed the size checks at 64 and 30 px.
- Checked grouped quantities on a saved smithy, including 2,196 raw copper, 1,106 cobblestone and 92 spruce logs. The test originally read grouped strings as numbers. Corrected it to check the actual displayed strings. The reopened offline academy matched all 93 names, pictures and formatted totals at 820 px. Exposed scrollbars in the test browser and gave long lists a visible thumb with room beside the numbers. Checked the panel at 820 × 610 and 1,440 × 900. Formatting, all 74 workspace tests, native and WebAssembly Clippy and the diff check passed.
- Next, finish the visual and regression checks and request the M07 review.

### M07.2 · 2026-12-28 · Check gathering beyond the block registry

- Compared the local item models and language entries with the gathering rules and conversion outputs. A rabbit's foot belongs to the rabbit loot table in the Java 1.21 archive. The block registry audit missed it because it can appear in a frame without being a placeable block.
- A new two-layer placement test first reported an unknown amount for the foot. Added the gathering rule. The combined and separate lists now charge one on its layer and keep the written book on the other layer unknown. The archive audit found 359 gathering rules and 850 conversions, with no cycles, missing ingredients or invalid IDs. All 75 workspace tests, formatting, native and WebAssembly Clippy and the diff check passed.
- Next, verify the full suite at this revision and request the M07 review.

### M07.4 · 2026-12-28 · Check long lists and gathered items

- Reproduced two problems in Chrome 159 on the M1 Max. Coal always came last among known amounts, as in the Harbor Gate frames. That left 23,193 coal at row 93 in the saved academy. The requested scope also inherited a scroll offset of 9,107 pixels from the previous list in a two-layer registry sample.
- Both lists now sort every total from largest to smallest. Unknown amounts come last. The [example](../../specifications/materials.md#harbor-gate) records the difference in order. The reopened academy starts with 173,374 cobblestone, 26,166 andesite and 23,193 coal. The tab, layer scope and whole-build scope each start at the top after a switch. Stepping from layer 1 to 2 kept a 200 px offset. Verified all 93 academy rows and reran the separate layer plans, Harbor Gate, smithy, missing recipe and registry checks.
- Used a saved wall with 16 spruce planks and two frames in the browser. Saw 4 spruce logs, 2 oak logs, 2 leather, 1 rabbit's foot and an unknown written book. Verified each layer separately. The original 47 browser checks passed before the changes. The 75 workspace tests, both Clippy checks, formatting and the diff check passed after them.
- Next, repeat all checks at the revised commit and request the M07 review.

### M07.4 · 2026-12-28 · Distinguish item names from block names

- Claude Opus 5.6 at high effort requested changes on `f5895ea..82a6243`. A hay bale cost 9 Wheat Crops. Found the same wrong name at row 8, column 29 of the picture index. Reproduced it with a two-name Rust fixture and in Chrome 159 on the M1 Max. Of six keys with both a block and an item name in the local English language file, only wheat has different names.
- The two supply lists now prefer the item name. Picks and warnings keep the block name. Checked 9 Wheat from one bale alongside 12 Wheat Seeds from 12 growing plants. The inspected plant still read Wheat Crops. The rebuilt picture index reads Wheat and Wheat Seeds side by side.
- Addressed both optional comments. Added 12 px below a picture failure and checked the gap above the first row in both lists. Added the framed drop and unknown book to the browser suite alongside framed Wheat. Verified all three names and quantities for the whole wall and both occupied frame layers. Reviewed the new screenshots. No visual exceptions.
- Formatting, all 76 workspace tests, native and WebAssembly Clippy, the diff check and the Harvest, Missing-recipe, Materials and Catalog browser checks passed.
- Next, repeat the affected cases and ask for the M07 re-review.

### M07 · 2026-12-28 · Complete

- Claude Opus 5.6 at high effort reviewed `f5895ea..82a6243`, including all 44 original captures and four sheets. Its second review of `82a6243..c71fdf4` checked the wheat fix, both optional changes, all four updated sheets and eight full-size images. It returned **GREEN FLAG M07**. No remaining findings or visual exceptions.
- All 47 browser checks passed on the first review revision. On the final revision, 76 workspace tests, all three client archive checks, formatting, native and WebAssembly Clippy, the diff check and ten affected browser scripts including Harvest passed. Checked all 899 item pictures. Both sets of 251 academy reports replayed exactly and all 87 source hashes matched. A separate local test switched tabs and scopes while scrubbing 160 times. After 172 delayed replies and ten reopenings the final rows and pictures matched every time.
- The raw amounts use fixed gathering assumptions, no starting stock and the requested membership. They do not account for existing supplies. A missing conversion remains visible as `?`.
- Next, profile large scenes in M08.3. The placement tasks M08.1 and M08.2 were withdrawn.
