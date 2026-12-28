# M01 World import and map

**Status** Done

**Depends on** [M00](00-foundation.md)

[Roadmap](../../roadmap.md) · [World import](../../specifications/world-import.md) · [First launch and map](../../specifications/user-interface.md#library-and-extractor-layout) · [Recovery](../../specifications/user-interface.md#recovery-in-the-running-app)

## Objective

Open a local vanilla Java 1.21 world and find a construction visually without starting Minecraft or changing the save.

## Tasks

- [x] **M01.1** Start with the single **Open a world** button and its leading icon. Open a local folder or ZIP read-only, including saves inside enclosing directories. Locate `level.dat` beside `region/`, let the player choose among multiple worlds and read the name, spawn and data version. Explain invalid or unsupported inputs. No client JAR is needed here.
- [x] **M01.2** Adapt Deepslate's relevant data structures to Rust. Check chunk versions and decode region data with fastanvil and fastnbt, preserving block properties, block entities and supported decorations.
- [x] **M01.3** Fill the window with the top-down map. Load tiles progressively near spawn. Support pan, zoom and a field for signed X and Z. Provide a way back to first launch if WebGPU fails. M05.2 adds the populated library.
- [x] **M01.4** Show a progress bar while opening. Cancel returns to the previous screen, cleans up and ignores late results. Distinguish ungenerated terrain from read errors. Identify the failed chunk and reason and offer to choose another world.

## Acceptance criteria

The same world opens from a folder and a nested ZIP with matching metadata and block data. Entering X and Z reaches the expected map location. An unsupported version or malformed archive produces an actionable error. After cancellation or a failed read, the player can open another world without restarting. Neither source changes.

## Verification

1. **Start M01.1** with one scratch save as a folder and inside a nested ZIP. Compare name, spawn and version. Check source bytes before and after. Try multiple roots, missing metadata, an unsupported version, a truncated ZIP and unsafe archive paths.
2. Compare known blocks across zero and chunk boundaries. Type negative coordinates. Cancel mid-import, immediately open another world and check for stale results. Test a corrupt chunk, retry and simulate unavailable WebGPU.
3. Open Raya Lucaria locally, locate the academy and record actual data versions, spawn, academy coordinates, time to first map and peak memory.

## Evidence

### M01.1 · 2026-12-27 · read-only inputs

- `cargo test --locked -p minecraft` compared the same synthetic save in a folder and a nested ZIP. Both returned Harbor World, spawn (-1, -5, 20) and version 3953. The tests compared every input byte, listed two valid roots alongside an unsupported one and rejected missing metadata, a truncated archive, traversal, links and excessive NBT depth.
- Chrome 159 on Apple Silicon opened Ryuunin's academy from the original ZIP and a separately selected enclosing folder. Both returned Elden Ring, spawn (591, 110, 854), version 3953. The ZIP and all 86 save and companion file hashes matched afterward. A separate inventory found version 3953 in 19,785 terrain and 1,174 entity chunks. M01.2 still needs to check decoded states.
- The Mac panel accepted both file and directory settings. Browser checks used the launch-time `BLUEPRINTS_WORLD` path to exercise each input without a manual dialog. The first screen at 1440 × 900 had a single centered 126 × 32 button with a 16 × 16 folder icon. The local API accepts no source path from the browser.
- Next, decode crossing chunks, block states and decorations in M01.2.

### M01.2 · 2026-12-27 · Java chunk reader

- `cargo test --locked -p minecraft --test chunks` checked opposite stair states at X = -1 and 0, negative Y, singleton palettes, decorations, missing entity regions, missing and incomplete terrain, invalid chunk versions, corrupt lengths, gzip, zlib, uncompressed and LZ4 streams and external .mcc files. Sign commands, container contents and unrelated entities were absent.
- `cargo run --locked -p minecraft --example check_world -- "$FOLDER" "$ZIP"` compared decoded terrain and visual details for Ryuunin's academy in both inputs. All 28 Overworld region lists matched. The reader found 12,855 full chunks, 6,930 with earlier generation status, 12 armor stands, 12 banners, 29 signs and 1 hanging sign. No mismatches or decode errors. The two-input diagnostic took 45.6 seconds with a 630 MiB peak resident set on Apple Silicon. This is a full scan, separate from first-map timings.
- [Deepslate block states](https://github.com/misode/deepslate/blob/main/src/core/BlockState.ts) and [chunk addressing](https://github.com/misode/deepslate/blob/main/src/core/Chunk.ts) informed the Rust representation. See the [MIT notice](../../../crates/minecraft/DEEPSLATE-LICENSE). Read-only region indexes are cached up to 96 MiB per source. Only full chunks can supply a crop.
- Next, stream visible tiles near spawn for M01.3.

### M01.1 follow-up · 2026-12-27 · native chooser

- The macOS 27.3 panel initially navigated into a folder when only ZIP was in the type filter. Added the folder type and built a named AppKit helper with the Xcode command line tools. With no source environment variable, used Open a world in Chrome 159 and selected the enclosing academy folder, then the ZIP. Both returned Elden Ring, spawn (591, 110, 854) and version 3953. Cancel on the third panel restored first launch. Rechecked all 87 hashes.
- Added a regression assertion for the unsupported Java 1.21.1 (3955) message. No format upgrade or source write occurs.

### M01.3 · 2026-12-27 · progressive map

- On the academy ZIP in Chrome 159 at 1280 × 840, the center of spawn was (591, 854), surface Y 109. Panning south and zooming out exposed the main academy near (636, 1225) and a northern group near (716, 1000). The folder and ZIP produced identical screenshots. `node tests/browser/map.cjs` checked input (-17, -65), invalid input, pan, zoom, spawn, resize, library and recovery from four WebGPU failures. All network requests stayed on loopback.
- Used a new dev server per input (Apple Silicon, 32 GiB, warmed filesystem) with a launch-time path. Timed from clicking Open a world to the first animation frame after the first textured map submission completed. Folder 146 ms, ZIP 230 ms. The 40 tiles finished within one second in both checks. Peak server RSS from wait4 was 58.4 MiB and 50.0 MiB respectively. These are individual runs with no user selection delay.
- One worker decodes 16 chunks per 64 × 64 tile. The browser requests five tiles at a time in center-first order, keeps at most 1,024 GPU slots and drops offscreen replies. Rust tests check that surface elevations and ungenerated cells remain distinct across zero.
- Next, verify mid-import cancellation and recovery from damaged world data in M01.4.

### M01.4 · 2026-12-27 · cancellation and recovery

- `node tests/browser/import.cjs` ran offline in Chrome 159 against a disposable input and database. Held a completed response while the progress bar showed, canceled, observed DELETE 204 and GET 404 for the old handle, opened a new save immediately and released the stale response. The new name and map stayed visible. The Rust source test separately interrupts indexing.
- Missing tiles showed Ungenerated. Jumping from spawn into damaged r.2.0.mca marked only unreadable tiles. Spawn returned to the intact map in the same session. A truncated region identified chunk (0, 0), r.0.0.mca and the header error. Choose another recovered from that, Java 1.21.1 and a malformed ZIP, then opened the second of two saves without a restart.
- Cancel discards input handles, including the native picker process if pending. No archive members are written to disk. Expired sessions are reaped. The browser checks run with remote requests blocked.
- The first review covered the implementation and evidence above.

### M01.2 follow-up · 2026-12-27 · repeated region reads

- Repeatedly opened the private ZIP, jumped to both world limits and (635, 1225) and returned to the library. On Chrome 159 after 18 opens, server RSS rose to 419 MiB. A separate 24-cycle API check showed 546 MiB of empty large allocations in vmmap with only 290 KiB live in the default heap.
- Read each capped file or ZIP member into one buffer of its advertised size and share that buffer with fastanvil. The same browser sequence ended at 46 MiB RSS, with Y 290 at the main academy roof on each completed visit. The API sequence ended at 32 MiB RSS. All source hashes and reader tests passed.

### M01.4 follow-up · 2026-12-27 · first review

- Opus 5.6 requested changes on 8bdb0f2..7d72aff. The original cancel path discarded a previous map, and Retry could reuse a damaged region. The importer now keeps active and pending handles separate, preserves the underlying page and evicts cached region data on a user retry.
- `node tests/browser/import.cjs` canceled Choose another on a damaged map and on a version error. The map retained the same handle, returned HTTP 200 on that handle, and kept X 12, Z 9. The version error reappeared on the other cancel. The test repaired a cached invalid length inside a correctly framed region, clicked Retry and observed Y 15 on the replacement stone layer, then navigated to fresh tiles.
- A damaged chunk marks its whole 64 × 64 map tile unreadable. The rest of the map remains usable. Reopen a ZIP if the archive itself has been replaced.

### M01 · 2026-12-27 · complete

- After the first review, Opus 5.6 at high effort read 7d72aff..4188353, the regression tests and their output. It cleared both findings and gave GREEN FLAG M01. Formatting, all 17 Rust tests, native and Wasm Clippy with warnings denied, both browser tests and the native Cancel path passed.
- Repeating the academy comparison with the shared region buffer found the same 12,855 full and 6,930 incomplete chunks and the same decorations in both inputs. Peak server-side diagnostic RSS was 305 MiB. All 87 source hashes still matched. Reopen the world to discover a newly added region or external chunk file.
- Next, draw and revise a rectangular footprint in M02.1.
