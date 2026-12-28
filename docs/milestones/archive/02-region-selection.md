# M02 Region selection and 3D preview

**Status** Done

**Depends on** [M01](01-world-import.md)

[Roadmap](../../roadmap.md) · [Map and extractor](../../specifications/user-interface.md#library-and-extractor-layout) · [Extraction](../../specifications/extraction.md) · [Rendering](../../specifications/rendering.md)

## Objective

Select an approximate volume on the map, inspect it in 3D and refine its bounds before investing in detailed classification.

## Tasks

- [x] **M02.1** Let the player draw a rectangular footprint on the map. Reveal editable Bottom and Top fields and Continue. Show inclusive crop dimensions and source coordinates in the crop tools.
- [x] **M02.2** Read the intersecting sections on the backend. Retain the full crop and original block states independently of preview geometry. Start with the manual selection until [M06](06-extraction.md) adds suggestions.
- [x] **M02.3** Continue opens the 3D extractor preview. Use direct `wgpu` for orbit, pan, zoom, block picking and a visible boundary. Back returns to the map for adjustments.
- [x] **M02.4** Recompute affected data after bounds change. Discard stale previews if a newer request finishes first.

## Acceptance criteria

Map and preview identify the same blocks at both limits of each axis. A one-block selection measures 1 × 1 × 1. Changing the footprint or heights and continuing again can reveal an interior block without reimporting the world.

## Verification

Draw two different footprints across a chunk boundary and zero. Drag in both directions, type both heights and change them rapidly. Orbit and pick each corner against the fixture. Go back, revise the crop and verify only the latest preview appears. Preview a small academy building, expand to the surrounding complex and record latency and memory for each selection.

## Evidence

### M02.1 · 2026-12-27 · Inclusive footprints

- Ran `cargo test -p blueprint`, the Wasm Clippy check and `node tests/browser/{footprint,map}.cjs` as separate commands in Chrome 159 on macOS. Inspected the academy ZIP at spawn with an 83 × 58 × 150 outline.
- Crossing X 0 with opposite drags gave X -17 through 16 and Z -16 through 1 both times, 34 × 18 × 84 with Y -64 through 19. A click at zero with both heights -1 measured 1 × 1 × 1. Shift-drag kept the endpoints. A second footprint measured 30 × 53 × 84.
- Invalid heights and more than 64 million positions disable Continue. The same shared check caps horizontal reads at 4,096 chunks. The control supplies validated bounds, with the read and transition covered by M02.2 and M02.3.
- Next, read the selected sections and check for missing chunks before publishing a preview.

### M02.2 · 2026-12-27 · Retained crop

- Ran `cargo test -p minecraft crop_keeps` and `node tests/browser/crop.cjs` on macOS, plus native and Wasm Clippy. Checked all 525 positions across two signed chunks, including oppositely facing waterlogged stairs, six decorations, packed uniform sections and exclusions. Unpacking restored the same states. Partial payloads, ungenerated chunks, late revisions, oversize requests and cancellation published no usable preview. Chrome 159 recovered on the next Continue.
- Used the academy ZIP at X 685 to 723, Z 1186 to 1227, Y 91 to 240 and then X 577 to 761, Z 1094 to 1299, Y 70 to 319. From Continue to decoded selection took 206 and 815 ms respectively in a debug build with the map loaded. The larger transfer had 8,155,849 bytes, 1,184 palette entries and 16 decorations for 9,527,500 positions. These timings exclude drawing.
- Axum keeps the immutable volume. The browser receives a clipped section index per cell, or one for a uniform section, plus the shared palette and visual details for drawing and picking. Membership starts with the entire rectangle. Incomplete chunks and malformed supported decoration data stop the crop with a diagnostic.
- Next, draw exposed faces with WebGPU and verify orbit, pan, zoom and corner picks.

### M02.2 · 2026-12-27 · Neighboring painting centers

- Reproduced review note 08 with two synthetic paintings anchored at X -1 and stored at X 0. [MC-102223](https://mojira.dev/MC-102223) describes the even-width offset. The academy has no paintings to check directly.
- `cargo test --locked -p minecraft --test chunks` passed five cases. A one-block margin for entity reads preserved both paintings when only the anchors were inside. Including just their centers kept neither. A corrupt outside region did not block the crop, and a duplicate UUID received a stable suffix. Terrain is still required inside the bounds.
- Next, M02.3 continues with camera and picking checks.

### M02.3 · 2026-12-27 · Interactive WebGPU crop

- Ran `cargo test -p renderer`, native and Wasm Clippy, and `node tests/browser/preview.cjs` in Chrome 159 on macOS at 1280 × 840. A solid 67 × 18 × 41 test generated the exterior area only, across four mesh batches. The browser picked all eight corners from -1 to 16 on each axis after orbit. Fit, pan, cursor zoom and resize passed. Back restored the map and its fields. A new one-cell crop exposed an enclosed gold block at zero without another import.
- The first shader used a reserved WGSL identifier. A blank-frame check caught it. Renamed it, added a pipeline validation error path and made WebGPU warnings fail the browser harness. Subsequent runs rendered geometry and read back visible pixel IDs.
- Repeated the M02.2 academy ZIP selections in fresh browser and server processes. Timed Continue through rendering plus two animation frames with the map loaded. Used `ps` snapshots for the server and Chrome renderer and GPU processes immediately afterwards. RSS includes shared pages and is not peak or dedicated GPU memory.

| Crop | Time | Faces | Server RSS | Renderer RSS | GPU process RSS |
| --- | --- | --- | --- | --- | --- |
| 39 × 42 × 150 | 217 ms | 30,848 | 59 MiB | 344 MiB | 103 MiB |
| 185 × 206 × 250 | 835 ms | 606,710 | 77 MiB | 411 MiB | 108 MiB |

- Inspected both previews and the dashed boundary. Another run expanded the smaller bound via Back and picked stone at 697, 160, 1200 and 677, 201, 1204 respectively. These are colored cubes. M03 adds game models, decorations and layers. The renderer refuses more than 16 million exposed faces.
- Next, delay one result, change both the heights and footprint, and verify only the new preview appears.

### M02.4 · 2026-12-27 · Revision handling

- Ran `node tests/browser/revisions.cjs` in Chrome 159 on macOS. Held two completed data responses, changed Top seven times, changed Bottom, then redrew the footprint. Both obsolete jobs received DELETE. Released the held results in reverse order after the last crop was visible.
- Only the latest 1 × 1 × 1 preview remained. The GPU pick returned copper at 1, 2, 1. Back restored that exact crop and the original world handle. An obsolete POST or DELETE cannot replace a newer revision on the server.
- Formatting, workspace tests, native and Wasm Clippy, all six browser scripts and comparison of 87 input hashes passed. The backend rereads intersecting chunks after a change, reusing cached region bytes.
- Next, submit M02 for the required independent review before starting M03.

### M02.2 · 2026-12-27 · Empty region files and repair

- Opus 5.6 requested changes on 1955c83..4ee189c. A zero-byte entity file blocked an otherwise readable crop. The reader now treats a zero-byte region as having no entries. A crop still requires every terrain chunk.
- All six tests in `cargo test --locked -p minecraft --test chunks` passed. A crop with a zero-byte entity file kept the stair and sign. Empty terrain was ungenerated and refused. One-byte and 8,191-byte partial headers failed for both kinds of region.
- In Chrome 159, `node tests/browser/region.cjs` encountered a damaged entity record in an otherwise valid region, replaced the file with an empty one, then clicked Retry crop. It invalidated cached data, kept the same world handle and drew all 24 exterior faces.
- Next, strengthen the corner fixture and submit M02 for re-review.

### M02.3 · 2026-12-27 · Corner identities, recovery and repeat use

- Updated `preview.cjs` to check a different material at every corner. `edges.cjs` recovered from preview device rejection and loss, displayed the empty state, then picked bedrock at Y -64 and oak planks at Y 319. All eight browser scripts, 24 Rust tests, formatting and native and Wasm Clippy passed.
- Reopened the 185 × 206 × 250 academy crop 36 times through Back and Continue, collected browser garbage before each measurement, and picked the same center coordinate each time. Wasm linear memory stayed at 36.1 MiB. Chrome reported 105 DOM nodes and 39 listeners throughout. Summed renderer RSS rose from 406 MiB to 581 at cycle 12, 636 at cycle 24 and 640 at cycle 36. Server RSS ended at 77 MiB.
- A separate 12-cycle trial explicitly destroying devices and textures showed similar growth. The later plateau does not establish a cause. Repeat with textured geometry in performance testing.
- Next, re-review the M02 fixes with Opus 5.6.

### M02 · 2026-12-27 · complete

- After the first review, Opus 5.6 at high effort inspected 4ee189c..f4fb499 and gave GREEN FLAG M02. It verified the empty region fix and tests, Retry crop, the stronger corners and the repeated memory measurements.
- Ran the same preview checks on the folder. Both crops matched the ZIP in face counts, palette sizes, visual details and picked center blocks. Time to presentation was 218 and 821 ms. All 87 source hashes matched. Reopen the world after adding or deleting region files. Retry rereads an existing file.
- Next, M03.1 adds the matching local client JAR and game resource cache.
