# M00 Foundation and prototypes

**Status** Done

**Depends on** None

[Roadmap](../../roadmap.md) · [Architecture](../../architecture.md) · [Interface](../../specifications/user-interface.md)

## Objective

Establish a local Rust application and test the assumptions most likely to affect import, extraction and rendering. Complete the design prototypes during this milestone.

## Tasks

- [x] **M00.1** Create the Cargo workspace. Serve a Leptos WebAssembly client and Axum API on loopback with one startup command. Connect SQLx to a local SQLite database. Keep local state, assets and build outputs out of Git.
- [x] **M00.2** Use Figma MCP to prototype the library, extractor and viewer with synthetic examples. Link the resulting frames and record interaction decisions in the interface specification.
- [x] **M00.3** Draw a small voxel scene and an aligned 2D layer using `wgpu` and WGSL. Probe picking, clipping and an unavailable WebGPU device.
- [x] **M00.4** Read a scratch Java 1.21 region using the planned Rust libraries. Compare a candidate terrain estimate with labeled examples of a cliff, stone foundation and basement.

## Acceptance criteria

The app starts offline after setup. All listeners bind to loopback. All three workspaces have linked prototypes. Each probe records its result, limitations and implications for the next milestone.

## Verification

Restart from a fresh data directory, inspect listeners and browser requests, and compare picked positions against fixture coordinates. Record missed foundation blocks and retained terrain separately. Document actual setup and test commands.

## Evidence

### M00.1 · 2026-12-26 · 095fb88 and 80f1c89

Follow the [setup and checks](../../../README.md). Tested on an Apple Silicon Mac with Rust 1.99.0 and wasm-bindgen CLI 0.2.131. Started twice with `CARGO_NET_OFFLINE=true BLUEPRINTS_DATA_DIR="$scratch" ./run.sh` using the same initially empty directory. A SQLite user-version marker survived restart and integrity checks passed.

- `lsof -nP -iTCP:4317 -sTCP:LISTEN` found only `127.0.0.1:4317`. Chrome requested the page, local JS, Wasm and `/api/status` from that origin. The header displayed SQLite 3.54.1. A simulated HTTP 503 left the viewport usable.
- The server tests cover persistence, invalid paths, a malformed database, private files, missing assets and rejected hosts and origins. Only the two required build outputs are served under `/pkg`. The current API is a connection check. M01 still needs a read-only world input path.

### M00.3 · 2026-12-26 · 72e4be5 and 80f1c89

In Chrome 159 on Apple Metal, the fixed watchtower projection and grid produced matching picks and pixel colors for stone (10, 9, 9) and the newly exposed copper (6, 7, 5). Picking a lower face changed the cut to its Y. Empty cells cleared selection. Repeat checks at 1280 × 840 and 900 × 700 used the canvas bounds to translate clicks.

Simulated missing WebGPU, no adapter, rejected device creation and device loss. Each showed a short diagnostic, hid the canvas and disabled the slider. Database status stayed visible. See the [browser checks](../../verification.md#desktop-probe-checks). The probe uses synthetic colors and rebuilds a small buffer on interaction. M02 needs movable camera picking. M03 must verify chunk seams, partial blocks and real models.

### M00.4 · 2026-12-26 · 75b2da6 and 4cf5de1

`cargo run --locked --offline -p minecraft --bin terrain_probe` generated a synthetic in-memory Anvil region and read it through fastanvil and fastnbt. The [Java 1.21 data version](https://raw.githubusercontent.com/misode/mcmeta/1.21-summary/version.json) was 3953. Chunk (0, 0), section -1 preserved the top-half, north-facing stair at (6, -5, 4). This exercise covers one section. M01 still needs to check an actual world and its data versions.

The estimator kept uncertain stone above a gap or masonry, or touching masonry. The comparison used hand-labeled cells and excluded air.

| Label | Error measured | Errors / labeled | Uncertain and kept |
| --- | --- | --- | --- |
| Foundation | Missed construction | 0 / 72 | 72 |
| Basement | Missed construction | 16 / 96 | 20 |
| Wall | Missed construction | 0 / 66 | 0 |
| Cliff | Retained terrain | 37 / 768 | 37 |
| Ground | Retained terrain | 54 / 1,008 | 54 |

The center of the buried floor looked like continuous natural stone. M06 should compare floor continuity across neighboring columns and section boundaries, retain manual corrections and rerun these counts. These numbers describe the fixture alone.

### Integrated checks · 2026-12-26

The [verification commands](../../../README.md#verify) passed with 14 Rust tests, formatting and native and Wasm Clippy checks. Formatting and the 14 tests passed again when the milestone closed on 2026-12-27, with no code changes in between.

> **M00.2 · 2026-12-26 to 2026-12-27 · complete**
>
> - Checked three viewer layouts in Figma's prototype player in Chrome, using a synthetic 148-block structure. Layouts A and B and the 2D grid were later removed. They remain in the Figma version history as "Before pruning".
> - Observed layer stepping in B and C, view switching in A and C, and the material scope switch in A and B updating the views and totals together.
> - The product owner chose [layout C](../../specifications/user-interface.md#viewer-layout) and dropped the 2D grid. See [D10 and D11](../../decisions/README.md#d10-inspect-layers-in-3d-only). The aligned 2D layer in the M00.3 probe predates this decision.
> - Applied the product owner's first Figma comments, recorded in [D12 to D14](../../decisions/README.md#d12-keep-the-original-position-and-orientation). Checked name editing, the Materials panel and its scope, a layer step and the complete model again in the prototype player.
> - Applied the second round of comments, recorded in D14. Checked Previous, Next, slider clicks on layers 2 and 6 and the return from the complete model to layers.
> - Prototyped raw resources for walkthrough 4, then reduced them to a plain list after the third round of comments, recorded in [D15](../../decisions/README.md#d15-show-raw-totals-from-default-recipes). Checked the tab for layer 4 and the whole build. The quantities follow the Java 1.21 recipe files, with one coal smelting eight items.
> - Prototyped the [library, extractor and error states](../../specifications/user-interface.md#library-and-extractor-layout). Checked walkthrough 1 from first launch to a saved build, including canceling the import, removing the cliff, undoing and redoing a mistake, showing terrain and restoring the foundation. Checked reopening, editing and deleting a build from the library. The error states were checked as images only.
> - Limits: Figma cannot accept typed text or rotate the camera, so the new name in walkthrough 2 and the orbit in walkthrough 3 need the running app.
> - Applied the fourth round of comments: icons on the requested buttons and build sizes in the library. Checked the card menu, Add, Terrain, Back and the complete model again in the prototype player.
> - The product owner approved the prototype and closed the milestone on 2026-12-27.
> - Next task and first action: start M01.1 by opening a scratch world from a folder and from a nested ZIP.
