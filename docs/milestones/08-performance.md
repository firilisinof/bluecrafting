# M08 Performance and full workflow

**Status** In progress

**Depends on** [M07](07-crafting.md)

[Roadmap](../roadmap.md) · [Walkthroughs](../specifications/user-interface.md#walkthroughs) · [Performance protocol](../verification.md#performance-protocol) · [Rendering](../specifications/rendering.md)

## Objective

Verify the full desktop workflow at academy scale without connecting to Minecraft.

## Tasks

- [x] **M08.3** Profile large scenes. Optimize loading, memory and layer changes against the M03 baseline.
- [ ] **M08.4** Run the [four walkthroughs](../specifications/user-interface.md#walkthroughs) and [recovery cases](../specifications/user-interface.md#recovery-in-the-running-app) in the offline app. Document reproducible benchmark conditions, results and any remaining gaps.

M08.1 and M08.2, moving and rotating the build, were withdrawn by [D12](../decisions/README.md#d12-keep-the-original-position-and-orientation).

## Acceptance criteria

Import, correction, reopening without the world, layer inspection and both materials tabs work offline. The original build position and orientation survive editing, camera movement and reopening. On desktop, target 60 FPS during 3D navigation and under 100 ms for loaded layer changes. Report missed targets explicitly.

## Verification

Run the [app checks](../verification.md#approved-workflows) including typed inputs, camera movement, slider drags and recovery. Run import through material planning on Raya Lucaria and stress-test millions of blocks with a separate synthetic scene. Compare with M03 on the same crop and camera path. Record device, browser, scene size, latency, frame times and memory. Confirm loopback-only operation.

## Evidence

### M08.3 · 2026-12-28 · Loading profile

- Repeated the [M03 checks](03-rendering.md#evidence) at `39282f7` on the same M1 Max with 32 GiB, macOS 27.3 and Chrome 159.0.8154.113 using Metal 3. Used `layers.cjs` then `performance.cjs` with the original 1280 × 840 viewport, scale 1, fresh database and cache, detection off. The academy has 1,711,461 non-air blocks and 960,780 exposed faces. The solid case has 3,276,800 occupied positions and 133,120 faces. At 59.99 and 60.01 FPS the longest layer changes were 35.4 and 35.6 ms. At scale 2 the academy reached 60.01 FPS with one jump at 63.9 ms.
- The development build took 675 / 1,438 / 1,340 ms for game setup, map and preview on the academy. The solid scene took 906 / 401 / 878 ms. These include the test driver's waits. Instrumented a second run inside Chrome. From click through GPU completion and the following frame the academy took 913 ms for the map and 982 ms for the preview. The solid scene took 149 and 366 ms. The latter includes 159 ms from requesting the crop to receiving the volume, 66 ms to the model request, 2 ms receiving models and 120 ms to the GPU submission.
- Changed `./run.sh` to build both components with the release profile offline and keep integer overflow checks. The Wasm payload decreased from 40,385,234 to 7,066,154 bytes. Ran `./run.sh --build-only`, `layers.cjs` and the same two benchmarks. Academy map and preview times inside Chrome fell to 198 and 397 ms. The solid scene took 114 and 232 ms. At 1920 × 1200 and scale 2 the academy averaged 60.04 FPS with a slowest change of 35.9 ms.
- Counted 1,295 new vertex buffers over 140 changes in the academy and 1,260 in the solid scene. Next, reduce buffer allocations and measure retained memory during repeated editing and inspection.

### M08.3 · 2026-12-28 · Memory during repeated saves

- Ran `EDIT=1 node tests/browser/repeated.cjs` on the release build at `57c1b51` in one Chrome tab. Each of 36 cycles reopened the saved academy in Edit, reran detection, excluded and restored the picked position with Undo, saved a new revision, checked 252 item and 93 resource icons and changed layers ten times. Sampled resident memory with `ps` after garbage collection in the visible guide.
- Server RSS reached 1,167 MiB. On a separate sample `vmmap -summary` showed 1.1 GiB of empty large allocations with 25.5 MiB of live allocations in the default zone. Releasing cached memory on close did not stop the growth in an 18-cycle experiment. Removed that experiment. The trace showed repeated 4, 8 and 16 MiB regions. Reserve the bounded lengths for reading and decompressing a file, with space to detect an extra byte. The format and size limit stay unchanged.
- Repeating the 36 cycles reduced the highest sampled server RSS to 174 MiB. At passes 1, 12, 24 and 36 it was 162 / 126 / 138 / 123 MiB. Empty large allocations measured 29 MiB near pass 17. The browser renderer reached 722 MiB and ended at 693 MiB, against 679 MiB at the end of the earlier run. Wasm stayed at 57,016,320 bytes and listener count at 91. This change addresses the server's allocation pattern.
- Passed 77 regular Rust tests, formatting and both Clippy targets. Verified sizes one byte too small and too large, zero, an out-of-range length and trailing compressed data with matching checksums. Each was rejected. Reopening after an interrupted save still returned the previous revision.
- Next, verify the buffer changes and repeat the camera, layer and long-session checks on the final renderer.

### M08.3 · 2026-12-28 · GPU buffer reuse

- Kept a reusable vertex buffer for the active plane, with a byte range per spatial chunk and opacity group. Each camera change sorts translucent faces into their own range. New nonempty planes can shrink oversized capacity. Returning to the complete model releases the plane. Map tiles and outline segments also reuse their buffers.
- Ran `layers.cjs`, `transparency.cjs`, `seams.cjs`, `map.cjs`, `preview.cjs`, `sections.cjs`, `inspect.cjs`, `models.cjs`, `saves.cjs`, `library.cjs`, `interrupted.cjs`, `brush.cjs`, `wand.cjs` and `box.cjs` on the optimized build. Verified glass in the second chunk and water in the first when viewed from above and below. Moving between solid and transparent layers picked the new block each time. The 384-layer, one-layer, seam and reversed slider tests passed.
- The two standard `performance.cjs` runs each created zero new vertex buffers after the initial layer, down from 1,295 and 1,260. Academy step median through GPU completion went from 24.7 to 22.9 ms. The longest times including the next frame were 35.2 ms in the academy and 35.6 ms in the solid scene. Extra allocations are allowed when a newly visited plane needs more capacity. The solid fixture now checks for reuse.
- Next, reduce initial work and unnecessary waits while keeping the preview responsive to cancellation. Then repeat the full protocol.

### M08.3 · 2026-12-28 · Responsive preview

- Count the complete crop directly from compact sections and unattached decorations. Skip zero fills for empty rows. On reopen, read the saved selection before constructing the grid to avoid a second allocation for 9,527,516 positions. Yield between mesh batches after 8 ms of work, with cancellation checked on return. A single batch can run longer.
- With `layers.cjs` and `performance.cjs`, the interval from receiving the academy models to submitting the last draw decreased from 195 to 101 ms. Click through presentation decreased from 399 to 299 ms. The solid scene took 229 ms. Measured inside the page before enabling camera drags during detection.
- `loading.cjs` canceled at 3% of the actual academy mesh upload. The restored map had the same outline. The canceled revision rejected another read. On a new preview, orbited, panned and zoomed while the detector result was in flight. Cancel and a late reply preserved every decision, all 253 item totals and the pick at (677, 201, 1204). Editing stays disabled while the camera moves during detection.
- Passed 77 regular Rust tests, formatting and native and Wasm lint. Ran `revisions.cjs`, `edges.cjs`, `polygon.cjs`, `saves.cjs`, `detection-device.cjs`, `roundtrip.cjs`, `academy.cjs`, `terrain.cjs`, `detection-retry.cjs`, `brush.cjs` and `box.cjs`. With both inputs unavailable after restarting, the unfiltered and corrected saves matched 253 and 252 item totals respectively. The parallel reviewer also reported 24 identical academy images before and after the buffer change, including reverse jumps.
- Next, pool the repeated runs, check memory beyond pass 36 and document any missed targets.

### M08.3 · 2026-12-28 · Memory and repeated materials lists

- At `e59c667`, 36 visits from the same map with `repeated.cjs` always picked (677, 201, 1204). The browser renderer group used 416 / 616 / 619 / 623 MiB at visits 1 / 12 / 24 / 36, compared with 435 / 622 / 638 / 647 in M03. Wasm stayed at 47,448,064 bytes, with 90 event listeners. The native server peaked at 109 MiB and the GPU process at 120 MiB. The median for entering the full crop, picking, previewing, changing ten layers and returning to the editor was 696 ms.
- The separate editing run did keep growing after pass 36. At 1 / 12 / 24 / 36 / 48 / 60 / 72 it measured 535 / 674 / 713 / 729 / 744 / 760 / 775 MiB for Chrome's renderer group. The server stayed below 168 MiB. A ten-cycle probe with weak references always found one live canvas, one device, 98 buffers and two textures after garbage collection. Without opening Materials the renderer ended at 669 MiB after 96 edits. Turning off request interception alone had no such benefit. The growth also occurred when only switching the lists. Substituting blob URLs increased usage. Kept the original PNG data URLs.
- A heap comparison with Chrome network recording enabled found 12,060 more `NetworkResourcesData::ResourceData` entries after 45 pairs of list openings. The automated test driver enables recording, even when requests are not intercepted. A separate control kept all requests local and disabled that recording. Over 96 pairs, recording on and off ended at 851 and 601 MiB before the final subscription change. This comparison uses fresh profiles and includes renderer processes Chrome starts and can later retire.
- Reuse loaded item pictures for the same local game session in a tab. Check the session on the model response and drop caches larger than 8 MiB when opening the next guide. Keep the current picture request scoped to the current panel and tab. Subscribe to the picture list only until the image is present. In the control without recording, 384 pairs of list openings had grown Wasm from 46,792,704 to 75,431,936 bytes. After the subscription fix the same test ended at 47,054,848 bytes, with renderer RSS stable at 602 MiB from pass 216 to 384 at the twelve-pass checkpoints.
- Repeated the 96-pair control with the finished picture code using `session.cjs`. With recording off, renderer RSS went from 589 to 599 MiB. With `RECORD=1` it went from 650 to 860. Wasm stayed at 46,792,704 bytes in both cases. Keeping the DevTools Network domain enabled during many list changes can still consume considerable browser memory.
- A separate 144-cycle trial used the same controls as `EDIT=1 ROUNDS=144 node tests/browser/session.cjs`, starting from a saved academy in a fresh Chrome profile after a restart without access to the world or JAR. Reran detection, applied and undid an exclusion at (677, 201, 1204), saved, checked 345 pictures and made 10 cuts per pass. The server peaked at 120 MiB and the GPU process at 116. The renderer group peaked at 645 MiB before a fall in the group total between passes 24 and 36. It still rose slowly, from 437 MiB at 36 to 443 at 72 and 450 at 144. Wasm stayed at 65,929,216 bytes from the second pass. These measurements do not rule out growth in a longer session.
- Passed 77 regular Rust tests, formatting and both Clippy targets. Ran `pictures.cjs`, `materials.cjs`, `raw.cjs`, `missing-recipe.cjs`, `smithy.cjs`, `harvest.cjs`, `catalog.cjs`, `notices.cjs` and `resources.cjs`. Harbor Gate ignored a late response from a closed guide, reused all nine images and requested all nine afresh after restarting the server in the same tab. The Playwright runs needed no new picture requests after the first pair over 96 tab cycles and ten editing cycles. Also checked four editing passes with the committed memory control.
- Next, remove the extra five-minute timers left by closed guides. In a separate check, six reopenings left seven timers pending. Then complete the desktop and Retina comparisons.

### M08.3 · 2026-12-28 · Session timer

- One timer per active tab now looks up the current job when it fires. Before this change, the timer for each closed guide waited for its next five-minute tick to exit.
- In `reload.cjs`, six reopenings now have one pending timer, down from seven. Fired it on the current guide, in the library and on a new guide. Only the two active jobs received a request. Each of six reloads and closing the tab released the previous job.
- Passed 77 regular Rust tests, formatting and native and Wasm Clippy. Ran `restore.cjs`, `roundtrip.cjs`, `terrain.cjs`, `draft.cjs`, `disconnect.cjs` and `manage.cjs` on the optimized build. Opening the saved academy from its thumbnail after restart took 457 ms, with identical crop, selection, 253 item totals and layer 81 report.
- Next, repeat the long editing run and finish the comparison with M03.

### M08.3 · 2026-12-28 · Profile large scenes

Ran the [performance protocol](../verification.md#performance-protocol) on the code committed as `e59c667`. Same Apple M1 Max (10 CPU cores, 32 GiB), macOS 27.3, Apple Metal 3, Chrome 159.0.8154.113 headless. Built with `./run.sh --build-only` and checked `layers.cjs` first. The client Wasm file is 7,043,014 bytes. Ran three rounds in this order.

```sh
SAMPLES=1 node tests/browser/performance.cjs
SAMPLES=1 ONLY=academy SCALE=2 node tests/browser/performance.cjs
SAMPLES=1 ONLY=academy SCALE=2 LARGE=1 node tests/browser/performance.cjs
```

- The academy ZIP crop from (577, 70, 1094) to (761, 319, 1299) has 9,527,500 positions, 1,711,461 non-air blocks, 1,184 states, 16 decorations and 960,780 exposed faces. The separate solid fixture from (0, 0, 0) to (159, 127, 159) has 3,276,800 occupied positions, 4 states including air and 133,120 faces. Detection was off to match M03. Each case got a fresh database and game cache. The OS may cache disk reads.
- The first two rows below use the corrected M03 development build at `5c295c3`, one run each. For M08, cold times are medians across the three runs. Wall times include polling. Page times measure navigation to the first available button, then map and preview clicks to the frame after GPU completion. Memory is the highest RSS in samples taken every 250 ms, including browser overhead. Brief peaks can fall between samples.

| Scene and viewport | Wall ms, JAR / map / preview | Page ms, button / map / preview | Peak MiB, server / renderers / GPU | Orbit ms, median / p95 / max | Mean FPS |
| --- | --- | --- | --- | --- | ---: |
| M03 academy 1280 × 840 at 1× | 552 / 897 / 1,321 | Unmeasured | 90 / 435 / 121 | 16.7 / 18.5 / 20.9 | 60.05 |
| M03 solid 1280 × 840 at 1× | 519 / 210 / 341 | Unmeasured | 36 / 399 / 112 | 16.7 / 17.2 / 18.1 | 60.01 |
| M08 academy 1280 × 840 at 1× | 173 / 288 / 328 | 54 / 198 / 297 | 92 / 422 / 115 | 16.7 / 18.4 / 24.5 | 59.996 |
| M08 solid 1280 × 840 at 1× | 167 / 134 / 321 | 48 / 116 / 216 | 36 / 377 / 112 | 16.6 / 18.4 / 19.5 | 60.001 |
| M08 academy 1280 × 840 at 2× | 149 / 291 / 330 | 58 / 197 / 297 | 92 / 423 / 115 | 16.6 / 18.6 / 24.6 | 60.008 |
| M08 academy 1920 × 1200 at 2× | 172 / 396 / 331 | 54 / 298 / 298 | 91 / 426 / 122 | 16.6 / 18.5 / 22.3 | 59.994 |

Each M08 row pools 525 frame intervals across three full turns. Average rates were close to 60 FPS. The standard and larger academy cases fell just below a strict 60 average. Individual runs ranged from 59.968 to 60.028 and individual frames reached 24.6 ms. These are animation callbacks with a verified GPU submission per movement, without a physical display sensor.

For each viewport, pooled 180 consecutive steps, 120 jumps and 120 reversals from three runs. The following times include the dispatched input, GPU completion and the next animation frame. The test checks the submitted layer and visible counter on every change. The separate rendering cases check actual picks and colors.

| Scene | Steps ms, median / p95 / max | Jumps ms, median / p95 / max | Reversals ms, median / p95 / max |
| --- | --- | --- | --- |
| Academy 1280 × 840 at 1× | 33.3 / 34.6 / 35.2 | 33.2 / 35.2 / 35.7 | 33.2 / 34.9 / 35.5 |
| Solid 1280 × 840 at 1× | 33.2 / 35.0 / 35.5 | 33.2 / 35.0 / 35.4 | 33.2 / 35.0 / 35.3 |
| Academy 1280 × 840 at 2× | 33.3 / 35.1 / 35.3 | 33.3 / 35.0 / 35.3 | 33.3 / 35.0 / 35.3 |
| Academy 1920 × 1200 at 2× | 33.3 / 35.2 / 35.5 | 33.3 / 34.8 / 35.1 | 33.3 / 35.3 / 35.3 |

- All 1,680 changes were under 100 ms. None needed a new vertex buffer beyond the first layer. The corrected M03 maxima at scale 1 were 35.2 ms for the academy and 34.2 ms for the solid case. The earlier 150.1 ms M03 outlier at scale 2 did not recur in 840 changes at scale 2.
- At `e6e6c7c` ran `EDIT=1 ROUNDS=144 node tests/browser/session.cjs` again, with network recording off. Server and GPU process peaks were 131 and 118 MiB. The renderers peaked at 632 MiB and measured 420 / 426 / 402 / 406 at cycles 36 / 72 / 108 / 144. The Wasm heap held at 65,929,216 bytes from cycle two and the listener count stayed at 65. Median time per edit cycle was 1,196 ms. The parallel reviewer repeated 72 cycles and measured 438 / 439 / 439 / 440 MiB for the renderers at 37 / 49 / 61 / 72.
- Next, run the four offline walkthroughs and recovery cases.

### M08.4 · 2026-12-28 · The academy in one session

- Ran `walkthrough.cjs` with the private ZIP, Java 1.21 client and a fresh library in Chrome 159 at 1440 × 900. Canceled during opening. The pending job was gone even after a late reply. Opened again, entered X and Z, drew and typed the bottom and top of the tower, then returned from 3D to the same 39 × 42 × 150 outline. Replaced it with the 185 × 206 × 250 crop.
- In the Z 1,199 section, inspected uncertain andesite and grass. Removed six connected grass blocks with Wand. Removed and restored the footing. Three undos restored all 9,527,516 decisions. Redid the changes and added a grass block, a cornflower and a stone step. Checked the edits and totals with Terrain shown, hidden and shown again. Removing all 1,711,463 positions disabled Preview and Save. Undo and another detection restored the expected 294,769 included positions. Save opened the guide. The separate `academy.cjs` run again corrected all 61 disagreements with the labeled sections.
- The first walkthrough exposed a camera problem. At about 15× zoom a turn moved the inspected stair off screen. Reproduced it with a half turn in `inspect.cjs` on Harbor Gate. A close orbit now keeps the inspected block's center fixed on screen if it is in view at the start of the drag. At fit the whole model still turns around its center. In a Rust test the pivot stayed within 0.02 px across 180 movements.
- Checked the academy stair at (690, 138, 1207) against the original state. Three hits and a miss in four quarters of its side confirmed the top slab and east foot. Clicked the last layer, dragged to the stair, stepped below layer 69 and returned. The label disappeared and returned. Switched views, changed dimming, measured a five-block span with three between, orbited to look up from the west and picked the stair again from below. No coordinates in the guide. Repeated the inspection after restart. On Harbor Gate, clicked layer 6, dragged to 4, checked the hidden and restored stair, turned above and below it and picked it again. Kept synthetic captures of the zoomed views.
- A separate scan counted 558 cobblestone stairs in the corrected crop and three on layer 69, with 945 stone on that layer. The UI matched all 252 item rows and 93 resource rows for the guide and 68 and 42 on the layer. The whole plan included 173,375 cobblestone and 23,193 coal. The layer needed 1,176 and 164. Changed layer, lower visibility and camera with Whole build selected, switched back to This layer and checked both lists.
- Stopped the server. With both inputs unavailable, the 185 × 206 × 249 card reopened from its picture. Every byte of the volume and decisions matched. Canceled a rename, applied a different name, repeated the guide checks and verified the library. Recovered one excluded grass block in Edit, saved, canceled Delete and reopened by name. Grass increased from 11,581 to 11,582 and only the intended override changed. The original volume, including positions and orientations, still matched. Confirmed Delete in the disposable library and verified it was empty.
- Passed 78 regular Rust tests, formatting and native and Wasm Clippy. Repeated `layers.cjs`, `transparency.cjs`, `preview.cjs`, `sections.cjs`, `terrain.cjs`, `wand.cjs`, `brush.cjs`, `box.cjs`, `models.cjs`, `loading.cjs` and `academy.cjs` on the optimized build.
- Next, verify a fresh checkout with the native file chooser, run all recovery cases including unknown recipes and repeat the measurements on the release.

### M08.4 · 2026-12-28 · Release version

- Set one version, 1.0.0, for all seven private workspace packages. Only their versions changed in the lockfile. The launch message and `X-Blueprints-Version` response header report the server build. The body of `GET /api/status` still checks the live SQLite version. Updated the setup and usage guide, including limitations.
- Ran `cargo check --offline --workspace`, formatting, 78 regular tests, native and Wasm Clippy and `./run.sh --build-only`. The route test checked the version header and `no-store`, then closed the pool and verified HTTP 503.
- Next, test the documented launch command in a fresh checkout, then complete offline verification and review.

### M08.4 · 2026-12-28 · Clean launch and recovery

- Cloned `9508258` locally without hard links into a new directory with a space in its name. No build products, local data or world and JAR overrides. Confirmed Apple Silicon, Command Line Tools, Rust and Cargo 1.99.0, installed Wasm target and wasm-bindgen 0.2.131. With the dependency cache already populated and Cargo offline, `cargo fetch --locked` succeeded. The documented `./run.sh` took 90 seconds to print the local address. The two Cargo builds took 56.11 and 32.20 seconds. The version header read 1.0.0, SQLite 3.54.1.
- `lsof -nP -iTCP:4317 -sTCP:LISTEN` found only `127.0.0.1:4317`. Sampled the server's IP sockets while the browser was active and found only loopback connections. A different Host, a write with no Origin, a different Origin and a cross-site read all returned 403.
- Used the actual AppKit chooser for both the academy ZIP and the matching JAR in the new checkout. Saved the tower, opened it from its thumbnail and checked Raw resources at layer 78 against the independent hand count. The four rows showed 16 Cobbled Deepslate, 6 Andesite, 3 Cobblestone and 1 Coal. All 903 browser requests went to the local origin. The test save stayed in this temporary library.
- Extended `game.cjs` to damage the game cache after saving, disconnect the world, leave and return from the warning, select the JAR again and check 75 Stone. After another restart with neither input, the same saved revision needed 75 Cobblestone and 10 Coal. The version mismatch, cancellation and data-only cache checks also passed.
- A capture in `import.cjs` exposed a singular sector described as plural. The warning now gives the valid byte range. Verified that a declared 5,000 bytes in a single sector reports the limit of 4,092 bytes in terrain and entity regions. Retry recovered both, including an empty replacement entity file. `edges.cjs` recovered from a failed graphics request and a lost device. Passed formatting, 78 regular tests and both Clippy targets.
- Next, verify close orbits while editing, then repeat the release checks and performance measurements.

### M08.4 · 2026-12-28 · Close turns while editing

- The parallel reviewer found that without an active inspection the camera could still lose the work area. Reproduced the lost layer 4 stair at close zoom with Brush and a quarter turn. Moved pointer handling to `scene/navigation.rs`. When zoomed in without an active inspection, read the visible block at the drag origin once on first movement. Accumulate motion until it arrives. Keep the original center at fit or when starting on paper.
- In `inspect.cjs` right-dragged on the stair with Brush, Box and Wand. Repeated with a regular drag without a selection. Clicking in the same position always picked (6, 3, 3), with no edits. Checked a turn starting on paper and a delayed response after pointer release. Verified identical frames until the response and no late motion after Escape, changing tools or a newer drag.
- In `walkthrough.cjs`, turned both ways over the uncertain andesite with Brush. Each time the same spot picked (690, 134, 1199), with Undo still disabled. Repeated the full correction, restart and planning checks. Also ran `brush.cjs`, `box.cjs`, `wand.cjs`, `sections.cjs`, `layers.cjs` and `loading.cjs` and passed 78 regular Rust tests, formatting and native and Wasm lint.
- In a separate Chrome comparison on the academy at 1440 × 900, zoomed four wheel events at (640, 476), then dragged 60 px from (632, 515) in 12 equal moves. Compared the same 1200 × 654 area of the model after clearing the inspection or tool. At each display scale, Brush, Box, Wand and an unselected drag gave byte-identical images to turning about the inspected block. The pointer hit an andesite wall at (653, 204, 1240) at scale 1 and stone bricks at (652, 199, 1241) at scale 2. Compared within each scale. Selection and item counts stayed unchanged.
- Next, repeat the native save check, the full release suite and the performance protocol.

### M08.4 · 2026-12-28 · Close and reload checks

- The parallel reviewer saw a timing failure under concurrent test load. A read immediately after closing the tab could still find the guide while the browser's cleanup request was in flight. In `reload.cjs` allow up to 500 ms for the server to return 404. Retry only a 200 response. The app code is unchanged.
- Eight consecutive Chrome runs passed. Each checked six trips to the library, six reloads and closing the tab, plus the single timer and the current job. A separate control accepted a 404 after three pending reads, failed a 503 on the first attempt and failed a persistent 200 after 508 ms including the final polling delay.
- Checked the different picks from the earlier orbit comparison. Chrome delivered wheel deltas of -240 at scale 1 and -120 at scale 2 for the same Playwright input. Repeated the comparison with four measured -240 deltas at both scales. Both now picked the same andesite wall at (653, 204, 1240). At each scale all five ways of turning gave identical pixels after clearing the tool or selection. No changes to the selection bytes or item totals.
- Next, record the release results and review the screens.

### M08.4 · 2026-12-28 · Surface colors on the map

- A visual check with Riverside Smithy in a synthetic village showed orange where the 3D roof was green. The map had grouped weathered copper with fresh copper. Moved the surface palette into the native reader. Keep four stages, including waxed versions, distinguish brick families and use the sign and banner dye palette for colored materials. Unglazed terracotta has its own muted colors. The map still uses one approximate color per column with relief shading. It needs no game files. Unknown materials can share the neutral fallback.
- `smithy.cjs` now samples the drawn map in Chrome before loading the client JAR. The weathered roof, oxidized ridge and brick chimney had RGB values (84, 127, 93), (71, 143, 128) and (194, 117, 93). Compared with the textured preview. In the village, selected the same smithy between a river and a brick roof at 1440 × 900. On Back and resize to 820 × 610, the 23 × 17 × 15 crop and the height fields were intact. Saved and checked the layer 7 raw list.
- Passed 80 regular Rust tests including the four copper stages and 16 distinct dyes, formatting, native and Wasm lint, and the optimized build. Rechecked `map.cjs`, `models.cjs`, `colors.cjs`, `import.cjs` and `polygon.cjs`. No lost picks or changes to the polygon mask after restart.
- Next, repeat the full browser suite and measurements with the updated reader.

### M08.4 · 2026-12-28 · Map readiness

- The first comparison of the ZIP and folder captured one coordinate jump while tiles were still loading. In the browser test, wait for the next draw to update the loading indicator before checking it. Check the ground readout after jumping to negative coordinates. No change to the app.
- Ran five paired comparisons at 1440 × 900 with no game cache or JAR. All 20 pairs matched in both the readout and every byte of the image. Compared spawn, X 635 and Z 1225, the academy outline and the return to spawn. Checked in memory. The release build of `check_world` also matched 12,855 full and 6,930 incomplete chunks across 28 regions in 10.48 seconds.
- Passed 12 more browser checks including both crop sizes and the full walkthrough. The standard performance check with the new wait measured 60.00 and 60.03 FPS. Every loaded layer change finished within 36.2 ms. Rechecked the 87 source hashes.
- Next, verify that intercepting browser requests does not affect the close check, then record the final release results.

### M08.4 · 2026-12-28 · Tab closure and interception

- Under heavier concurrency the parallel reviewer still found missed releases with Playwright interception. The reviewer's comparison saw 28 of 1,350 jobs remain open with interception and zero of 1,400 without. In a separate local run closing four guides at a time, all 200 closes in each condition released the job. A further 12 in each condition with a simulated delay in the test route also passed. The local runs did not reproduce the intermittent failure.
- Before the final tab close in `reload.cjs`, observe requests passively so the test driver cannot hold the browser's cleanup request. Keep blocking remote requests through the preceding actions and on the next page. Keep the 500 ms check for release. Passed eight more runs including six reloads each. No app changes.
- Next, distinguish mossy ruins from grass on the map, then finalize the release checks.

### M08.4 · 2026-12-28 · Mossy masonry

- The parallel reviewer found that mossy stone shared the color of grass. Reproduced a missing path and border in a level garden at Y 74. Before the fix `map.cjs` measured RGB (132, 168, 92) on all three surfaces. The path now measures (115, 121, 105) for mossy stone bricks and the border (110, 118, 95) for mossy cobblestone. Both are visible in the garden capture with the lawn unchanged. These values match the average colors measured on the local Java 1.21 textures. No game files needed for the map.
- Keep the same color on stairs, slabs and walls of each type. Distinguish plain moss, the five live coral families, dead coral, mud, bookshelves, barrels, crafting tables and Nether ores. The palette still approximates each top surface before shading.
- Passed 81 regular Rust tests, formatting and native and Wasm lint. Ran the optimized build with `map.cjs`, `smithy.cjs`, `import.cjs` and `polygon.cjs`. Compared the same four views of the private ZIP and folder in memory. All four pairs matched. All 87 source hashes stayed unchanged.
- Next, repeat release verification and request the independent review.

### M08.4 · 2026-12-28 · Runtime handoff

- Replaced the M00 proposals in the [architecture](../architecture.md) and [rendering strategy](../specifications/rendering.md#rendering-strategy) with the implemented job lifetime, selection validation, cache limits, upload and layer behavior. Checked the seven workspace packages with `cargo metadata --locked --no-deps --format-version 1`. All are private and at 1.0.0.
- Checked `cargo tree --locked -p blueprints-web --target wasm32-unknown-unknown`. The client includes the shared blueprint and extraction libraries, Leptos, the renderer and wgpu. SQLx, SQLite, Axum, the Minecraft decoder and material planner stay on the server. All local documentation links resolved.
- At `ddf035a`, passed the 81 tests and three additional client audits under the release profile. The optimized folder and ZIP comparison took 9.90 seconds and matched the previous chunk and decoration counts.
- Next, finish the browser checks and measurements for this build.
