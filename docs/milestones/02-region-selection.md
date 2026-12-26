# M02 Region selection and 3D preview

**Status** Planned

**Depends on** [M01](01-world-import.md)

[Roadmap](../roadmap.md) · [Extraction](../specifications/extraction.md) · [Rendering](../specifications/rendering.md)

## Objective

Select an approximate volume on the map, inspect it in 3D and refine its bounds before investing in detailed classification.

## Tasks

- [ ] **M02.1** Support a rectangular footprint and upper and lower block heights. Show the resulting dimensions and source coordinates.
- [ ] **M02.2** Read the intersecting sections on the backend. Keep original block states available independently of preview geometry.
- [ ] **M02.3** Render a basic 3D preview with direct `wgpu`. Add orbit, pan, zoom, block picking and a visible selection boundary.
- [ ] **M02.4** Recompute affected data after bounds change. Discard stale previews if a newer request finishes first.

## Acceptance criteria

Map and preview identify the same blocks at both limits of each axis. A one-block selection measures 1 × 1 × 1. Adjusting a bound can reveal an interior block without reimporting the world.

## Verification

Select a marked box that crosses a chunk boundary and repeat across zero. Check every corner against the fixture, drag in both directions and change height rapidly. Preview a small academy building, expand to the surrounding complex and record latency and memory for each selection.

## Evidence

None yet.
