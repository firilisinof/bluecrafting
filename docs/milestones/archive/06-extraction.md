# M06 Assisted extraction and correction tools

**Status** Done

**Depends on** [M05](05-library.md)

[Roadmap](../../roadmap.md) · [Extractor layout](../../specifications/user-interface.md#library-and-extractor-layout) · [Extraction](../../specifications/extraction.md) · [Blueprint format](../../specifications/blueprint-format.md)

## Objective

Help the player separate construction from terrain, inspect ambiguous areas and recover from mistakes.

## Tasks

- [x] **M06.1** Run terrain detection on the backend within the footprint. Test floor continuity across neighboring columns and section boundaries. Report progress, allow cancellation and keep manual selection usable if detection fails or is skipped.
- [x] **M06.2** Include construction and uncertain blocks. Mark uncertainty with hatched outlines. Terrain toggles a dimmed view of excluded blocks. Support cross sections.
- [x] **M06.3** Add Wand, Brush and Box, plus polygon footprints and material filters. Implement all four [wand modes](../../specifications/extraction.md#selection-tools), directional constraints, bounded preview and a visible limit warning.
- [x] **M06.4** Follow the tools with Add or Remove, then Undo and Redo. Put icons before tool, mode, history and Terrain labels. Group each stroke or operation into one edit. Allow clearing an override and preserve remaining corrections across detection and saves.

## Acceptance criteria

Terrain and cuts leave membership and material totals unchanged. The wand respects bounds and distinguishes block type from exact state. Manual decisions override suggestions. Clearing a decision restores the suggestion. A player can restore a basement block from the saved volume.

## Verification

1. Compare missed construction and retained terrain with [M00.4](00-foundation.md#evidence), including its 16 missed basement blocks out of 96. Exercise a grass courtyard, cliff and buried room.
2. Remove cliff blocks, show Terrain, restore the foundation and undo and redo several edits. Use Brush and Box outside the prototype's fixed targets. Check wand limits and opposite stair facings. Clear an override, rerun detection, then cancel another pass and check the prior result.
3. Audit a section of the academy, record corrections and verify identical selections after reopening without the source.

## Evidence

### M06.1 · 2026-12-28 · Floor continuity and cancelable terrain detection

- Checked the local Rust detector on the original M00.4 labels at three origins. The result was identical across positive and negative chunk and section seams. Missed construction fell from 16/234 to 0/234. All 72 foundation blocks and all 66 wall or stair blocks stayed included.
- Basement misses fell from 16/96 to 0/96. The 36 floor positions stayed uncertain.
- Retained terrain fell from 37/768 to 1/768 on the cliff and from 54/1,008 to 18/1,008 on the ground. All 19 stayed uncertain. This is a controlled comparison, not a measure of accuracy on the academy.
- Rust tests kept the grass, tree and walkway in a courtyard. They checked overrides, walls outside the footprint, free and attached details, entirely solid crops and cancellation in all three phases. Formatting, workspace tests, native and WebAssembly Clippy and the diff check passed.
- Chrome 159 on the M1 Max passed terrain.cjs with the 2,010 occupied cells, preview totals, manual start, Skip, Cancel, a delayed start and result, failure, manual correction and retry. Preview and saves still worked with detection disabled. Captures include the map choice, progress, failure, revealed terrain and 820 × 610 layout.
- A natural stone room can still blend into a hill. The player can keep the full crop and restore excluded positions. The academy audit and the two types of hatching remain to check.
- Next, distinguish uncertain edges from removed faces, then check cuts against the full selection.

### M06.2 · 2026-12-28 · Uncertain edges and three-axis cross sections

- Chrome 159 passed sections.cjs, terrain.cjs and layers.cjs. On neighboring calcite and deepslate, uncertainty put 70 gold samples per face near the edges, none in the center. Red marks crossed both excluded centers (670 and 673 samples). The first fixture used a deepslate state with no axis. The crossed placeholder exposed that error. Correcting it to axis Y supplied the intended texture.
- Picked an enclosed block through the Z section. Checked horizontal and vertical cuts, negative coordinates, keyboard movement, clamping, Show below, Terrain, section state on return from Preview and the full guide and thumbnail after saving with a cut active. All selection bytes and totals stayed identical across view changes. No marks appeared on the card. Reviewed 1,440 × 900 and 820 × 610 captures. Narrowed the hatch band at small scales.
- Rust tests checked both sides of the vertical sections across spatial chunks. The workspace tests, WGSL compilation, formatting and native and WebAssembly Clippy passed. Sections operate on anchors for decorations. Only Y sections offer context below the cut.
- On the academy, review identified substantial natural stone retained over caves and plants without ground. Check those cases against hand labels before closing the milestone.
- Next, add polygon footprints, filters, Wand, Brush and Box. First refine the terrain comparison over caves and around planted ground.

### M06.1 · 2026-12-28 · Check cave roofs, walls and vegetation

- Labeled ten areas on the original academy section at Z 1,199 before examining individual suggestions. The initial result missed 31/616 construction blocks and retained 274/2,401 terrain blocks. It lost thin supports and kept most stone over the cave. The section includes the grass edges of the path in the build.
- Added tests for a plain stone house, a suspended platform, one- and two-block walls attached to a cliff above air, a cave, outdoor plants, a planted garden and cave growth. The first run lost the stone corner and kept floating grass. The revised checks preserved the house, both walls and the platform and removed the hillside above the cave and vegetation on excluded ground. M00.4 still had 0/96 basement misses, 0/138 other misses and 19/1,776 retained terrain blocks at each origin.
- Chrome 159 passed academy.cjs with the full 9,527,500 positions. Detection to response took 713 ms, to displayed result 907 ms on one run. The same labels now had 0/616 missed construction. Retained terrain was 6/330 around the cave, 5/1,402 on the hill and 11/669 on the cliff, 22/2,401 combined. All 280 occupied cells on the second tower slice at X 704 from Y 136 to 180 stayed included. Revealing terrain on that section preserved all selection bytes and totals.
- This is a calibration sample. In the full crop 181,141 positions remained uncertain, including 114,855 plain stone. Construction can resemble natural ground. The app always keeps the complete crop. All workspace tests, formatting and native and WebAssembly Clippy passed.
- Next, keep distant surfaces readable and use M06.3 and M06.4 to correct the 22 retained positions and check them after reopening.

### M06.2 · 2026-12-28 · Check the distant view

- The repeated gold strokes obscured the stone texture on distant walls. Fade them in between 7 and 19 CSS pixels per block. Chrome 159 showed no gold pixels in the sampled gatehouse overview, then 10,064 close up. Its 7,834 uncertain positions stayed selected. Inspected both the full academy and the original gatehouse at fit.
- The close light and dark face samples in sections.cjs still passed. Under concurrent test load a pick label could arrive after its assertion. Wait for the expected label in the section test. The marks still appear at inspection scale and picking still reports status at every zoom.
- Next, select a polygon and test M06.3 corrections within and beyond its edges.

### M06.3 · 2026-12-28 · Polygon footprints

- Checked integer edges, local extrema, concave outlines in either winding at the world borders and malformed polygons. Chrome 159 passed footprint, crop, revisions and polygon. An L shape kept 22 of 28 planks and one of two frames in the build. All 84 crop cells and both frames stayed available. Added a gold block outside the outline, reran detection and reopened with the original inputs disconnected. The mask, override and material totals matched. An attempt to overwrite the mask failed with HTTP 422.
- Compared 820 × 610 and 1,440 × 900. On close inspection the line through block centers shaded half an included cell. Now the shading follows whole cells when zoomed in. Pan, resize and Back kept the vertices. The same 256-vertex limit and validation apply on both ends. Formatting, workspace tests, native and WebAssembly Clippy and the diff check passed.
- Next, finish M06.3 with the three tools, material filters, directional wand limits and preview.

### M06.1 · 2026-12-28 · Independent section after freezing the rules

- Kept the detector at 6e37e3c. Labeled three areas at Z 1,250 before reading their suggestions. Included the entire mixed masonry foundation, including ore, and the high walk with its grass. Excluded the natural rock. All 772 intended positions stayed and all 1,485 terrain positions were excluded.
- Added a fourth area on the same section at the sloped path. Labeled the steps and paving as construction and the soil underneath as ground. Three of the 75 construction positions were missing, all stone. Of 482 terrain positions, 34 dirt and two grass blocks stayed.
- Across this second section Chrome 159 confirmed 3/847 missed construction and 36/1,967 retained terrain. The first section still had 0/616 missed and 22/2,401 retained. These small hand selections do not predict accuracy for the whole academy.
- Next, use the M06.3 and M06.4 tools to fix the 61 disagreements, then reopen and repeat both comparisons offline.

### M06.1 · 2026-12-28 · Check sharp polygon corners

- Reproduced a column of uncertain stone at the end of an acute triangle over plain ground. Read support heights across the whole retained rectangle. Keep walls, floor spans and suggestions inside the outline. The triangle now excludes all ground while preserving every outside byte and a manual addition.
- All eight detector tests, polygon.cjs and academy.cjs passed. Neither rectangular comparison changed. This fix uses no academy labels.
- Next, preview and apply corrections under M06.3 and M06.4.

### M06.3 · 2026-12-28 · Check selection rules

- Native Rust tests used opposite stair facings and repeated states spanning sections. From the same seed, Same state found 2 positions, Same material 7, Material family 10 and Any solid block 11. Glass and stairs counted as solid. Water and grass stopped the search. A separated diagonal never joined it.
- Tested each of six directions, a horizontal section, reveal, the material filter, the limit and out-of-range values. A reverse box and a repeated brush path selected the same 23 occupied keys, including one free frame. The attached detail shared its block key. The selection remained unchanged while calculating targets.
- Next, connect the shared rules to the editor and measure corrections and history at academy scale.

### M06.4 · 2026-12-28 · Group edits and bound memory

- Replaced per-key history with two bits for each previous override in occupied groups of sixteen keys. Undo computes membership against the current suggestions. Repeating an override adds no history. A new edit after Undo clears Redo.
- Exercised mixed decisions at word boundaries, changing the suggestion under an edit, clearing and restoring all overrides. Nine successive edits of 8,388,608 positions consumed 4 MiB each. Eight whole edits fit the 32 MiB history budget. Undo and Redo restored the expected counts. The history also limits small operations to 256 steps.
- Workspace tests, formatting and native and WebAssembly Clippy passed. Chrome 159 passed saves, terrain and draft recovery using the new history.
- Next, verify grouped strokes and large boxes through the editor.

### M06.3 · 2026-12-28 · Check the limit before warning

- With eight connected matches, a limit of eight completed with no warning flag. Seven left a match out and set the flag. Separate plant bamboo from planks and keep melon and pumpkin stems separate from their fruit. Bamboo stairs still join planks. The plant test and all three tool tests passed.
- Next, preview selected faces and report truncation in the editor.

### M06.3 · 2026-12-28 · Read a visible surface

- Added a one-bit preview mask to the existing WebGPU surface pass and shared the depth-tested ID read between individual clicks and strokes. A stroke can retain the original visible surface without reading the full canvas for each point.
- Chrome 159 compiled the shader with no diagnostics. WebAssembly Clippy, sections, saves and materials passed. The two existing patterns stayed distinct with the mask off. The viewer, six layers, inventory pictures and saved preview still used the original textures.
- Next, test live mask feedback, rapid drags and cancellation through the toolbar.

### M06.3 · 2026-12-28 · Select and preview corrections

- Implemented the [Figma toolbar](https://www.figma.com/design/TYXUoeSR1KdqNNH2hR90HU/Minecraft-Blueprints?node-id=64-115) with the supplied Wand and Box icons. The active tool exposes its settings at the upper right. Kept the controls readable at 820 × 610 and 1,440 × 900. Pending targets have a temporary light rim and dark inner edge over the original textures.
- Chrome 159 on the promenade found 2 east stairs by state, all 4 stairs by material, 7 masonry positions by family and 8 solids including glass. Water and grass stopped the search. Tested direction, material filter, section, disabled Save, Cancel, invalid limits and a warning at 7 of 8 only.
- On a 1,433 px wide canvas Brush captured seven visible faces in one fast stroke and left the row behind intact. Crossing back did not change it twice. Escape and pointer cancellation left no edit. After removing two more rows, Undo restored the six faces around a gap. Filtered out planks, then cleared the stone overrides. Box by two clicks and reverse drag chose the same four positions. Typed corners included interior blocks, respected reversed signed endpoints and rejected coordinates outside a cut.
- Fixed a device retry that dropped the active tool. Chrome passed saves, sections, terrain, manage, draft, polygon, wand, brush and box. Matched the polygon timeout to the rest of the suite after an independent intermittent timeout. Formatting, workspace tests, native and WebAssembly Clippy and the diff check passed.
- Next, check grouped Add, Remove and Clear override across detection and offline reopen on the cliff house and the academy.

### M06.4 · 2026-12-28 · Restore a saved basement and correct both academy samples

- Chrome 159 on the M1 Max removed 768 cliff positions in one Box operation, including the last uncertain cliff block. Then it removed a basement floor cell and restored a ground block. Stepped back and forward through all three operations. Removed the generated input after Save. In Edit, restored the basement from the saved crop, undid and redid the change, then used Clear override to return to its uncertain suggestion. Cleared all suggestions, restored an override, detected again and stepped forward. Canceled a delayed pass and verified that its later start failed with HTTP 409. Two offline restarts matched the full crop, all 4,096 decisions and material totals.
- On the academy ZIP, detection returned in 715 ms and displayed in 907 ms. It included 294,772 positions. The whole revealed crop contained 1,711,463 occupied positions with free decorations. Box removed all of them. History used 1,357,416 bytes. Remove, Undo and Redo including two frames took 148, 131 and 133 ms respectively. Undo restored the complete proposal. These are local observations, separate from the viewer layer benchmark.
- The two hand-labeled samples needed 58 removals and 3 additions. Applied exactly those 61 corrections in 25 boxes through the signed corner fields in 3.7 seconds of automated interaction. No other selection byte changed. Reran detection and saved. After restarting with neither world nor JAR available the full crop, 9,527,516 decision bytes and all 252 material totals matched. The audited cells had 0/1,463 missed construction and 0/4,368 retained terrain after manual edits. The extra 280 tower cells still passed.
- Added restore.cjs and extended academy.cjs. Grouped the outstanding browser waits so a failure returns through the test server cleanup path. No world data or screenshots of private inputs are in the test sources.
- Next, finish the visual and regression checks and submit the milestone to Opus 5.6 for review.

### M06.4 · 2026-12-28 · Keep focus after a failed change

- Closed an optional follow-up from the M05 review. Under a real SQLite write lock Chrome 159 returned focus to the typed name after Rename failed. Pressing Enter retried successfully after releasing the lock. A failed Delete focused Cancel. Escape dismissed the dialog and left the guide accessible. Interrupted and manage passed, including stale revisions.
- Next, verify distant tool previews and rerun the complete suite before review.

### M06.3 · 2026-12-28 · Protect textures in a distant preview

- The first rim could fill a face narrower than the line. Now the selection reads visible IDs in a separate pass and outlines the group from outside at a distance. Individual rims appear closer in. During a drag, Box outlines the range between the two corners. The count uses the same digit grouping as Materials.
- On the synthetic gatehouse, all 103,633 sampled gray pixels stayed unchanged under the distant Box preview. The exterior changed 2,146 dark pixels to light. Cancel reproduced the original image exactly. On the private academy, 89,190 sampled gray pixels stayed unchanged. The Wand preview of 276,512 connected solids preserved the stone, foliage, roofs and windows. Box, inspect, distance and the offline academy audit passed.
- The benchmark's synthetic pointer omitted the primary pointer flag after multi-pointer filtering was added. Set the test flag and retained the assertion on every submitted frame. Chrome 159 on Apple Metal at 1,280 × 840 drew all 175 orbit frames in each scene. Academy averaged 59.96 FPS, the full 3,276,800-block crop 60.01 FPS. None of the 280 layer changes exceeded 35.3 ms. Workspace tests, formatting and both Clippy checks passed.
- Next, run the complete suite and review the changed screens with Opus 5.6.

### M06.1 · 2026-12-28 · Retry detection after an interrupted selection upload

- Reproduced a failed pass after rejecting the request to send an edit for Preview. The client had advanced the upload number and the server still had the previous number. Track the last confirmed upload separately. If a number is unconfirmed, send the latest selection with a new number before detection. Only the active pass can accept that confirmation.
- The new Chrome test failed on the previous build. It passed after the change for both a rejected request and a lost reply. Canceling during a late confirmation preserved all later edits. Terrain, restore and disconnect passed. WebAssembly Clippy and the diff check passed.
- Next, check the selection outline between distant and close views.

### M06.3 · 2026-12-28 · Check the transition through intermediate zoom

- At about 26 pixels per block the previous preview still put heavy white lines between adjacent targets. Of 459,643 gray pixels on the gatehouse, only 186,752 stayed the same. Switched entirely to the group perimeter. All 459,643 stayed unchanged, with 771 new light boundary pixels. At fit the same 103,633 gray pixels stayed unchanged. Cancel returned the exact image at both scales.
- Compiled the shader in Chrome 159 and reran distance, wand, brush, box and restore. The tool previews retain the original textures at all three tested scales.
- Next, confirm the full suite and request the M06 gate review.

### M06.1 · 2026-12-28 · Recover initial detection with the graphics device

- Opus 5.6 gave a green flag on 6af90cb with four optional suggestions. Reproduced the missed terrain request when the first 3D graphics device was denied. Remember the initial choice until a preview starts successfully. Repeat an interrupted automatic pass after device loss. Do not start it on a manual crop, after Skip or after a completed pass.
- In Chrome 159 the new detection-device test first timed out waiting for the missing request. After the fix it rejected the first device and lost the next one during the pass. The second retry restored the expected 127 uncertain positions. Cleared suggestions and a manual start both stayed manual. Detection-retry, draft, terrain and edges also passed.
- Next, apply the three remaining review suggestions and return the changes for review.

### M06.3 · 2026-12-28 · Check the remaining review suggestions

- Reproduced three more findings from the first review. Wall signs and hanging wall signs now match their wood family. Tested oak and dark oak against their plank, log and hanging forms. Changing Box to Add had cleared the first corner highlight. The label and outline now stay on the same stone at X -3, Y 0, Z 2 when Add reveals the surrounding blocks.
- The server error panel used to overlap Brush options. Checked both a stopped server and an expired crop at 761, 820 and 849 pixels wide. All six cases left a gap and an unobstructed Dismiss button. Checked the screenshots and passed Box, disconnect, Wand, Brush and conflict in Chrome 159. Formatting, workspace tests, both Clippy checks and the diff check passed.
- Next, verify the fixes together and request a second M06 review.

### M06.1 · 2026-12-28 · Check graphics failures on a warm cache

- A repeat run timed out during test setup when a cached client and a rejected GPU request hid the canvas before the browser test saw it. The game data helper now waits for the editor canvas to attach. Each caller still waits for the required visible state, including Retry preview in this case.
- Detection-device passed three consecutive times in Chrome 159, each including cold and warm cache runs. Detection-retry, terrain and draft passed again.
- Next, submit the post-review changes and results to Opus 5.6.

### M06 · 2026-12-28 · Complete

- Claude Opus 5.6 at high effort returned **GREEN FLAG M06** on `ef5fac6..6af90cb`. It reviewed the code, tests, log, 46 full-size screenshots and six contact sheets. The second review of `6af90cb..9ad51cc` checked all four optional changes and 15 full-size screenshots. It confirmed the fixes and returned **GREEN FLAG M06** again. No open review findings or visual exceptions.
- Formatting, 64 workspace tests, the separate client model audit, native and WebAssembly Clippy and the diff check passed. All 42 browser scripts passed before the review. Added the graphics recovery case and repeated the affected browser checks afterward. Chrome 159 on Apple Metal repeated the academy test at `9ad51cc` with the same 61 corrections, matching 9,527,516 decisions and 252 item totals offline. All 87 source hashes matched.
- Detection is a starting point. The separate academy sample still needed three additions and 36 removals. Check the foundation and connected ground before saving.
- Next, read recipes from local game data in M07.1.
