# M08 Performance and full workflow

**Status** In progress

**Depends on** [M07](07-crafting.md)

[Roadmap](../roadmap.md) · [Walkthroughs](../specifications/user-interface.md#walkthroughs) · [Performance protocol](../verification.md#performance-protocol) · [Rendering](../specifications/rendering.md)

## Objective

Verify the full desktop workflow at academy scale without connecting to Minecraft.

## Tasks

- [ ] **M08.3** Profile large scenes. Optimize loading, memory and layer changes against the M03 baseline.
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
