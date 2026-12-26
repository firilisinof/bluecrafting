# Verification plan

[Agent guide](README.md) · [Roadmap](roadmap.md) · [Product](product.md)

Use these checks to verify development work. Add the actual command or manual procedure and observed result to the milestone that owns each check. Only the milestone evidence records what has run.

## Small, reproducible cases

Build synthetic fixtures during development. Keep expected outcomes independent of the code under test. Once the relevant feature exists, repeat its checks when changing a dependency or shared data type.

| Case | What to construct | What to check |
| --- | --- | --- |
| Local runtime | Fresh data directory and an offline restart after setup | All listeners on loopback, no remote browser requests, same application and library available |
| Reader | One save as folder and nested ZIP, blocks crossing X = -1 and X = 0, signed Y, missing chunk | Same metadata and states, explicit missing data, unchanged source files |
| Visibility | Solid column across a section seam, enclosed room, partial blocks and decorations | Cut exposes the new top face, grid and pointer identify the same position |
| Selection | Stone cliff touching a foundation, buried room and planted courtyard | Review uncertain areas, correct the proposal, rerun and cancel without losing overrides |
| Overlap | Two 40-brick parts sharing 10 bricks and a common item frame | 70 bricks plus a single frame in the union, independent counts when viewed alone |
| Supplies | Door, double slab and nine stone brick stairs | [Item totals, recipe yields and leftovers](specifications/materials.md) match hand calculations |
| Persistence | Save a crop, remove source access, restore a block, interrupt a later save | Original states and last good revision survive |
| Placement | Known asymmetric offset and directional decoration | [Worked rotation](specifications/blueprint-format.md) matches in every view, item totals are invariant |

## Real-world benchmark

Use a private copy of [Ryuunin's Raya Lucaria Academy](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/). The page lists `elden_ring_v1_1.zip` and describes a Java 1.21 build. The archive contents, block count, dimensions and import performance are unverified. Check them directly when the importer exists.

1. In M01, record source label, actual data version, spawn and academy coordinates, time to first map, memory and decoding warnings. Confirm that the source was unchanged.
2. In M02 to M04, choose a repeatable crop around a recognizable building and a second crop covering the full complex. Record the bounds. Inspect a roof, a foundation and an interior. Audit a small layer by hand.
3. In M05 to M07, reopen the saved academy without the world. Select the Grand Library by hand. Check a shared boundary, compare suggestions with a labeled sample, restore excluded terrain and explain a recipe total.
4. In M08, move the anchor and rotate the saved structure. Verify positions at both ends of the build. Repeat a complete import-to-placement run offline.

If the download is missing or incompatible, record that limitation against the relevant check. Continue with controlled cases. An alternative world cannot establish that the academy works.

## Performance protocol

Use the same desktop, browser, viewport, camera path, layer sequence and crop for baseline and follow-up measurements. Record browser and GPU details, build configuration, selected volume, occupied block count, peak memory and cache state. Use a separate synthetic scene with millions of occupied blocks to avoid assuming the academy's size.

- **Navigation target** is 60 FPS. Record frame times while orbiting and crossing chunk boundaries, including stalls.
- **Loaded layer target** is under 100 ms from input to the first correct frame. Test consecutive steps, jumps and rapid reversals. Reject timings for frames with stale geometry or missing faces.
- Report cold import and first view separately. For warm interactions, record sample count, median and 95th percentile. Compare like-for-like runs.
- During an expensive operation, navigate where supported and cancel. Verify that the last valid state survives and that a superseded result cannot replace it.

Record missed targets and the affected scenarios. Keep proprietary world data, local paths and captured game assets out of the evidence.
