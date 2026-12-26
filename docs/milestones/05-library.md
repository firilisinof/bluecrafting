# M05 Library

**Status** Planned

**Depends on** [M04](04-materials.md)

[Roadmap](../roadmap.md) · [Library and extractor](../specifications/user-interface.md#library-and-extractor-layout) · [Viewer](../specifications/user-interface.md#viewer-layout) · [Blueprint format](../specifications/blueprint-format.md)

## Objective

Reopen, rename and refine saved structures without the source world.

## Tasks

- [ ] **M05.1** Let the player exclude and restore individual blocks. Disable Save for an empty selection. Persist the full crop, including excluded blocks, properties, decorations, origin and decisions in the versioned compressed format. Open the viewer after a successful save.
- [ ] **M05.2** Track metadata in SQLite with SQLx. Support browsing and searching. Show thumbnails and names, with occupied X × Z × Y dimensions in smaller muted text below the name. Keep damaged cards visible with a warning and no size. Connect the map, viewer and Open a world to the library.
- [ ] **M05.5** Open the viewer from a thumbnail or name. In the card menu, Edit reopens the saved crop in the extractor without the world. Delete asks for confirmation and supports Cancel. Enable rename from the library and reuse the editable name in the extractor and viewer top bars, with a pencil, hover highlight, text input, Save and Cancel.

M05.3 and M05.4, named substructures and their materials, are deferred by [D13](../decisions/README.md#d13-defer-named-parts).

## Acceptance criteria

Saved selections survive a restart without the source. Editing an outer block updates the occupied dimensions when the extent changes. A saved name appears in both library and viewer. Cancel preserves the previous name or card. An unreadable blueprint leaves other entries usable. The library remains accessible without WebGPU.

## Verification

1. Empty the selection, check Save, then restore a block. Save a crop with an item frame, unequal axis lengths, internal gaps and excluded edges. Compare card dimensions with the included extremes. Restart without the world and restore an excluded edge via Edit.
2. Try several cards, type a new name, cancel, then save and reopen. Test both outcomes of Delete. Interrupt a write and try a damaged file. Cancel an import from a populated library and simulate missing WebGPU. Verify return to the library in both cases.
3. Save the academy, disconnect the source and reopen it. Compare block states and counts before and after reopening.

## Evidence

None yet.
