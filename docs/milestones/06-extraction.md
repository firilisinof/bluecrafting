# M06 Assisted extraction and correction tools

**Status** Planned

**Depends on** [M05](05-library.md)

[Roadmap](../roadmap.md) · [Extraction](../specifications/extraction.md) · [Blueprint format](../specifications/blueprint-format.md)

## Objective

Help the player separate construction from terrain, inspect ambiguous areas and recover from mistakes. Keep all named substructures under manual control.

## Tasks

- [ ] **M06.1** Run the terrain heuristic on the backend within the rough selection. Report progress and allow cancellation without losing the previous result.
- [ ] **M06.2** Include construction and uncertain blocks. Highlight uncertainty and let the player reveal excluded terrain and inspect cross sections.
- [ ] **M06.3** Add polygon selection, material filters, a brush and a bounded magic wand with direction controls and all four matching modes.
- [ ] **M06.4** Support additions, subtractions, undo and redo. Retain manual corrections during repeated detection and after saving.

## Acceptance criteria

Changing visibility leaves material counts intact. The wand respects bounds, reports limits and distinguishes block type from exact state. Manual decisions take precedence over automatic suggestions. A player can restore a basement block from the saved volume.

## Verification

Exercise a stone foundation touching a cliff, a grass courtyard and a buried room. Compare missed construction and retained terrain against M00's labeled cases. Audit a section of the academy, record corrections and verify identical selections after reopening. Cancel a running pass and confirm the prior state survives.

## Evidence

None yet.
