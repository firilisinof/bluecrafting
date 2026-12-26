# M00 Foundation and prototypes

**Status** In progress

**Depends on** None

[Roadmap](../roadmap.md) · [Architecture](../architecture.md) · [Interface](../specifications/user-interface.md)

## Objective

Establish a local Rust application and test the assumptions most likely to affect import, extraction and rendering. Complete the design prototypes during this milestone.

## Tasks

- [ ] **M00.1** Create the Cargo workspace. Serve a Leptos WebAssembly client and Axum API on loopback with one startup command. Connect SQLx to a local SQLite database. Keep local state, assets and build outputs out of Git.
- [ ] **M00.2** Use Figma MCP to prototype the library, extractor and viewer with synthetic examples. Link the resulting frames and record interaction decisions in the interface specification.
- [ ] **M00.3** Draw a small voxel scene and an aligned 2D layer using `wgpu` and WGSL. Probe picking, clipping and an unavailable WebGPU device.
- [ ] **M00.4** Read a scratch Java 1.21 region using the planned Rust libraries. Compare a candidate terrain estimate with labeled examples of a cliff, stone foundation and basement.

## Acceptance criteria

The app starts offline after setup. All listeners bind to loopback. All three workspaces have linked prototypes. Each probe records its result, limitations and implications for the next milestone.

## Verification

Restart from a fresh data directory, inspect listeners and browser requests, and compare picked positions against fixture coordinates. Record missed foundation blocks and retained terrain separately. Document actual setup and test commands.

## Evidence

> **M00.2 · 2026-12-26 · partial**
>
> - Checked three viewer layouts in Figma's prototype player in Chrome, using a synthetic 148-block structure. See the [layout candidates](../specifications/user-interface.md#viewer-layout-candidates).
> - Observed layer stepping in B and C, view switching in A and C, and the material scope switch in A and B updating the views and totals together.
> - Remaining: the viewer layout choice, the viewer states and walkthroughs, and the extractor and library prototypes.
> - Next task and first action: record the chosen layout, then prototype walkthrough 3 in it.
