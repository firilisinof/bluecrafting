# M03 Textured models and layers

**Status** Planned

**Depends on** [M02](02-region-selection.md)

[Roadmap](../roadmap.md) · [Rendering](../specifications/rendering.md) · [Interface](../specifications/user-interface.md)

## Objective

Read the same construction as a full model or a horizontal 3D cutaway. Preserve placement detail when switching views.

## Tasks

- [ ] **M03.1** Import vanilla assets from a local client JAR. Adapt Deepslate's relevant model resolution logic in Rust. Cache required resources outside Git and report missing models.
- [ ] **M03.2** Resolve geometry and textures by block state. Cover directional blocks, partial shapes, transparency, fluids and supported decorative elements.
- [ ] **M03.3** Implement layer stepping, a layer slider, optional dimming below the active layer and correct surfaces at cuts. Add the simplified color view.

M03.4, the 2D grid, was withdrawn by [D10](../decisions/README.md#d10-inspect-layers-in-3d-only).

## Acceptance criteria

Hiding higher layers exposes the underlying surfaces without holes. Orbiting the camera makes a block's orientation clear, and inspection names the block. Switching modes preserves the active layer and selected block when visible.

## Verification

Use a solid column, enclosed room, upside-down stairs, connected fences, water and decorations. Compare against known states from multiple angles and verify picking through a cut. Reopen offline. Measure frame times and loaded layer changes on the academy for comparison with [M08](08-performance.md).

## Evidence

None yet.
