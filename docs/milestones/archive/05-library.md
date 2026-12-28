# M05 Library

**Status** Done

**Depends on** [M04](04-materials.md)

[Roadmap](../../roadmap.md) · [Library and extractor](../../specifications/user-interface.md#library-and-extractor-layout) · [Viewer](../../specifications/user-interface.md#viewer-layout) · [Blueprint format](../../specifications/blueprint-format.md)

## Objective

Reopen, rename and refine saved structures without the source world.

## Tasks

- [x] **M05.1** Let the player exclude and restore individual blocks. Disable Save for an empty selection. Persist the full crop, including excluded blocks, properties, decorations, origin and decisions in the versioned compressed format. Open the viewer after a successful save.
- [x] **M05.2** Track metadata in SQLite with SQLx. Support browsing and searching. Show thumbnails and names, with occupied X × Z × Y dimensions in smaller muted text below the name. Keep damaged cards visible with a warning and no size. Connect the map, viewer and Open a world to the library.
- [x] **M05.5** Open the viewer from a thumbnail or name. In the card menu, Edit reopens the saved crop in the extractor without the world. Delete asks for confirmation and supports Cancel. Enable rename from the library and reuse the editable name in the extractor and viewer top bars, with a pencil, hover highlight, text input, Save and Cancel.

M05.3 and M05.4, named substructures and their materials, are deferred by [D13](../../decisions/README.md#d13-defer-named-parts).

## Acceptance criteria

Saved selections survive a restart without the source. Editing an outer block updates the occupied dimensions when the extent changes. A saved name appears in both library and viewer. Cancel preserves the previous name or card. An unreadable blueprint leaves other entries usable. The library remains accessible without WebGPU.

## Verification

1. Empty the selection, check Save, then restore a block. Save a crop with an item frame, unequal axis lengths, internal gaps and excluded edges. Compare card dimensions with the included extremes. Restart without the world and restore an excluded edge via Edit.
2. Try several cards, type a new name, cancel, then save and reopen. Test both outcomes of Delete. Interrupt a write and try a damaged file. Cancel an import from a populated library and simulate missing WebGPU. Verify return to the library in both cases.
3. Save the academy, disconnect the source and reopen it. Compare block states and counts before and after reopening.

## Evidence

### M05.1 · 2026-12-27 · Recoverable edits and saves

- Chrome 159 on the M1 Max ran `saves.cjs` with the local Java 1.21 archive. In a signed 7 × 4 × 3 crop, removed two ends, emptied the selection, restored a diamond frame, undid and redid, then restored the upside-down stair and planks. Empty disabled Save and Preview. Cancel kept edits. A simulated write error left the draft in place and retry opened the saved viewer. Restart without either input preserved 680 volume bytes, 85 decision bytes, four item totals and the 5 × 3 × 2 occupied extent. The file took 554 bytes. `models.cjs` also checked removal marks over a crossed missing model and white after undo.
- `interrupted.cjs` held a SQLite write lock, stopped its disposable server after the second file reached disk, then restarted. The committed name, revision, file and crop matched the original. Unreferenced files from an interrupted write can remain on disk. Rust tests also simulated a failed statement, rejected empty builds, bad titles and stale tokens, and isolated a truncated file, changed byte, different version and wrong revision.
- `roundtrip.cjs` saved the 185 × 206 × 250 academy crop and opened the viewer in 547 ms. The file took 885,040 bytes. Opening through the local API after restart took 137 ms with the world and archive disconnected, excluding rendering. All 8,155,849 volume bytes and 9,527,516 decision bytes matched. Layer 81 and the entire build matched, including 253 item totals and 9 notices. All 87 source hashes matched. The format and bounds are in the [file specification](../../specifications/blueprint-format.md#file-format-1).
- Formatting, 43 workspace tests and native and Wasm Clippy passed. The separate local client audit runs with the milestone suite. Browser checks here used the save and open endpoints for the restart comparison. Cards, search and access without WebGPU still need verification.
- Next, show thumbnails, names and the occupied dimensions. Test a damaged card alongside a good one.

### M05.1 · 2026-12-27 · Protect an unsaved draft

- Chrome 159 showed its native reload prompt with unsaved edits. Dismissing it kept the draft and Undo. The cancelable event check in `saves.cjs` also verified that a clean draft and a successful save allowed navigation.
- Reviewed Terrain and a removed missing model after notes 31 and 32. Red strokes now repeat every 15 pixels across the screen diagonal. The intervening texture is dimmed without tint. `models.cjs` confirmed the crossed block returns to white after undo. The edge treatment for uncertain blocks belongs to M06.2.
- Next, verify library browsing, search, thumbnails and damaged cards in M05.2.

### M05.2 · 2026-12-27 · Browse and reopen a local library

- Checked the [library](../../specifications/user-interface.md#library-and-extractor-layout) with `library.cjs` at 1440 × 900 and 820 × 610. All four 512 × 320 PNGs showed the actual saved geometry, within the frame. Harbor Gate occupied 7 × 6 × 6, Lighthouse 9 × 9 × 16 and Stone Bridge 17 × 5 × 8. Truncating Old Mill left its card and a warning without dimensions. Replacing a file with an unsupported version after the listing produced a distinct error. A simulated missing thumbnail showed a text fallback and still opened the guide.
- A case-insensitive partial name search survived canceling a world import. Cleared an empty search and returned from the map. Canceling a delayed card open released its job. Clicked both the name and thumbnail after restarting with the source unavailable. All usable entries remained searchable with WebGPU disabled. Opening one showed the compatibility message and Back returned to the library. Retried a failed list request.
- With PNG creation enabled, `roundtrip.cjs` saved the academy in 665 ms. After restart without either input it took 171 ms from a thumbnail click through local decode and 1,031 ms to the visible viewer. The crop bytes, selection bytes, whole and layer 81 totals and notices matched again. The file took 885,038 bytes. These are individual Chrome 159 observations on the M1 Max.
- Passed 44 workspace tests, native and Wasm lint and the save, interruption, map, preview and layer regressions. Rechecked contrast on the lightest paper pixel at 6.5 to 1 for names and 4.7 for dimensions. Error text stays on a solid panel. Browser search filters the local list. Listing checks the compressed bytes of each referenced file, so time grows with library size.
- Next, share the rename field, reopen saved crops in Edit, and verify both outcomes of Delete.

### M05.5 · 2026-12-27 · Manage a saved crop without the world

- Ran `manage.cjs` in Chrome 159 on the M1 Max. Renamed a new draft, then a saved build from the viewer, library and editor. Verified pencil hover, focus, typed names, Enter, Escape, Cancel, blank and overlong input. The first inline error touched the Terrain control. Moved validation beside the field and verified it stayed inside the header at 820 × 610. Long names wrap on cards, with an ellipsis and full title in the extractor when needed.
- Restarted without the original world or archive. Edit recovered the original 7 × 4 × 3 crop, the two excluded edges and the item frame. Restoring one edge added exactly one stone and changed the occupied 5 × 3 × 2 to 6 × 3 × 3. The card kept its ID, replaced the thumbnail and retired the previous file. A later discard kept the restored version. Rename alone preserved the file and PNG bytes. A canceled Delete reopened normally. Confirmed Delete removed the referenced file and returned to first launch.
- In `conflict.cjs`, renamed from another tab with WebGPU disabled. A stale save left the edited draft and Undo history intact. Save a copy reopened with the gold block removed and the original file unchanged. Only Delete appeared on the damaged card. Cancel kept both files, confirmation removed just the damaged one. A stale delete in `manage.cjs` kept the newer name and offered Refresh library. The test originally waited for the wrong save response. It now distinguishes the conflict and successful copy. `reload.cjs` verified the local handle closed on each of six reloads and a tab close.
- The library, editor and viewer share the same one-line name rules. Uncommitted edits remain in memory. Confirming a browser reload discards them.
- Next, run the full regression suite and review the changed screens with Opus before M06.

### M05.5 · 2026-12-27 · Keep the search and restore focus

- The library lost the query on a list refresh. Reproduced the case from note 35 with four cards in Chrome 159. With spaces around a single letter, three cards matched. Renaming Lighthouse to Pier kept three cards and focused the renamed card's options. Renaming Pier to Dock showed two and focused search. Deleting Stone Bridge left one and focused search. Deleting the last saved build returned focus to Open a world.
- Verified the two focus captures, Wasm Clippy, `library.cjs`, `manage.cjs` and `conflict.cjs`. Starting a new library visit still starts a fresh search.
- Next, repeat regression and visual checks before the M05 review.

### M05.1 · 2026-12-27 · Protect the draft when the graphics device fails

- The preview error screen could leave unsaved changes without a prompt. Applied the same discard guard to both exits, focused Cancel and added Retry preview. It reuses the loaded crop and edit history. Closing the tab or restarting the app still loses unsaved work.
- Ran `draft.cjs` in Chrome 159 at 820 × 610. Destroyed the device after removing the first edge, rejected the first retry and recovered the drawing, camera position, Undo and Redo on the next try. Removed the opposite edge. Destroyed the device again on layer 2 with Materials open. Recovered that layer and all four totals, saved the 5 × 3 × 2 selection, reopened in Edit, restored an edge and repeated the loss. Confirmed discard from the error screen left the saved size intact. Reviewed both failure captures and the recovered layer.
- Checked Wasm Clippy, map failure cases, height extremes and the save and restore tests. The player guide now covers library actions, offline copies, backup recovery and choosing whether to discard edits.
- Next, run the full suite including the new failure case before the Opus gate.

### M05.5 · 2026-12-27 · Verify a relocated local backup

- Followed the backup instructions in the player guide on a temporary library. Renamed North Dock with Unicode characters, stopped the server and copied the entire data directory, including SQLite sidecars, game cache and blueprint. Damaged the original file and verified its warning. Opened a separate copy of the backup at a new path with the world and JAR disconnected. Recovered the name, thumbnail and 3D crop, restored the removed gold block and saved to the same build ID. Confirmed one gold block in Materials, 7 × 3 × 3 occupied bounds and unchanged backup and damaged files.
- Extended Git exclusions for relocated blueprint and game cache files. Checked five sample paths with `git check-ignore`. The client dependency tree excludes SQLx, native world decoding and ZIP handling.
- Next, let the player save even when the graphics device cannot recover, then review M05 with Opus.

### M05.1 · 2026-12-27 · Save with no graphics device

- After note 37, extended `draft.cjs` to reject a device retry and then a write. In Chrome 159 at 820 × 610, Save without thumbnail kept the draft through both failures, saved 6 × 3 × 3 bounds with a null thumbnail, confirmed success and reopened the same build with five item totals. After another tab renamed it, a device loss from Preview still allowed Save a copy. Retry drew the copy. The two cards showed 6 × 3 × 3 and 7 × 3 × 3. A healthy save can regenerate a missing thumbnail.
- The second message in the failure screen exposed an overly broad test locator in `edges.cjs`. Scoped the assertion to the visible reason and checked the device denial and loss separately. Removed a duplicate library action on the saved screen. Reviewed 61 synthetic captures, including the compact failure screens, against the 20 visual checks. No outstanding exceptions.
- On 75a9fb7 the [browser suite](../../verification.md#browser-regression-checks) passed all 30 cases on the M1 Max. Formatting, both Clippy targets, 45 workspace tests, the separate client model audit, 1,062 block IDs and 899 item pictures passed. With this additional save path, reran formatting, Wasm Clippy, edges, draft, saves, conflict and roundtrip. Saved the academy in 662 ms, reopened without inputs in 1,016 ms and matched the full crop, decisions, layer 81 and 253 item totals. Rechecked 87 source hashes.
- Next, review the entire M05 change with Opus and resolve any findings before M06.

### M05.1 · 2026-12-27 · Retry a failed database operation

- Claude Opus 5.6 at high effort requested changes on 9d76051 through b30bbce. A database write failure advised restarting the app, which loses unsaved edits. Earlier browser simulations supplied their own text. Replaced that advice with a message specific to the operation, including the lookup before a save. Stale tokens still return a conflict. Read failures still offer Retry.
- Checked the actual failure in Chrome 159 at 820 × 610. Extended `interrupted.cjs` to hold SQLite's write lock until Save timed out. The response was 503 and the player saw “The library is busy. Keep this page open and try saving again.” Released the lock, used Undo and Redo and saved the same draft under the same ID. Repeated the lock for Rename and Delete. Rename kept the input and succeeded on retry. Cancel after a failed Delete reopened the same build. Reviewed all three captures. The server tests now check the exact response to a failed trigger for each operation and a closed database during lookup.
- Opus also noted the duplicate header in the compact screenshot. Resized the library 20 times. The DOM always had one header. Twelve immediate captures repeated the header and zero did after two animation frames. Checked the replacement capture and added a one-header layout assertion. `library.cjs`, server Clippy and the trigger test passed.
- Next, verify concurrent library reads and stale rename recovery before the re-review.

### M05.5 · 2026-12-27 · Protect an open revision during a save

- The Opus review and note 39 identified a race between reading metadata and reading its file. Readers now hold the referenced files until open or listing finishes. Saving can still write and publish a new revision. Retiring a superseded file waits for current readers.
- Ran all 11 server tests. A concurrent test saved 18 revisions while 32 list and open cycles ran. Each read returned the expected crop without a false damage warning and only one revision remained afterward. In Chrome 159, `manage.cjs` tried renaming an outdated card while another tab changed the build. Refresh library showed the newer name. Reviewed the stale rename capture and reran `conflict.cjs`.
- Next, verify and document the message for a disconnected server and repeat the M05 gate.

### M05.1 · 2026-12-27 · Explain a disconnected editing session

- In `disconnect.cjs`, stopped the server with an edited draft on screen. Chrome 159 kept Undo and explained that retry requires the same server session. After restart the request returned 409 and asked to reopen. The draft cannot be saved after the in-memory crop expires. Discard left the previous 7 × 3 × 3 build and all six item totals intact. Reviewed both messages at 820 × 610.
- Next, repeat regression, then ask Opus to check the revised M05 recovery paths.

### M05 · 2026-12-27 · Complete

- Claude Opus 5.6 at high effort returned **GREEN FLAG M05** for b30bbce through 6408b86 after the initial review of 9d76051 through b30bbce. It confirmed the SQL retry fix and reviewed the changed recovery screens and compact library.
- On 6408b86, formatting, 46 workspace tests, native and Wasm Clippy, the local client audit and all 31 [browser cases](../../verification.md#browser-regression-checks) passed. The separate registry check covered 1,062 block IDs and 899 pictures. All 87 source hashes matched. The academy file used 885,041 bytes. Save to viewer took 676 ms. Offline click to visible viewer took 1,018 ms in Chrome 159 on the M1 Max. Crop, decisions, layer 81 and 253 item totals matched. Repeated the concurrent save and read test 15 times.
- Checked all 20 visual rules with 67 synthetic screens. No open blockers. A failed commit may leave unreferenced files. The review also suggested restoring keyboard focus after a failed rename or delete. A stopped server cannot resume an unsaved crop.
- Next, test terrain proposals against the hand-labeled M00 examples.
