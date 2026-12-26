# M05 Library and named substructures

**Status** Planned

**Depends on** [M04](04-materials.md)

[Roadmap](../roadmap.md) · [Blueprint format](../specifications/blueprint-format.md) · [Extraction](../specifications/extraction.md)

## Objective

Reopen and refine saved structures without the source world. Let the player identify parts at any time while retaining their positions in the larger build.

## Tasks

- [ ] **M05.1** Let the player exclude and restore individual blocks. Save the entire crop, including excluded blocks, properties, decorations, origin and selection decisions in the versioned compressed format.
- [ ] **M05.2** Track metadata in SQLite with SQLx. Generate thumbnails and implement browsing, searching, reopening and managing library entries.
- [ ] **M05.3** Let the player define, rename and edit overlapping substructures. Preserve the parent coordinates and allow combined viewing.
- [ ] **M05.4** Calculate dimensions and materials for one or more parts and their individual layers. Count each shared position and decoration once.

## Acceptance criteria

Saved selections survive a restart with the input world unavailable. Two parts containing 40 stone bricks each, with 10 in common, require 70 bricks together. An unreadable blueprint produces a clear error without altering other entries.

## Verification

Round-trip a scratch volume with hidden blocks and an item frame. Restore an excluded block, edit a part, save and reopen. Simulate an interrupted write. Save the academy, disconnect the source and select the Grand Library from the saved crop. Compare block states and counts before and after reopening.

## Evidence

None yet.
