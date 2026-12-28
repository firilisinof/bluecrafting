# M09 Newer Minecraft versions

**Status** Done

**Depends on** [M08](archive/08-performance.md)

[Roadmap](../roadmap.md) · [D18](../decisions/README.md#d18-support-java-versions-after-121) · [World import](../specifications/world-import.md) · [Materials](../specifications/materials.md) · [Rendering](../specifications/rendering.md)

## Objective

Open worlds saved by Java versions after 1.21 with the same accuracy as 1.21 worlds.

## Tasks

- [x] **M09.1** List the Java releases after 1.21 from the official version manifest. For each one record the data version and what changed in the save folder, chunks, block and item lists, models and recipes. Write the supported set and any version left out, with the reason, in the [world import specification](../specifications/world-import.md).
- [x] **M09.2** Read worlds from the supported versions, as a folder and as a ZIP. Refuse any other version with a message that names it.
- [x] **M09.3** Use game data from the version of the world. Ask for the matching client JAR by its exact name, cache each version separately and store the version in the saved build. Builds saved in 1.0 must open unchanged.
- [x] **M09.4** Cover the new blocks everywhere they appear, which means models, map colors, names, item mapping, recipes, terrain kinds and wand families. Extend the [recipe audit](archive/07-crafting.md#evidence) and the model audit to each version.

## Acceptance criteria

A real save from each supported release line opens, previews, counts, saves and reopens offline. The audits report no block without a model, name or map color, apart from listed exceptions. A 1.21 world and a 1.0 library behave as before.

## Verification

1. Run synthetic regions for every supported data version, plus one unsupported version on each side.
2. Open one real save per release line. If none is available locally, record which ones are missing and ask the product owner. Accepting the Minecraft license agreement is their decision.
3. Open the academy and a library saved with 1.0.0. Compare counts and materials with the archived results.

## Evidence

### M09.1 / 2026-12-28 / Release inventory

- Compared the [19 stable releases](../specifications/world-import.md#supported-java-releases) in Mojang’s manifest from 1.21 through 26.4.1 with their release notes. Verified each manifest entry’s metadata digest. The data versions in mcmeta and minecraft-data agreed on all 19. Compared the block state schemas and counts of block, item, model and recipe IDs across adjacent releases. No release in that interval was omitted.
- Kept a comparison library from the 1.0.0 executable on Apple silicon. The default academy selection reopened offline in Chrome 159 after a server restart with the same selection bytes, 252 item rows, 93 raw resources and identical notices. All test files are outside Git.
- The table defines coverage to verify. Only a 1.21 save was available locally. Requested permission to generate newer test worlds before downloading game archives or accepting any terms.
- Next is M09.2. Check both save layouts and mixed-version chunks with synthetic folders and ZIPs.

### M09.2 / 2026-12-28 / Worlds and mixed chunks

- All 86 standard Rust tests, formatting and native and Wasm Clippy passed on Apple silicon. The four version tests cover every release as a nested folder and ZIP, both region paths, negative heights, four palette forms, sign text, decoration anchors, equipment, pots and conflicting versions. Checked named rejections below, inside and above the release list. A mixed tile kept both readable chunks, identified both failures individually and refused a crossing crop.
- Compared every academy chunk from the original folder and ZIP. Both yielded 28 terrain regions, 12,855 full chunks, 6,930 incomplete chunks, 12 stands, 12 banners, 29 signs and one hanging sign. All 87 source hashes matched. The comparison took 6.75 s for both inputs together.
- Chrome 159 passed the import, versions, map and footprint scripts. At 820 × 610 a map warning covered the crop failure. Hid the map warning until Adjust and put skipped worlds on an alert panel. The repeat at 820 × 610 and 1280 × 840 passed, including Tab, Enter, focus, reduced motion and overflow checks in the chooser. Reviewed ten synthetic chooser, error, map and crop images against D17. The hatching marks only unreadable terrain. No remaining visual failure in those cases.
- Newer saves still need real examples at the milestone gate. Next is M09.3, selecting and persisting the matching game data.

### D23 / 2026-12-28 / Bluecrafting

- The renamed launcher, native picker bundle, browser title, version header, script and Wasm passed their startup checks. No former name remained outside the archive and design links. The 1.0.0 library reopened offline with identical selection bytes, item rows, raw resources and notices.
- On Apple silicon, formatting, native and Wasm Clippy, 86 standard Rust tests, three 1.21 archive audits and 56 browser runs passed. Chrome 159 exercised the academy walkthrough, editing, saving, reopening and performance checks. All 87 source hashes matched. M09.3 is next.

### M09.3 / 2026-12-28 / Game data by release

- Formatting, both Clippy targets and 90 standard Rust tests passed on Apple silicon. All 19 synthetic client identities survived separate cache and build round trips. The loader rejected all 342 cross-version pairs, unknown IDs, a conflicting data version and snapshot flags. Cache eviction preserved active imports. The saved format and 1.21 cache path stayed unchanged.
- Chrome 159 opened 1.21.1 and 26.4.1 fixtures in separate windows. Identical blocks used different test pictures, names and recipe yields. Checked both compressed headers. Removed both inputs, restarted and resaved with the same reports and versions. Swapping the two caches prompted for the right release and left the other build usable. A real 1.21 JAR passed cancellation, recovery and restart. The 1.0.0 academy library still matched byte for byte on decisions and exactly on both lists and notices.
- Reviewed seven synthetic setup, loading and error images at 820 × 610 and 1280 × 840 against D17. Shortened the mismatch message so the last word no longer sits on its own. Tab, focus, Enter, retry and window bounds passed on repeat. No remaining visual failure in these cases.
- These tests establish release isolation. The newer real JARs and saves remain outstanding. Next is M09.4, auditing the mappings, models and recipes.

### M09.4 / 2026-12-28 / Block properties and map colors

- Compared surface colors with the union of the 1.21 and 26.4.1 block definition registries. Of 1,314 IDs, 268 previously used a single fallback. After adding material and dye rules, only air, cave air and void air have no surface color. Kept the fallback for unknown custom blocks. Colors on the map are approximate.
- Added counts for new multipart, layered and multi-face placements, terrain kinds and material families, including colored wool and concrete, shelves, resins and the newer stone sets. Formatting, both Clippy targets and 92 standard Rust tests passed. Checked single and split pale carpet, straw beds, wall and potted aliases, double slabs, survival restrictions, plant amounts, dye colors, oxidation and family boundaries.
- Chrome 159 passed versions, map, counts, catalog, wand and terrain, including all 2,010 cells of the cliff house and 245 raw or unresolved item pictures. A fresh copy of the 1.0.0 academy library still matched. The next part of M09.4 is the recipe audit and the model coverage check.

### M09.4 / 2026-12-28 / Recipe formats and defaults

- Added string ingredients, tags, short results, transmutation with a fixed item cost, optional smithing fields and counted cooking results. Separated variable and component-dependent recipes. Each release’s additional gathering IDs exist in the corresponding registry. The 41 new gathering rules in 26.4.1 do not leak into 1.21.
- On Apple silicon, 95 standard Rust tests, both Clippy targets, formatting and two 1.21 recipe audits passed. The archive yielded 1,258 fixed recipes, 32 dynamic, none invalid. Replayed 2,550 individual plans and all 850 products in both orders with exact supplies. All 899 item pictures loaded.
- Chrome 159 passed the two-version fixture, raw panel, missing recipe recovery and real academy resources. Both sets of 251 reports consumed the exact supplies. The 1.0.0 library still matched. Newer real recipe files are pending. The next part of M09.4 is the model, name and item picture audit.

### M09.2 / 2026-12-28 / Real saves and a format correction

- The [RestWorld test saves](../verification.md#real-java-saves) exposed two errors the synthetic data did not catch. In 26.4 the field became lowercase `status`, leaving 2,026 chunks unreadable. Six chunks across 26.3 and 26.4 contained sign components nested as deep as 187 levels. Updated the reader and fixtures. An iterative sign reader now keeps the visible text of those lines in order without raising the general NBT limit or storing actions.
- Compared every stored Overworld chunk in the original ZIPs and extracted folders of 1.21.11, 26.1, 26.2, 26.3 and 26.4. The two paths agreed on 26,919 full chunks, 10,854 incomplete and 107,935 matching rejections for unsupported versions. No other error remained. Those saves contain many older and prerelease chunks far from spawn. They stay hatched and outside valid crops.
- Chrome 159 compared the same crop in each ZIP and folder. All five volumes matched through the matching client prompt, including 76,252 bytes in 26.4. The additional crops around the deep signs matched in both 26.3 and 26.4. The 1.21 academy tower reached the 3D preview with 279 states and no missing models, saved and reopened offline with identical volume, selection, 98 items, 52 raw rows and one notice. All 87 source hashes matched. The next check is the same preview and restart on newer releases once matching clients are available.

### M09.4 / 2026-12-28 / Models and item pictures

- Added multi-axis rotations, sprite materials, the newer item definition tree, regular bed and sign models, copper chest skins and four static statue poses. Preserved the dark map color of chains across the ID change. Documented [composite picture and pose limitations](../specifications/rendering.md#changes-after-java-121).
- On Apple silicon, all 100 standard Rust tests, formatting and both Clippy targets passed. The [local audit](../verification.md#local-java-client-audits) matched the 1.21 registry, 1,062 block definitions, 1,925 referenced models, 29 explicit tint decisions, all 17 shulker boxes and 899 item pictures. No unexpected failure. Air has no surface and moving pistons keep their transient placeholder.
- Chrome 159 passed the two-version, models, colors, furniture, pots, containers, pictures, catalog and transparency checks. The two-version fixture uses separate legacy and modern item definitions. A fresh copy of the 1.0.0 library again gave the same decisions, 252 item rows, 93 resources and notices after restart without inputs.
- Next is matching the newer clients against the [release table](../specifications/world-import.md#supported-java-releases) and repeating the real save checks through offline reopen. The newer real client audits are still open.

### M09.4 / 2026-12-28 / All property combinations

- The [exhaustive check](../verification.md#local-java-client-audits) exposed 16 scaffolding states with four rail faces labeled `bottom`. Mapped that direction to the underside and added a regression. The model audit now bakes every referenced alternate model as well as a representative state per ID.
- On Apple silicon all 101 standard tests, both Clippy targets, formatting, three 1.21 audits, crafting replay and the expanded 26,684-state check passed. The [three empty geometry cases](../specifications/rendering.md#changes-after-java-121) match the client. Across 19 property reports, 570,023 single-state placements produced no unknown mapping. For the 18 newer versions this used generated cubes, images and registry paths. This checks IDs, special model paths and placement rules. The original geometry, names and recipes still require the matching client archives.
- All 57 regular Chrome 159 runs passed before the scaffolding correction. All 280 loaded layer changes were below 100 ms, with a maximum of 35.3 ms. Mean frame rates were 59.99 FPS on the academy and 60.01 FPS on the controlled scene. The 1.0.0 library and all 87 source hashes matched. RestWorld 1.21.4 and 1.21.9 added 18,972 matching full chunks. Chrome correctly reported the save labeled 1.21.5 as Java 1.21.5 Pre-Release 3 (4322) in both formats.
- Next is checking framed items and paintings in the real saves. The first run with generated resources surfaced missing decoration pictures.

### M09.4 / 2026-12-28 / Items in frames

- RestWorld 1.21.11 has 110 clocks in frames near spawn. Their textures have numbered names, so looking up the item ID alone missed all of them. Added the idle model lookup for framed and held items. All 102 standard Rust tests, formatting and both Clippy targets passed. The 1.21 archive resolved framed clocks, compasses and recovery compasses. The state and recipe audits passed again.
- In Chrome 159 checked real RestWorld folders and ZIPs for 1.21.4, 1.21.9, 1.21.11, 26.1, 26.2, 26.3 and 26.4 at X and Z -16 through 15, Y 96 through 119. With generated resource files the 2,115 palette entries and 562 rendered details resolved. All seven crops saved and reopened after a server restart with no inputs. Each volume, selection, item count, resource report and notice list matched its first read.
- The generated files used the corresponding registry paths, colored test pictures, simple cubes, unit painting dimensions and one smelting recipe. These runs test the offline workflow. The next check is repeating the client audits and previews with original resources, subject to permission.

### M09.4 / 2026-12-28 / Early pale garden recipes

- Compared nine [PrismarineJS datasets](https://github.com/PrismarineJS/minecraft-data/tree/master/data/pc) through 26.1 with the registry reports. All nine item ID sets matched and every block had a display name. The 1.21.3 crafting list included 14 pale garden block outputs absent from the base pack.
- Read the bundled Winter Drop recipes and item tags for pale oak and pale moss only on 1.21.2 and 1.21.3. Tested the ingredient counts and yields of all 14 outputs using generated archives with the independent crafting quantities. Both releases matched. The 1.21.1 and 1.21.4 controls imported none of the extras. A duplicate could not override a base recipe.
- Formatting, both Clippy targets, 102 standard tests, the 19 cache round trips, three real 1.21 client audits, the exhaustive state check and crafting replay passed. The 1.21.3 RestWorld ZIP and folder agreed on 5,895 full chunks, 7 incomplete and 30,747 matching unsupported-version errors. The next check is the same audit with newer real clients, including the pack structure.

### First review

- On 2026-12-28 Claude Opus 5.6 at high effort reviewed `6e92022..12efe9e`, the code, logs and 17 screenshots. The visual review passed. M09 needs changes. M09.4 remains open until all 19 original client archives pass the audits with property reports and matching real saves for each release line reopen offline. Include visual comparisons of context-dependent pictures and newer blocks in the next review.
- The reviewer gave a green flag for independent M10.1 through M10.4 using 1.21 and synthetic inputs after fixing findings 2 to 4. These concern inventory pictures, turtle helmets and the scope of the decoration audit. No further review is required to start that work. M09 must pass review before closing M10 or starting M11. Repeat affected M10 checks if any ID, property or family changes.
- The repeat suite passed all 57 browser runs. Both camera paths averaged 60 FPS. Across 280 changes the maximum time to the next frame was 33.9 ms. Chrome reopened the 1.21.3 crop with generated inputs, plus the 26.3 and 26.4 deep sign crops with 436 rendered details. The macOS chooser opened the academy ZIP, asked for `1.21.jar`, and the saved guide reopened with the same four layer 78 resource totals. All 824 requests stayed on loopback. The 102 release tests and all 87 source hashes passed.
- At review time there was no stable real save for 1.21.1, 1.21.2, 1.21.5 through 1.21.8, 1.21.10, 26.1.1, 26.1.2 or 26.4.1. The test set covers the release lines 1.21, 26.1, 26.2, 26.3 and 26.4.

### M09.4 / 2026-12-28 / Inventory selection and turtle shells

- Fixed findings 2 and 3. The inventory now uses the GUI case for [display context](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-4) even when a different held model is the fallback. Verified single and multiple contexts, fallback and an unrelated property. The texture path reports confirmed the new `turtle_scute` armor name from Java 1.21.2. Both the old and new names pass with only the corresponding texture present.
- All 104 standard tests, both Clippy targets and formatting passed. Restored the archived materials link by keeping the 1.21 rules and later additions under separate headings. Next is finding 4, extending the client audit to inventory items and decoration layers.

### M09.4 / 2026-12-28 / Inventory and decoration audit

- Fixed finding 4. The [expanded audit](../verification.md#local-java-client-audits) found missing held models such as chests, beds and banners, a missing shield picture and missing leather overlays. Added those paths. The real 1.21 archive passed for 1,332 inventory and held pictures plus air, 25 worn armor pieces, 23 sherds, 50 paintings and 43 banner patterns. All 105 standard tests, both Clippy targets, formatting, four local client audits, crafting replay and the 26,684 property combinations passed.
- Reviewed the Chrome 159 contact sheets at 30 px. Adjusted the shield angle to show the plate. The generated GUI pictures for 1.21.4, 1.21.11 and 26.4.1 showed green checks for the spyglass, trident and available spears. None showed the red held model. All 18 generated clients passed the picture and model path checks. They use substitute geometry and colors.
- Added real RestWorld saves for 1.21.6 and 1.21.8. The folders and ZIPs agreed on 14,608 and 14,676 full chunks respectively. The archive labeled 1.21.7 reports 1.21.8 in its metadata. All three crops reopened offline with matching data using generated resources.
- Finding 1 remains open. Next for M09 is running all 19 original client audits and the real save previews with matching clients, then resubmitting for review. The [limited green flag](#first-review) now permits independent M10 work, starting with default heights.

### M09.4 / 2026-12-28 / Worn heads

- Reproduced a stand with its skull floating in front of the post. Centered the skull at the neck using the [head layer dimensions](../specifications/rendering.md#changes-after-java-121). Tested bounds on regular and small stands with rotated heads. The two skeleton skulls now contribute six faces each, raising the expected academy count from 960,780 to 960,792.
- All 106 standard Rust tests, formatting, both Clippy targets, the complete 58-run Chrome 159 suite and the 1.21 archive checks passed. Offline reopening matched the 1.0.0 library. All 87 source hashes matched. The academy and controlled paths averaged 59.99 and 60 FPS. All 280 loaded layer changes reached the next frame in at most 35.1 ms.
- The synthetic stand comparison then exposed a backward carved pumpkin. Rotated ordinary worn blocks and confirmed a forward-facing pumpkin, skeleton skull and piglin head in Chrome. The model and layer checks passed again. A second 280 changes took at most 37.3 ms with 60.04 and 60.01 FPS on the two paths. M09.4 still needs the newer original clients.

### M09.4 / 2026-12-28 / Original clients and real saves

- Verified the size, SHA-1 and embedded ID of every client against the [official release metadata](../specifications/world-import.md#supported-java-releases). Used only local files in the app. No client code ran. All 19 original clients passed the [native audits](../verification.md#local-java-client-audits), including 40,982 referenced models, 570,023 state combinations, 27,991 inventory and held pictures plus air, 27,451 fixed recipes, 1,577 dynamic recipes and 55,107 individual crafting plans. Counts sum the releases. The documented [empty geometry](../specifications/rendering.md#changes-after-java-121) and survival limitations still apply.
- The first previews found 44 missing models in 26.3, 45 in 26.4 and eight in 26.4.1. A bare ID can mean a default state even for a block with properties. Restored the defaults before upgrading older chunks. A regression test failed on a stair with no facing and now passes for both input formats. Compared all 1,286, 1,311 and 1,311 defaults respectively, including the exceptions for bamboo saplings and sea lanterns. Across the 19 saves, all 3,833,772 palette entries in readable full chunks matched their version’s property schema.
- Compared every stored Overworld chunk between the folders and ZIPs. Both paths agreed on 94,265 full chunks, 60,563 incomplete chunks and 229,947 matching version rejections in mixed saves. Rejected chunks stayed inaccessible. The 1.21 academy and the eight new server saves used strict comparison.
- In Chrome 159 opened each folder and ZIP, compared the crop bytes, loaded the original matching client, checked the preview and material counts, saved and restarted with both files disconnected. All 19 volumes, selections, item rows, raw resources and notices matched. All 3,414 states and 805 decorations in these previews had models. The 26.4 case had 169 item rows, 103 raw resources and 13 notices.
- Used the academy for 1.21 and [RestWorld](../verification.md#real-java-saves) for 1.21.3, 1.21.4, 1.21.6, 1.21.8, 1.21.9, 1.21.11, 26.1, 26.2, 26.3 and 26.4. For 1.21.1, 1.21.2, 1.21.5, 1.21.7, 1.21.10, 26.1.1, 26.1.2 and 26.4.1, generated a small house in each release’s official server after checking the download and receiving permission. Each server used a temporary directory, a loopback listener and no outbound connections. Stopped the servers before importing.
- Formatting, both Clippy targets and 115 regular Rust tests passed. The added default properties apply only to 26.3 and later chunks. They leave the 1.21 labels and heights unchanged. The picture check revealed a gray leather tunic in the inventory. Next is correcting that tint and repeating the checks before review.

### M09.4 / 2026-12-28 / Leather and final picture checks

- The inventory test found zero brown pixels in an undyed leather tunic at 30 px. Applied the default dye and a separate untinted overlay in Materials, on held items and in frames. Verified both sides of a held tunic with the default color and a custom blue dye. The new browser check passed with all 19 original clients.
- Compared 19 inventory sheets and 22 synthetic model views. Reviewed all ten distinct images against the [visual checks](../specifications/user-interface.md#visual-review). Verified readable signs, bed halves, four copper golem poses, chest oxidation, connected ice, aligned stand heads, tridents, spyglasses and spears. Copper poses remain static approximations. The checks use locally rendered pictures and keep the original assets out of the repository.
- Repeated all 19 client audits, folder and ZIP previews and offline restarts. Formatting, both Clippy targets, all 116 regular Rust tests and all 59 browser runs passed. All 87 source hashes matched. The comparison build from 1.0.0 kept every decision, 252 item rows, 93 resource rows and all notices. All 280 layer changes took at most 35.1 ms. The two camera paths averaged 59.98 and 60 FPS.
- Next is the M09 review. All four original findings have supporting evidence. Keep M09 open for that decision.

### Final review

On 2026-12-28 Claude Opus 5.6 reviewed the changes through `b225b44` at high effort and gave M09 the green flag. It closed all four findings after checking the implementation, tests, verification logs and the ten new images. The first review covered the other 17 images. The reviewer used the recorded test results. It did not repeat the runs.

The [19 supported releases](../specifications/world-import.md#supported-java-releases) all passed with original game data. Eight patch saves cover a small house and one decoration each. The broader examples come from the academy and RestWorld. A damaged texture cache can still omit individual decoration details. The [rendering limits](../specifications/rendering.md#changes-after-java-121) include wings on armor stands.

Removed the temporary server installations and their license files after verification. The local test inputs stay outside Git. Next is [M10.3](10-selection.md#tasks), comparing the terrain detectors.
