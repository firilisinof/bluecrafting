# M08 Placement and performance

**Status** Planned

**Depends on** [M07](07-crafting.md)

[Roadmap](../roadmap.md) · [Rendering](../specifications/rendering.md) · [Blueprint format](../specifications/blueprint-format.md)

## Objective

Use the blueprint at a chosen destination in another world. Verify the full desktop workflow at academy scale without connecting to Minecraft.

## Tasks

- [ ] **M08.1** Select an anchor block, enter destination coordinates and rotate the placement in 90-degree increments. Show transformed positions and orientations during inspection.
- [ ] **M08.2** Apply placement consistently to the parent, overlapping parts and decorations. Save and reopen the transform without modifying source coordinates.
- [ ] **M08.3** Profile large scenes. Optimize loading, memory and layer changes against the M03 baseline.
- [ ] **M08.4** Verify the complete workflow offline and document reproducible benchmark conditions, results and any remaining gaps.

## Acceptance criteria

Every rotation keeps the anchor fixed. Four quarter turns restore positions and orientations. Material totals remain unchanged. On desktop, target 60 FPS during 3D navigation and under 100 ms for loaded layer changes. Report missed targets explicitly.

## Verification

Place an asymmetric fixture at (120, 64, -340). Check stairs, signs, a shared wall and decorations at every rotation. Reopen and compare. Run import through placement on Raya Lucaria and stress-test millions of blocks with a separate synthetic scene. Record device, browser, scene size, measured latency, frame times and memory. Confirm loopback-only operation.

## Evidence

None yet.
