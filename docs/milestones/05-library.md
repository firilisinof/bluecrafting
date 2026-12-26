# M05 Library

**Status** Planned

**Depends on** [M04](04-materials.md)

[Roadmap](../roadmap.md) · [Blueprint format](../specifications/blueprint-format.md) · [Extraction](../specifications/extraction.md)

## Objective

Reopen, rename and refine saved structures without the source world.

## Tasks

- [ ] **M05.1** Let the player exclude and restore individual blocks. Save the entire crop, including excluded blocks, properties, decorations, origin and selection decisions in the versioned compressed format.
- [ ] **M05.2** Track metadata in SQLite with SQLx. Generate thumbnails, show build dimensions and implement browsing, searching, reopening and managing library entries. Let the player rename a build here and in the viewer.

M05.3 and M05.4, named substructures and their materials, are deferred by [D13](../decisions/README.md#d13-defer-named-parts).

## Acceptance criteria

Saved selections survive a restart with the input world unavailable. A new name appears in both the library and the viewer. An unreadable blueprint produces a clear error without altering other entries.

## Verification

Round-trip a scratch volume with hidden blocks and an item frame. Restore an excluded block, rename the build, save and reopen. Simulate an interrupted write. Save the academy, disconnect the source and reopen it. Compare block states and counts before and after reopening.

## Evidence

None yet.
