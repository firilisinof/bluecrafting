# M08 Performance and full workflow

**Status** Planned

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

None yet.
