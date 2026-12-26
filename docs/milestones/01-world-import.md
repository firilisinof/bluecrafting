# M01 World import and map

**Status** Planned

**Depends on** [M00](00-foundation.md)

[Roadmap](../roadmap.md) · [World import](../specifications/world-import.md)

## Objective

Open a local vanilla Java 1.21 world and find a construction visually without starting Minecraft or changing the save.

## Tasks

- [ ] **M01.1** Accept a world directory or local ZIP. Locate the world root, check the data version and explain invalid or ambiguous inputs.
- [ ] **M01.2** Adapt Deepslate's relevant data structures to Rust. Decode region data with fastanvil and fastnbt, preserving block properties, block entities and supported decorations.
- [ ] **M01.3** Load map tiles progressively near spawn. Implement pan, zoom and navigation to entered coordinates.
- [ ] **M01.4** Report background work, support cancellation and distinguish unreadable chunks from empty terrain.

## Acceptance criteria

The same world opens from a folder and a nested ZIP with matching coordinates and block data. An unsupported version or malformed archive produces an actionable error. Cancellation leaves the app ready for another import.

## Verification

Compare both forms of a scratch world with known blocks across negative coordinates and chunk boundaries. Check source files before and after import. Exercise corrupt data, unsafe ZIP paths and interrupted work. Open Raya Lucaria locally, locate the academy and record its actual data version, coordinates, time to first map and peak memory.

## Evidence

None yet.
