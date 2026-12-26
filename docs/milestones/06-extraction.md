# M06 Assisted extraction and correction tools

**Status** Planned

**Depends on** [M05](05-library.md)

[Roadmap](../roadmap.md) · [Extractor layout](../specifications/user-interface.md#library-and-extractor-layout) · [Extraction](../specifications/extraction.md) · [Blueprint format](../specifications/blueprint-format.md)

## Objective

Help the player separate construction from terrain, inspect ambiguous areas and recover from mistakes.

## Tasks

- [ ] **M06.1** Run terrain detection on the backend within the footprint. Test floor continuity across neighboring columns and section boundaries. Report progress, allow cancellation and keep manual selection usable if detection fails or is skipped.
- [ ] **M06.2** Include construction and uncertain blocks. Mark uncertainty with hatched outlines. Terrain toggles a dimmed view of excluded blocks. Support cross sections.
- [ ] **M06.3** Add Wand, Brush and Box, plus polygon footprints and material filters. Implement all four [wand modes](../specifications/extraction.md#selection-tools), directional constraints, bounded preview and a visible limit warning.
- [ ] **M06.4** Follow the tools with Add or Remove, then Undo and Redo. Put icons before tool, mode, history and Terrain labels. Group each stroke or operation into one edit. Allow clearing an override and preserve remaining corrections across detection and saves.

## Acceptance criteria

Terrain and cuts leave membership and material totals unchanged. The wand respects bounds and distinguishes block type from exact state. Manual decisions override suggestions. Clearing a decision restores the suggestion. A player can restore a basement block from the saved volume.

## Verification

1. Compare missed construction and retained terrain with [M00.4](00-foundation.md#evidence), including its 16 missed basement blocks out of 96. Exercise a grass courtyard, cliff and buried room.
2. Remove cliff blocks, show Terrain, restore the foundation and undo and redo several edits. Use Brush and Box outside the prototype's fixed targets. Check wand limits and opposite stair facings. Clear an override, rerun detection, then cancel another pass and check the prior result.
3. Audit a section of the academy, record corrections and verify identical selections after reopening without the source.

## Evidence

None yet.
