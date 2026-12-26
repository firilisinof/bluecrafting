# M08 Performance and full workflow

**Status** Planned

**Depends on** [M07](07-crafting.md)

[Roadmap](../roadmap.md) · [Rendering](../specifications/rendering.md) · [Blueprint format](../specifications/blueprint-format.md)

## Objective

Verify the full desktop workflow at academy scale without connecting to Minecraft.

## Tasks

- [ ] **M08.3** Profile large scenes. Optimize loading, memory and layer changes against the M03 baseline.
- [ ] **M08.4** Verify the complete workflow offline and document reproducible benchmark conditions, results and any remaining gaps.

M08.1 and M08.2, moving and rotating the build, were withdrawn by [D12](../decisions/README.md#d12-keep-the-original-position-and-orientation).

## Acceptance criteria

The complete workflow runs offline. On desktop, target 60 FPS during 3D navigation and under 100 ms for loaded layer changes. Report missed targets explicitly.

## Verification

Run import through material planning on Raya Lucaria and stress-test millions of blocks with a separate synthetic scene. Record device, browser, scene size, measured latency, frame times and memory. Confirm loopback-only operation.

## Evidence

None yet.
