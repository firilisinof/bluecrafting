# M01 World import and map

**Status** In progress

**Depends on** [M00](00-foundation.md)

[Roadmap](../roadmap.md) · [World import](../specifications/world-import.md) · [First launch and map](../specifications/user-interface.md#library-and-extractor-layout) · [Recovery](../specifications/user-interface.md#recovery-in-the-running-app)

## Objective

Open a local vanilla Java 1.21 world and find a construction visually without starting Minecraft or changing the save.

## Tasks

- [x] **M01.1** Start with the single **Open a world** button and its leading icon. Open a local folder or ZIP read-only, including saves inside enclosing directories. Locate `level.dat` beside `region/`, let the player choose among multiple worlds and read the name, spawn and data version. Explain invalid or unsupported inputs. No client JAR is needed here.
- [ ] **M01.2** Adapt Deepslate's relevant data structures to Rust. Check chunk versions and decode region data with fastanvil and fastnbt, preserving block properties, block entities and supported decorations.
- [ ] **M01.3** Fill the window with the top-down map. Load tiles progressively near spawn. Support pan, zoom and a field for signed X and Z. Provide a way back to first launch if WebGPU fails. M05.2 adds the populated library.
- [ ] **M01.4** Show a progress bar while opening. Cancel returns to the previous screen, cleans up and ignores late results. Distinguish ungenerated terrain from read errors. Identify the failed chunk and reason and offer to choose another world.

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
