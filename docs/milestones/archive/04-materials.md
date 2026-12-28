# M04 Building materials and inspection

**Status** Done

**Depends on** [M03](03-rendering.md)

[Roadmap](../../roadmap.md) · [Viewer layout](../../specifications/user-interface.md#viewer-layout) · [Materials](../../specifications/materials.md) · [Rendering](../../specifications/rendering.md)

## Objective

Tell the player what each block is and how many finished items to bring for a layer or the whole build.

## Tasks

- [x] **M04.1** Add Inspect and Measure with leading icons. Outline the picked block and show only its name beside it, including for a missing model. Hide the outline and label when clipped and restore them when visible. Measure spans in blocks.
- [x] **M04.2** Convert selected block positions into placeable items on the backend. Account for multipart objects, multiple items in one cell and supported decorative elements.
- [x] **M04.3** Open Materials on demand from the left, initially closed. In Blocks, switch between This layer and Whole build. Show a 3D block icon, name and one total per item. Omit stack breakdowns and summary counts. Preserve the states of grouped variants.
- [x] **M04.4** Flag incomplete totals and distinguish unknown item mappings from survival limitations. Identify affected blocks in the model without displaying coordinates. [M07](07-crafting.md) handles unknown recipes separately.

## Acceptance criteria

One door spanning two layers requires one door item. One double slab requires two slab items. Camera movement, clipping and dimming leave whole-build counts unchanged. Stepping layers refreshes only layer-scoped counts. A missing model still contributes its known item.

## Verification

1. On [Harbor Gate](../../specifications/materials.md#harbor-gate), inspect the upside-down stair on layer 4, step down to 3 and return. Confirm "Stone Brick Stairs" disappears and returns without an ID or coordinates. Measure a known span.
2. Open and close Materials. Check both scopes against the fixture, including layer 4's 13 bricks and 9 stairs. Repeat with an unsaved crop containing a door, double slab, differently oriented stairs, missing model and unsupported item.
3. Manually audit a small academy layer before recording its totals.

## Evidence

### M04.1 · 2026-12-27 · Inspection and measurement

- Added the approved leading icons from Figma, the pick label beside the projected cell and an independent two-click measurement. Names use the 1.21 English language file when present. Changed the older seam fixture's name expectation from Copper Block to the actual Block of Copper. Kept raw state, positions and properties in the crop.
- Ran `inspect.cjs` with the six exact Harbor Gate layers in Chrome 159 on macOS. Verified 148 positions and the expected materials by construction. Picked Stone Brick Stairs on layer 4, stepped down, returned, switched views and orbited. The name and selection disappeared at 3 and returned at 4. Measured spans of 7 and 3 blocks with 5 and 1 between the endpoints. A 3 by 4 diagonal measured 5.00 blocks between centers. Recovered the inspection after measuring, resized to 820 × 610 and cleared with Escape. Reviewed the screenshots against the Figma viewer.
- Passed 30 workspace tests, formatting and native and Wasm lint. Repeated `models.cjs`, `layers.cjs` and `seams.cjs`. The crossed missing-model marker still reads Chiseled Stone Bricks on its layer and below a cut. The model decoder test also rejects fluid level 8.
- Next, resolve placement counts on the server for the selected positions and decorations.

### M04.2 · 2026-12-27 · Selected placements

- Counted included cells and free decorations against the active crop revision on a native worker. Added [Java placement rules](../../specifications/materials.md#placement-details-for-java-121), including the exceptions in note 21. Known items survive removal of both block and item models. Grouping by item leaves the original state palette intact.
- Passed 34 workspace tests, formatting and native and Wasm lint on macOS. The table covers stacks, attached faces, multi-item cells, wall variants, plantings, cauldrons and waterlogging. Other tests cover paired objects, excluded halves, distinct frame identities, equipment, 70 bricks across two layers, cancellation and repeated diagnostic positions. The local 1.21 archive audit covered 1,062 block IDs, 35 explicit survival limitations and 0 unknown IDs. This is coverage by ID, without claiming every property combination.
- Ran `counts.cjs`, `models.cjs` and `crop.cjs` in Chrome 159. The two-layer case charged the door once on the lower layer, referred the upper half to that layer, combined a double and single slab into three, omitted chest contents and charged two stair orientations together. A missing model still cost one chiseled stone bricks item. Unresolved chunks stop extraction. A canceled crop refused a later request. All 87 source hashes matched.
- Manually audited layer 78 of the smaller academy crop (source Y 168). Read the 19 occupied positions from the packed sections separately. The roof ring had 8 deepslate bricks, with 4 polished deepslate walls at the corners and 4 andesite walls at the midpoints. Three stones lay outside the ring. No entity was anchored there. The server returned the same four totals and no notices. Whole-crop requests took 5 ms for the tower and 60 ms for the large complex, including the local request. The latter returned 253 item types and flagged barriers, budding amethyst and command blocks.
- Next, show the Blocks list, item icons and both scopes in the left panel.

### M04.2 · 2026-12-27 · Registry audit

- Verified note 22 against the local archive. Chorus plant drops fruit and has no recipe, so it now reports a survival limitation. The audit checks each counted result independently against the intact inventory model paths, except for water and lava source placements. It passed all 1,062 block IDs, with 36 explicit limitations and 0 unknown IDs. Removing the kelp item model from a disposable archive made the audit fail as intended.
- Added water source placements for kelp and seagrass cells, including the upper cell of a tall plant. All five material tests and native material lint passed.
- Next, verify Blocks against Harbor Gate in the left panel.

### M04.3 · 2026-12-27 · The Blocks list

- Implemented the left panel, initially closed. The first opening uses This layer in Layers or Whole build in Complete model. Later switches between views preserve the chosen scope. Icon batches use the viewer’s WebGPU pipeline offscreen. Each uses local inventory geometry or the game sprite for a generated item. The cache belongs to the open build.
- Ran `materials.cjs` in Chrome 159. All six Harbor Gate layers and the whole build matched the approved figures, including 13 bricks and 9 stairs on layer 4. No requests while closed. In Whole build, stepping, orbiting, clipping and switching views caused no new count request. A delayed result for 3 could not replace 4. A temporary service failure recovered on Retry. Reviewed screenshots of the layer, whole build, retry and 820 × 610 panel.
- Checked all 899 distinct carried item pictures in the Java block audit. Fixed a bare texture key in the heavy core model and inherited sprites for four waxed copper doors. The intact archive now resolves all 899 without fallback. The first `catalog.cjs` test found nonempty 64 × 64 images for all 899. Its 8-pixel minimum missed icons that disappeared at display size. See the M04 review below. The six Harbor Gate pictures have between 547 and 2,200 painted pixels each in a 64 × 64 image. Only the main canvas is visible in the DOM.
- On the academy ZIP the 98 tower rows appeared in 62 ms and all their icons in 163 ms. For the whole complex the 253 rows appeared in 130 ms and all icons in 320 ms. Neither list had missing pictures. Passed 35 Rust tests, formatting and native and Wasm lint.
- Next, distinguish survival limits and unknown mappings, then inspect affected positions in the model.

### M04.4 · 2026-12-27 · Incomplete totals and affected positions

- Added distinct reasons for unknown mappings, survival limits and split objects. Find switches to Inspect, opens the affected layer and centers the block beside the list. Next cycles without sending the full set of positions. Informational notes cover water, shaping dirt and placement on a lower layer.
- Ran `notices.cjs` in Chrome 159 on macOS. Verified a missing mapping, both bedrock locations and wraparound, recovery after a failed lookup, no coordinates in the viewer, one upper-door reference, a split half charged once with a warning and an empty layer. Removed both models for Chiseled Stone Bricks in a test copy. The crossed block still had a name, a picture and a count of one.
- Addressed note 24. Removed the repeated heading. Kept the prior rows while a count is in flight, disabled location actions and showed Updating after 150 ms. Checked that failed counts remove old rows, late results cannot replace current ones and failed icons can retry independently of the visible totals.
- Passed 35 Rust tests, formatting, native and Wasm lint, 18 browser scripts and the complete item model audit. Checked all 87 source hashes. Repeated the tower count and the two academy icon checks. Reviewed the visual checklist against 29 synthetic screenshots, including the compact window, measurement states and recovery. Warning text on the blue sheet measures 7.42 to 1. No design exceptions.
- Next, review M04 with Claude Opus 5.6 at high effort before starting M05.

### M04.4 · 2026-12-27 · First review and notice layout

- Claude Opus 5.6 at high effort read `d072aaf..798e94e` and 29 screens. It requested a correction to the Glass Pane picture and the icon check. The original catalogue test accepted ten pixels on each of 17 panes and twenty on Iron Bars. A second check at the 30 px display size found zero on panes and two on the bars. This blocks M04.3 until fixed.
- Addressed note 25 and the compact layout finding. Both disclosures start closed. Only incomplete totals appear above the items. Placement notes follow the last item. Five complete rows are visible at 820 × 610 with the warning present. Retested both sections, their Find actions and the upper-door reference. The whole complex now reads 1,315,662 Stone. Located all nine notices at the expected layers without changing the scope. Independent clicks on the barrier, budding amethyst and command block confirmed the picks.
- In a separate Chrome 159 run, 120 consecutive Harbor Gate layer changes took 195 animation frames. None showed a blank list or requested another icon.
- Next, repair the pane and bar icons, check the smallest pictures at display size and repeat the M04 gate.

### M04.3 · 2026-12-27 · Verify item pictures at display size

- Closed the blank icon defect in the first review. Connected the inventory panes and bars, showed the bed head and foot together, faced the banner and hanging flower toward the camera and gave the lever its base. Generated inventory sprites show the aquatic plants without a water cube. Gave near-black objects a lighter background while retaining their own colors.
- In Chrome 159 checked each of the 899 pictures at both 64 and 30 px. The test requires 150 painted pixels on the original and 24 at display size with at least 12 px on the longer axis. It checks the three thin cases separately. Glass Pane now covers 86 pixels at 30 px. Orange Stained Glass Pane covers 221 and Iron Bars 151. All three span 14 × 22. The smallest were Torch and Soul Torch at 2 × 16 with 32 pixels apiece. Kelp and Seagrass occupy 256 and 208, distinct from the 452 of the water source.
- I missed two texture errors when I reviewed the 30 px sheet. The coverage test only measured area and span. See the second review below. Reran the item registry audit, the catalog, models and notices scripts, all 35 Rust tests and both lint targets.
- Next, repeat the M04 review with Claude Opus 5.6 at high effort before starting M05.

### M04.4 · 2026-12-27 · Long labels in the compact viewer

- Found four long names partially behind the open Materials panel at 820 × 610. Infested Chiseled Stone Bricks overlapped by 27 px. The label now uses the space beside the panel, wraps and stays 12 px inside the window. Added this case to the synthetic location check.
- Passed the full 18-script run at `d9d8a36`. Rechecked the four long names, the counts, notice, inspection and model cases in Chrome 159 plus Wasm lint after the wrap change. Reviewed the compact screenshot.
- Next, repeat the M04 gate.

### M04.3 · 2026-12-27 · Java colors and closed containers

- Verified both issues in note 27 in the shared model code. Replaced the catch-all for leaves with explicit assignments, kept cherry pink and restored grass, water and stem colors. Corrected the overlapping shulker base and lid, including the missing-facing default for inventory pictures. Rebuilt and reviewed the contact sheet.
- Resolved all referenced models in the local archive, including weighted and multipart alternatives. Of 1,062 block IDs, 29 reference a tint index. All have an assigned color or an explicit decision to use the texture without a tint. This still uses representative foliage, grass and water colors, without per-biome variation. Tested three stem ages and the mature attachment.
- The archive audit verified 17 upright shulker box pictures. In Chrome 159 checked the same box facing all six ways and a second color. Found 0 blue background pixels in the projected row and picked all six boxes. Verified cherry, fern and mature stem colors by sampling the front view. Reviewed the upper view and item list, including blue water in the cauldron.
- Next, verify recovery when the chosen game archive is no longer available and repeat the M04 gate.

### M03.1 · 2026-12-27 · Missing archive during the M04 review

- Followed up on note 27. If a selected archive has moved or cannot be read, the message asks for the Minecraft 1.21 client JAR again. Storage errors explain where to check permissions and space. The screen omits the underlying operating system message and path.
- Repeated `game.cjs` in Chrome 159 with a missing file, then an unsupported version and a valid one at the same path. Back retained the crop. Cancel, offline restart and damaged-cache recovery still passed.
- Next, repeat the M04 gate.

### M04.3 · 2026-12-27 · Head and chest textures

- The second Opus 5.6 review at high effort accepted the first corrections but required changes at `642f812`. Dragon Head showed a dark band, and closed chests showed the underside of the lid. Both problems affected the model and inventory pictures.
- Checked the local textures. Gave the dragon and piglin separate head geometry, including the snout, eyes, horns or ears. The dragon jaw is static. The other five use the standard skull layout. Corrected the chest face order, closed lids, latches and both halves of a double chest.
- Used `containers.cjs` with Chrome 159 to inspect and pick all seven standing and seven wall-mounted heads. The two eyes had 130 and 135 purple pixels in the front view. The 30 px picture retained 349 pixels including 8 purple ones. Top samples for Chest, Trapped Chest and Ender Chest were RGB (169, 115, 37), (169, 115, 37) and (46, 65, 68). Both double lids met without a gap. Picked both sides of each latch. Reviewed the front, angle, top, item and wall captures and the new 899-item sheet.
- Next, verify the remaining notice and small icon suggestions and repeat the M04 review.

### M04.4 · 2026-12-27 · Placement notes between layers

- Addressed the three other suggestions from the second review. An open disclosure now stays open through a layer change. Reopening Materials resets both groups. The redstone wire fixture now has all four connection states and its original color. Very small dark items such as Melon Seeds get the same lighter backing as black blocks.
- In Chrome 159 checked that Placement notes stayed open after following an upper-door reference to the layer below, then closed with the panel. Rechecked incomplete counts, retries, the redstone model and the sheet at display size. Passed 36 Rust tests, native and Wasm lint and the targeted browser cases.
- Next, repeat the complete verification run and request a new M04 decision.

### M04.3 · 2026-12-27 · Java block entities

- Opus 5.6 at high effort gave a green flag at `b16f88b` after inspecting 27 of 43 screenshots and the two changes since `642f812`. Kept M04 open for note 29. I confirmed repeated pillows on bed sides, missing bell bodies and gaps on both sides of decorated pots.
- Fixed all three and used the original textures for chains, hanging sign bars, banner poles and books. Imported the four pot sherds without the contents. Documented the [static block entity coverage](../../specifications/rendering.md#java-121-block-entities), including the unsupported transient moving piston, which remains identifiable by name. Also covered the optional rotated double chest check.
- Ran `furniture.cjs` in Chrome 159 on macOS and reviewed 10 new shots. Picked the gold body in all four mounts, the outer edges and upper rim of both pots, both books and both sides of the east-facing latch. The blanket and single pillow gave RGB (53, 77, 158) and (244, 244, 244). The heart differed from the plain pot. Checked three painted faces and two pots in the list. The 42 diamonds inside the pot were absent. Both halves of the bed count once together.
- Passed 37 Rust tests, native and Wasm lint and the 899-picture coverage check. Repeated the hand-counted tower layer and the academy icon run. All 98 and 253 pictures loaded in 176 and 368 ms.
- Next, repeat all checks and have Opus review the additional corrections before closing M04.

### M04.3 · 2026-12-27 · Verify the four decorated pot faces

- Opus 5.6 at high effort accepted the block entity shapes at `3862a65` and requested a change to the sherd directions. Confirmed the reversal independently with JDK 21 `javap`, the verified client and its matching official mappings. Checked `DecoratedPotBlock.getStateForPlacement`, `DecoratedPotRenderer.createSidesLayer`, `render` and `PotDecorations`. Placement stores the horizontal direction directly. The renderer applies 180 degrees minus the direction's Y rotation, with the unrotated front at Z 15. The front therefore faces the player. This was a static reference check. No Minecraft session or account was used.
- Reversed all four pattern assignments. Unavailable patterns now leave only that side plain. Malformed cosmetic lists no longer block a whole chunk. The Rust test checks preservation and malformed data. The furniture case checks three working sides after a missing texture and still omits the inventory.
- Tested four distinct patterns on north- and east-facing pots in Chrome 159. The new `pots.cjs` check compares a point per texture pixel after shading. All 1,792 samples across eight sides matched within two levels per channel. Reviewed all four angles and recaptured the furniture cases.
- Next, repeat verification and the M04 review.

### M04 · 2026-12-27 · Complete

- Claude Opus 5.6 at high effort gave **GREEN FLAG M04** at `93889ff`. It checked the direction transform, observed pixel comparisons and eight updated captures against the visual rules. The tracking reviewer closed note 29. No outstanding blocking findings. Kept the JDK reference in the private review folder. Checked the linked direction report alongside that reference.
- At this revision, formatting, native and Wasm lint, 37 Rust tests, the separate client model test, 22 Chrome scripts and the local placement audit passed. All 899 item pictures passed the coverage checks, and all 87 original file hashes matched. The remaining rendering and placement limits are in the specifications.
- Next, M05.1 adds single-block decisions and versioned local saves.
