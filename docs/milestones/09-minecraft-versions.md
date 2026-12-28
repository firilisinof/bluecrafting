# M09 Newer Minecraft versions

**Status** Ready

**Depends on** [M08](archive/08-performance.md)

[Roadmap](../roadmap.md) · [D18](../decisions/README.md#d18-support-java-versions-after-121) · [World import](../specifications/world-import.md) · [Materials](../specifications/materials.md) · [Rendering](../specifications/rendering.md)

## Objective

Open worlds saved by Java versions after 1.21 with the same accuracy as 1.21 worlds.

## Tasks

- [ ] **M09.1** List the Java releases after 1.21 from the official version manifest. For each one record the data version and what changed in the save folder, chunks, block and item lists, models and recipes. Write the supported set and any version left out, with the reason, in the [world import specification](../specifications/world-import.md).
- [ ] **M09.2** Read worlds from the supported versions, as a folder and as a ZIP. Refuse any other version with a message that names it.
- [ ] **M09.3** Use game data from the version of the world. Ask for the matching client JAR by its exact name, cache each version separately and store the version in the saved build. Builds saved in 1.0 must open unchanged.
- [ ] **M09.4** Cover the new blocks everywhere they appear, which means models, map colors, names, item mapping, recipes, terrain kinds and wand families. Extend the [recipe audit](archive/07-crafting.md#evidence) and the model audit to each version.

## Acceptance criteria

A real save from each supported release line opens, previews, counts, saves and reopens offline. The audits report no block without a model, name or map color, apart from listed exceptions. A 1.21 world and a 1.0 library behave as before.

## Verification

1. Run synthetic regions for every supported data version, plus one unsupported version on each side.
2. Open one real save per release line. If none is available locally, record which ones are missing and ask the product owner. Accepting the Minecraft license agreement is their decision.
3. Open the academy and a library saved with 1.0.0. Compare counts and materials with the archived results.

## Evidence

None yet.
