# M02 Region selection and 3D preview

**Status** Planned

**Depends on** [M01](01-world-import.md)

[Roadmap](../roadmap.md) · [Map and extractor](../specifications/user-interface.md#library-and-extractor-layout) · [Extraction](../specifications/extraction.md) · [Rendering](../specifications/rendering.md)

## Objective

Select an approximate volume on the map, inspect it in 3D and refine its bounds before investing in detailed classification.

## Tasks

- [ ] **M02.1** Let the player draw a rectangular footprint on the map. Reveal editable Bottom and Top fields and Continue. Show inclusive crop dimensions and source coordinates in the crop tools.
- [ ] **M02.2** Read the intersecting sections on the backend. Retain the full crop and original block states independently of preview geometry. Start with the manual selection until [M06](06-extraction.md) adds suggestions.
- [ ] **M02.3** Continue opens the 3D extractor preview. Use direct `wgpu` for orbit, pan, zoom, block picking and a visible boundary. Back returns to the map for adjustments.
- [ ] **M02.4** Recompute affected data after bounds change. Discard stale previews if a newer request finishes first.

## Acceptance criteria

Map and preview identify the same blocks at both limits of each axis. A one-block selection measures 1 × 1 × 1. Changing the footprint or heights and continuing again can reveal an interior block without reimporting the world.

## Verification

Draw two different footprints across a chunk boundary and zero. Drag in both directions, type both heights and change them rapidly. Orbit and pick each corner against the fixture. Go back, revise the crop and verify only the latest preview appears. Preview a small academy building, expand to the surrounding complex and record latency and memory for each selection.

## Evidence

None yet.
