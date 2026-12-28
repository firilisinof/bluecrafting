# M10 Precise selection

**Status** Done

**Depends on** [M09](09-minecraft-versions.md)

[Roadmap](../roadmap.md) · [D19](../decisions/README.md#d19-start-the-crop-at-the-building) · [D20](../decisions/README.md#d20-make-terrain-detection-and-the-wand-precise) · [Extraction](../specifications/extraction.md) · [Version 1.0 evidence](archive/06-extraction.md#evidence)

## Objective

Outline a building and get that building, with few corrections and tools that make the remaining ones quick.

## Baseline

Measured on version 1.0.0 with the academy world on 2026-12-28, except where noted.

| Case | Result in 1.0 |
| --- | --- |
| Lodge, X 634 to 662, Z 836 to 864, default heights | Bottom starts at -64. 37,197 blocks included after detection |
| Same lodge from Y 95 | 1,726 blocks included |
| Round tower, X 582 to 608, Z 879 to 905, default heights | 33,375 blocks included |
| Same tower from Y 95 | 1,211 blocks included. The saved build is 15 blocks tall but the viewer counts 106 layers |
| Academy, uncertain blocks, recorded in [M06](archive/06-extraction.md#evidence) | 181,141, including 114,855 plain stone |
| Academy, two labeled sections, recorded in M06 | 61 corrections, with 3 construction blocks missed and 58 terrain blocks kept |

The wand on the full academy, with default options and Remove:

| Clicked block | Selected |
| --- | --- |
| Stone in the left hall wall, 650, 212, 1260 | 4,096 scattered blocks, limit reached |
| Stone at the hall roof, 643, 246, 1237 | 4,096 blocks, limit reached |
| Deepslate bricks in the tall tower, 678, 217, 1204 | 26 blocks |
| Light gray concrete powder in the right hall, 712, 181, 1153 | 3 blocks |
| Smooth basalt in the cliff, 656, 133, 1264 | 264 blocks |

One material per click takes too much in plain stone and too little in a decorated wall.

## Tasks

- [x] **M10.1** Propose Bottom and Top from the ground and the blocks inside the outline. Leave underground terrain out and extend down when there is a built basement or foundation. Show the proposed heights in the existing fields so the player can change them. In the viewer, count layers from the first occupied layer to the last.
- [x] **M10.2** Label more buildings before changing the detector. Cover at least the lodge, the round tower, a building on a slope, one with a basement and one made of natural stone. Label whole small buildings where possible. Keep some of them unseen until the detector is final.
- [x] **M10.3** Replace the column rules with a detector that looks at the whole structure. Compare at least two approaches on the labels and record why one won. Reduce both the corrections and the share of uncertain blocks.
- [x] **M10.4** Make the wand select the part the player meant, such as a wall with its mixed materials, a roof, a floor or a patch of ground. Stop at the edges of that part. Let the player grow, shrink, add to and subtract from the selection before applying it. The default options must be useful on the clicks in the baseline.

## Acceptance criteria

- With untouched heights, the lodge and the round tower include their whole building and nothing below its lowest built block except the ground it stands on.
- The two academy sections need at most 30 corrections and miss at most 3 construction blocks. The unseen buildings are reported separately, without tuning to them.
- Each wand click in the baseline selects one recognizable part of the building or the cliff, without reaching the limit.
- Undo, manual decisions, saved builds and the 1.0 speed limits still hold.

The 30 corrections are a target proposed by the reviewer, about half the 1.0 result. If it cannot be met, record the best result and why.

## Verification

1. Repeat both baseline tables and publish the new numbers beside the old ones.
2. Run the labeled cases, including the ones kept unseen.
3. Extract the lodge, the round tower and the academy in the running app from a fresh outline. Record the clicks needed and keep before and after screenshots for the product owner.

## Evidence

### M10.1 / 2026-12-28 / Height suggestions and guide layers

Replayed the outlines on the 1.0.0 app and again after the [height change](../specifications/extraction.md#propose-heights). Used the same Java 1.21 ZIP, the local 1.21 client, temporary libraries, Apple silicon and Chrome 159. The detector is unchanged in these measurements.

| Untouched outline | Included in 1.0 | Proposed Y, inclusive | Included after M10.1 | Layers before / after | Release of pointer to enabled Continue |
| --- | ---: | --- | ---: | ---: | ---: |
| Lodge | 37,197 | 95 to 107 | 1,726 | 384 / 13 | 27 ms |
| Round tower | 33,375 | 94 to 109 | 1,231 | 384 / 16 | 26 ms |
| Academy | 2,023,907 | 62 to 318 | 315,279 | 384 / 257 | 182 ms |

- From the map, entered X and Z, dragged one rectangle and clicked Continue. Accepted both heights and left detection on. The first run also needed the 1.21 file. Captured each map, crop, preview and first layer locally before and after the change. The tower includes the downhill edge at Y 94. With manual heights 95 through 200 it still includes 1,211 blocks and now shows 15 layers instead of 106. A saved guide and its library card use the same height.
- The initial academy suggestion extended to Y 55. A chain, an underground room and the foundation had adjacent elevations but were far apart. Requiring a spatial connection kept the foundation from Y 63 with one supporting layer. Two smaller outlines over the masonry also started at 62. A controlled basement crossing both horizontal tile seams and a section boundary kept its stone floor at -9.
- A delayed suggestion could insert a digit between focus and typing. Deferred that field until input or blur. Confirmed both cases, a superseded request, polygon changes, manual entry after a failed scan and Back. The viewer omits only exterior gaps. Checked the first and last included positions, a gap above a door, a free decoration, Find, material offsets, Undo, Save and offline reopening. The academy walkthrough now expects 249 occupied layers in the manual 250-layer crop. Y 319 is empty.
- All 113 standard Rust tests, formatting and both Clippy targets passed. The new browser script passed three consecutive repeats. Footprint, Polygon, Layers, Draft, Saves, Walkthrough, Terrain, Crop, Notices, Raw and Performance passed. All 280 layer changes took at most 35.2 ms. The two camera paths averaged 59.99 and 60 FPS. Reviewed six [visual checks](../specifications/user-interface.md#visual-review) at 820 × 610 and 1280 × 840.
- The full browser run caught an obsolete Models test. Its first layer key press moved past the placeholder because Y 0 is empty. Verified white (255, 255, 255) on layer 1 and dim blue (85, 141, 206) on layer 2, then completed all 59 browser runs and the 1.21 client audits.
- The lodge still includes a sheet of grass. The tower has stray hillside blocks. Next is M10.2, labeling these and other buildings before changing the detector.

### M10.2 / 2026-12-28 / Whole-building labels

Labeled every nonempty block in the new crops. For the real save, inspected raw horizontal and vertical sections before writing the labels. Scored the existing detector against them afterward. The unit is a position, so a sign and its text share one label. A missed block needs Add, an extra one needs Remove. Uncertain blocks start included and can be right or wrong.

| Calibration case | Building | Surroundings | Missed | Extra | Uncertain |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lodge, proposed heights | 885 | 1,024 | 0 | 841 | 970 |
| Round tower, proposed heights | 681 | 1,813 | 28 | 578 | 803 |
| Timber house on grass | 320 | 553 | 0 | 553 | 569 |
| Plain stone room on rock | 376 | 2,001 | 4 | 39 | 411 |
| Hillside terrace on piers | 468 | 1,911 | 0 | 129 | 278 |
| Cellar with a plain stone floor | 453 | 3,822 | 0 | 96 | 258 |
| Walled garden | 254 | 532 | 0 | 469 | 635 |

- Lodge includes the campfire below the cauldron, pots, wall trim and roof. The winding path and meadow are outside. Tower includes the landing, draped leaves and exposed downhill wall to Y 94. The buried strip of rock under the soil, approach path and nearby fences are outside. Both decisions about the boundary are judgments, especially where identical stone meets a hill.
- The [five controlled builds](../../crates/extraction/tests/buildings.rs) distinguish a nearby tree from a planted one, a stone floor from the rock beneath it, and cellar walls from surrounding soil. `cargo test -p extraction --test buildings -- --nocapture` checks the label counts and reports the errors. Also repeated the established academy sections with the original 61 errors. Both of those sections are now regression cases.
- Reserved four separate crops. A constructed tree with roots and branch tips has 797 building blocks and 7,638 surrounding blocks. A ruined bell tower with a west stairway has 1,429 and 14,037. The two controlled cases are a bridge over water (279 and 3,067) and a cabin cut into a bank (168 and 2,250). Recorded the real label and volume checksums privately. Saved a baseline executable and skipped both old and new predictions for all four until the detector is frozen.
- The extraction tests and Clippy passed. Next is M10.3, comparing detection approaches on the calibration cases before opening the reserved results.

### M10.3 / 2026-12-28 / Test limits before opening the reserved cases

For each whole build, aim to miss at most 2% of its construction and keep at most five extra blocks per hundred building blocks. Round down. Count additions and removals separately. The lower limit on misses reflects how easy it is to overlook a missing step or piece of a wall. These are evaluation targets. Publish any miss without changing the labels or tuning the detector to those cases.

| Reserved case | Construction | Maximum missed | Maximum extra |
| --- | ---: | ---: | ---: |
| Constructed tree | 797 | 15 | 39 |
| Bell tower and west stair | 1,429 | 28 | 71 |
| Ravine bridge | 279 | 5 | 13 |
| Buried cabin | 168 | 3 | 8 |

Keep the lodge, round tower and the five controlled calibration buildings complete. The [academy acceptance criteria](#acceptance-criteria) still apply to the two established sections.

### M10.3 / 2026-12-28 / Detector choice

Compared two native implementations with the same crops, heights, masks and labels. A flood from the bottom and sides followed face connections through soil and supported rock. It stopped beside manufactured blocks and grew into plants. The [second approach](../specifications/extraction.md#terrain-detection) also checks the shape of the whole structure, including enclosed floors, terraces, rock beds, detached fragments and suspended masonry. Each pair below gives **missed construction / extra terrain**.

| Case | Original rules | Flood | Structure |
| --- | ---: | ---: | ---: |
| Lodge | 0 / 841 | 27 / 3 | 0 / 0 |
| Round tower | 28 / 578 | 59 / 97 | 0 / 9 |
| Timber house | 0 / 553 | 0 / 0 | 0 / 0 |
| Stone room | 4 / 39 | 99 / 0 | 0 / 0 |
| Hillside | 0 / 129 | 0 / 0 | 0 / 0 |
| Cellar | 0 / 96 | 34 / 160 | 0 / 0 |
| Walled garden | 0 / 469 | 130 / 0 | 0 / 0 |
| Academy, Z 1,199 | 0 / 22 | 13 / 2 | 0 / 6 |
| Academy, Z 1,250 | 3 / 36 | 13 / 1 | 0 / 0 |

- Chose the second approach. The flood lost stone floors and planted soil. It needed 29 corrections across the two academy sections, including 26 missed building blocks. The selected detector needed six removals, five stones and one grass block. All 280 positions on the third tower slice stayed included.
- In the same Y 70 to 319 academy crop, uncertain positions fell from 181,141 of 1,711,463 (10.58%) to 60,865 (3.56%), including 16,925 plain stone. The flood left 147,609 uncertain (8.62%). Detection took 144 ms in a native run of the selected approach and 55 ms for the flood. Both candidates passed 33 seeds of translation, rotation, reflection, mask and override checks.
- The [five calibration cases](../../crates/extraction/tests/buildings.rs) now assert each result. A separate cliff house exposed 88 extra blocks during development. Checking for rock beds beside walls removed them while keeping the footings and all 234 building blocks. Repeated at three origins. The 36 cellar floor blocks stayed uncertain. Added regressions for a platform on the bottom slice, detached furnishings, open water, lava, enclosed pools and falling water.
- In the [browser](../../tests/browser/buildings.cjs) the same selection bytes came back as in the native comparison for the lodge, round tower and manual academy. The round tower extras were eight stones and one cornflower. The lodge starts at Y 96 after detection. Its supporting ground at 95 stays available for editing.
- The [academy corrections](../../tests/browser/academy.cjs) took three Box operations, down from 25. Verified only the six requested changes after another detection and after an offline restart. The 9,527,516 decisions and 251 item totals matched. A fresh detection gives 251 items and 93 raw resources, including 170,807 cobblestone. Updated the counts after checking the selection and replaying the plans. The comparison build saved in 1.0 retains its original suggestions.
- Formatting, both Clippy targets and 142 regular Rust tests passed. Checked Buildings, Terrain, Academy, Walkthrough, Restore, device recovery, Sections, Resources, Loading and the distance check in Chrome 159. Moved its close view to the uncertain piers because the upper tower now connects to masonry. The same threshold passed with zero gold pixels at fit and 6,281 close up. Reviewed 26 synthetic images against the [visual checks](../specifications/user-interface.md#visual-review). The red strokes mark exposed exclusions, the cellar stays visible and the guide and thumbnail have no edit marks.
- Freeze this detector before running the four reserved cases. Record those results next, then start M10.4.

### M10.3 / 2026-12-28 / Reserved evaluation

Froze the detector at `fe6b293`. Checked all six detector files and the ten checksums for the raw crops, labels and labeling scripts. Then ran both the saved original detector and the frozen one on the four reserved cases. The counts below are **missed construction / extra terrain**. The labels and detector remain unchanged.

| Case | Original rules | Frozen detector | Uncertain before / after | Against the published limits |
| --- | ---: | ---: | ---: | --- |
| Constructed tree | 0 / 185 | 0 / 89 | 185 / 79 | 50 too many extras |
| Bell tower and west stair | 77 / 1,036 | 11 / 95 | 1,731 / 595 | 24 too many extras |
| Ravine bridge | 102 / 326 | 76 / 0 | 469 / 104 | 71 too many misses |
| Buried cabin | 0 / 101 | 0 / 49 | 150 / 98 | 41 too many extras |

- None met both evaluation targets. Across 29,665 labels, corrections fell from 1,827 to 320 and uncertain positions from 2,535 to 876. The tree kept rock and soil at its roots. The bell tower lost ten stones and one moss block. The cabin kept 35 stones below the floor and 14 grass blocks above its roof.
- The largest risk is stone supports against similar rock. The bridge lost parts of the piers and the underside of the deck. A [browser check](../../tests/browser/bridge.cjs) restored all 76 missing blocks with three Add boxes and no extras. Rechecked the 245 stone blocks and 34 wall blocks after Undo, Redo, detection, saving and an offline restart. Reviewed the two images. The corrected piers reach the bottom and no longer carry review marks. The two controlled scores now run as regressions.
- A fresh outline took one rectangle drag and one Continue click after positioning the map. Accepted both heights without typing. The first preview also needs the matching client if it has no cache. Kept the map, editor, viewer and layer pictures locally from both app versions.

| Outline | Included in 1.0 | Included now | Uncertain in 1.0 / now | Guide layers in 1.0 / now |
| --- | ---: | ---: | ---: | ---: |
| Lodge, untouched | 37,197 | 885 | 36,233 / 85 | 384 / 12 |
| Lodge, Y 95 to 200 | 1,726 | 885 | 970 / 85 | 106 / 12 |
| Round tower, untouched | 33,375 | 690 | 32,794 / 241 | 384 / 16 |
| Round tower, Y 95 to 200 | 1,211 | 698 | 802 / 247 | 106 / 15 |
| Academy, untouched | 2,023,907 | 302,836 | 1,889,583 / 64,626 | 384 / 257 |
| Academy, Y 70 to 319 | 294,772 | 282,360 | 181,141 / 60,865 | 250 / 249 |

### M10.4 / 2026-12-28 / Select and refine a part

Compared the 1.0.0 app and the [new wand](../specifications/extraction.md#selection-tools) at the same five positions on the detected academy at Y 70 to 319. Used Remove and the untouched defaults. Both runs started from fresh outlines and libraries. Checked the picked coordinates, the white outline, the count and the applied decisions. Undid each edit before the next pick. The new search stayed below 4,096 every time.

| Pick | 1.0 blocks | New blocks | What the preview encloses |
| --- | ---: | ---: | --- |
| Left hall wall | 4,096 at limit | 32 | Projecting ledge in stone, slabs, walls and stairs |
| Hall roof corner | 4,096 at limit | 18 | Vertical stone rib down to the roof band |
| Tall tower | 26 | 45 | 42 dark bricks, one wall, a fence and bars at the tip |
| Right hall | 3 | 168 | Gable with 13 materials around the window |
| Cliff | 264 | 151 | Surface patch of 115 basalt, 20 stone and 16 tuff |

- The first prototype chose the broadest face at the roof corner. The outline was edge-on. The pick now carries the visible side, and a narrow pillar stops when it meets a wider panel. Reviewed both angles and kept private screenshots locally.
- The [five-click replay](../../tests/browser/parts.cjs) checks the changed positions against the measured bounds and the full material breakdown. The saved cliff edit reopened offline with identical selection bytes and totals. The [academy walkthrough](../../tests/browser/walkthrough.cjs) also passed. It chooses Same material to repeat the original six-block grass edit.
- The [preview test](../../tests/browser/refine.cjs) shrank a mixed wall from 12 to 2 blocks, grew it to 8, added a column to reach 11 and subtracted one block. The ten changes applied and reversed in one step. Missed clicks and limit errors kept the preview. Cancel left the original bytes intact. Verified keyboard activation and drag picks.
- Reviewed the changed previews, options and errors against [D17](../specifications/user-interface.md#visual-review) at 820 × 610, 1280 × 840 and 1440 × 900. On smaller windows the adjustments move below the count and actions. Errors have a separate panel. Checked all 20 points, including focus, contrast and unobstructed controls. No exceptions.
- Eight [geometry tests](../../crates/extraction/tests/parts.rs) cover corners, a spire, a narrow beam, a pitched roof, a field, mixed panels and edits. The four original traversals still match the independent search. All 157 workspace tests passed with five opt-in tests skipped. Formatting, both Clippy targets and shader diagnostics passed.
- Checked the [spire limits](../specifications/extraction.md) against the search and reran both spire tests. Both kept the posts. The roof below and blocks touching only at a corner stayed out.

Complex curves, large connected patches and flush adjoining walls can still need refinement. A named part is outside the scope of this tool.

Next is a second detector evaluation before the milestone review. Specify new labels for piers, buried rooms and water. Keep the four opened cases as regressions and reserve new cases before changing the detector.

### M10.3 / 2026-12-28 / Second evaluation plan

The first evaluation found missed stone supports and extra terrain above and below a buried room. Open water beside a single outline edge also stayed in the build. Kept the first four reserved cases as regressions. Defined [new sites](../../crates/extraction/tests/buildings/landscape.rs) and ran only the calibration cases with the six detector files unchanged from `fe6b293`.

| Calibration case | Construction | Surroundings | Missed | Extra |
| --- | ---: | ---: | ---: | ---: |
| Three-block stone wharf on submerged piers | 637 | 3,204 | 120 | 0 |
| Two-block gallery with supports against rock | 476 | 2,940 | 16 | 26 |
| Vault with a stone floor and earth over the roof | 385 | 4,198 | 0 | 234 |
| Wooden landing on a winding inlet | 48 | 2,092 | 0 | 366 |
| Pool, fountain and canal reaching the outline | 342 | 1,905 | 0 | 0 |

Two private swamp crops provide water checks. The eastern path (X 645 to 675, Y 93 to 102, Z 898 to 932) kept all 288 water blocks. The western walk (X 575 to 602, Y 91 to 112, Z 915 to 942) kept 119 of 488. Guard the 55 and 45 spruce pieces respectively and all 127 blocks of dressed and decorative stonework on the eastern path.

Reserve the following five cases until the next freeze. Apply the same limits of 2% missed and 5% extra per construction count, rounded down separately. Report both detectors on each. Do not tune from these results.

| Reserved case | Construction | Surroundings | Maximum missed | Maximum extra |
| --- | ---: | ---: | ---: | ---: |
| Viaduct over a river | 326 | 3,264 | 6 | 16 |
| Root cellar under a sloping field | 238 | 4,287 | 4 | 11 |
| Jetty in a right-angle bend | 58 | 2,615 | 1 | 2 |
| Ruined causeway and lamp | 72 | 1,618 | 1 | 3 |
| Hillside shelter | 210 | 1,854 | 4 | 10 |

Checked label counts only for the three controlled sites. The other two come from raw slices of the Java 1.21 save. Counted the gravel among the causeway masonry and the moss over the lamp. Left the dirt track outside. Included the shelter's stone footing but left isolated approach stones outside. Kept both volumes, both label sets and the labeling script checksummed locally. Neither detector has run on these five sites. The calibration and inventory tests and Clippy passed.

Next is to evaluate support, overburden and bank geometry on the calibration cases. Before the milestone review, also check the wand on real slab roofs, mixed stairs and the round tower dome. The original 1:1 pitch test missed strips selected on shallower roofs.

### M10.3 / 2026-12-28 / Second calibration and freeze

- Checked for openings beside stone piers and followed the edges of the deck down to the bed. Used connected patches of flooring to distinguish buried floors from the rock underneath. Followed soil sideways over ceilings and water down from natural banks. The [rules](../specifications/extraction.md#terrain-detection) leave uncertain blocks available to the player.
- The five new controlled cases went from 136 missed blocks and 626 extras to zero of either. The first five calibration cases also matched every label. Separately varied 896 spans, 200 rooms and 12 buried floors. All matched. Added [regressions](../../crates/extraction/tests/buildings/boundaries.rs) for different deck thicknesses, flush supports, doorways, floor materials, inlets and falls.
- On the [two swamp paths](../../tests/browser/buildings.cjs), the eastern crop kept one isolated water block out of 288. The western crop kept none of 488. All 100 spruce pieces and 127 masonry blocks stayed in place.
- Repeated the six outlines in Chrome 159. The lodge and round tower still matched the first evaluation, including the nine extra blocks on the round tower. The untouched academy now includes 302,045 blocks, 63,835 uncertain, across 257 layers. At Y 70 to 319 the count is 282,282, with 60,787 uncertain (3.55%) across 249 layers. Native detection took 152 ms on the latter and the browser returned the same selection bytes.
- The two hand-labeled sections still need six removals and no additions. All 280 tower positions stayed included. The cliff pick now selects 150 blocks within the same bounds. One stone at X 655, Y 130, Z 1,264 joined the natural bed below the basalt. The other four picks are unchanged.
- Verified all 251 item and 93 resource totals, including 170,800 cobblestone, and reopened the edited guides offline. Buildings, Academy, Walkthrough, Resources, Parts, Session and Repeated passed. The 33 Rust checks run before the freeze passed, as did 20 further property seeds, formatting and extraction Clippy.

Freeze these rules here. Next, check the hashes and score the four earlier regressions and five new reserved cases with both versions.


### M10.3 / 2026-12-28 / Second reserved evaluation

Named and pushed `1669bfe` before opening the five new sites. Checked the six detector files and all 15 checksums for private inputs, scripts and labels. Scored the same cells with the detector from `fe6b293` and the one from `1669bfe`. Each score gives **missed construction / extra terrain**.

| New site | First detector | Second detector | Uncertain before / after | Both limits met |
| --- | ---: | ---: | ---: | --- |
| Viaduct over a river | 36 / 0 | 0 / 0 | 48 / 84 | Yes |
| Root cellar under a sloping field | 0 / 91 | 0 / 0 | 154 / 63 | Yes |
| Jetty in a right-angle bend | 0 / 530 | 0 / 0 | 530 / 0 | Yes |
| Ruined causeway and lamp | 7 / 114 | 7 / 114 | 135 / 135 | No |
| Hillside shelter | 0 / 0 | 0 / 0 | 39 / 39 | Yes |

- Across the 14,542 labels the second detector reduced misses from 43 to seven and extras from 735 to 114. The recovered stone supports on the viaduct stayed uncertain. All remaining errors came from the causeway. The detector lost five stones and two gravel blocks and kept 41 water blocks, earth, parts of the crossing path and other surroundings. The main sheet of 207 water blocks came out correctly. The remaining water was in four small pockets below it. Three did not reach an edge, and the five-cell pocket at the edge fell below the six-cell minimum. Of all 114 extras, 107 were uncertain. This site exceeded its limits by six misses and 111 extras.
- Repeated the four earlier regressions. The buried cabin improved from 49 extras to 21, seven stones and 14 grass blocks, with no misses and 70 uncertain. The constructed tree (0 / 89), bell tower (11 / 95) and ravine bridge (76 / 0) were unchanged. The two stone piers on the bridge meet the banks directly. Check them with Terrain before saving. Three Add boxes restored the bridge exactly, including after Undo, Redo, detection and an offline restart.
- The [controlled sites](../../crates/extraction/tests/buildings/landscape.rs) now guard these results. The detector and labels stay frozen. All four private reserved crops gave the same bytes in Chrome 159 and in the native run. Repeating detection and reopening without the game inputs preserved the selections and material totals.

Next is to check the wand on slab roofs, mixed stairs and the dome.

### M10.4 / 2026-12-28 / Slabs, steep roofs, domes and wall details

The first wand recognized a full block of rise per column. On an ordinary half pitch it selected strips, sometimes taking loose pieces under the eaves. Checked the [same initial views](../../tests/browser/parts.cjs) in Chrome 159 at 1440 × 900, with both suggested heights and all wand defaults. The counts give selected blocks.

| Part | Screen clicks | First wand | Revised wand |
| --- | --- | ---: | ---: |
| Lodge, south slope | (720, 430), (770, 470), (700, 400) | 42, 34, 42 | 77 each |
| Lodge, north slope | (820, 400) | 32 | 80 |
| Lodge, right wall panel | (735, 530) | 4 | 14 |
| Lodge, gable | (828, 503) | 58 | 60 |
| Round tower dome | (700, 360), (745, 398), (655, 397) | 2, 9, 10 | 92 each |

- Read the roof courses from the original volumes. The south slope has 46 slabs, 29 stairs and two unlit campfires used between the slabs. The north has 53, 22 and five respectively. Left the ridge timber, trapdoors, porch and loose pieces beneath the eaves alone. The dome has 37 brick blocks, 43 slabs and 12 stairs. Kept its opening and all four tiles under leaves. The panel now reaches the base behind two fence gates. The gable follows the backing masonry and leaves out the gate at the corner.
- Compared every edited position. Undo returned the original decisions and totals after each click. In a separate native check, picked each of the 249 tiles with the top and each of the four horizontal normals supplied. All 1,245 selections matched their respective labels. The five original academy clicks stayed at 32, 18, 45, 168 and 150.
- The [geometry tests](../../crates/extraction/tests/parts/roofs.rs) exercise four directions, mixed slabs and stairs, steep roofs with and without vertical risers, a dome with an opening, hidden blocks, filters, limits and a section. A raised plinth initially made a flat floor act like a dome. Checking for an intermediate height separated the two. The [browser example](../../tests/browser/refine.cjs) matched all 91 roof blocks up to the shared ridge. Reviewed the outline and result. The opposite slope, lights and walls stay intact.
- Irregular pitches, adjoining surfaces and domes with unrelated materials can still need Add pick or Subtract pick. Next are the full regression and performance checks and independent milestone review.

### M10.4 / 2026-12-28 / Floor and stair separation

On the round tower, the wand from `e14691f` took 138 blocks from either the stone landing or an interior stair. The connected steps have an intermediate height, just like a shallow dome. The same issue reproduced on an outdoor platform surrounded by stairs.

- Check for overhead cover before trying sloped roofs or domes. A broad level top with steps on every side also fails the dome check. Leave one block of headroom for a steep roof's lower riser.
- In the same 1440 × 900 view, (780, 560) now selects 25 positions at Y 97 on the eastern landing. The pick at (735, 530) selects the nine blocks of the stairwell at Z 891. The [browser replay](../../tests/browser/parts.cjs) verifies each position and undoes both edits. The lower entrance steps stay in place.
- Checked platforms with both stair orientations and three courses down on all four sides. Repeated with and without a glass ceiling. The 14 part tests and both Clippy targets passed. The 1,245 roof probes, all nine prior small-building clicks and the five original academy clicks still match. Reviewed the edited views alongside the outlines.
- Next, repeat the full browser suite and speed checks for the milestone review.
- [M13 found a later exception](13-reliable-tests.md#m135--2026-12-28--platforms-and-domes). An oblong top or a pick near the edge of a wide platform could still select a slope. When a pick from above takes a slope or dome, centering the sample on a broad crown keeps the top together. [Mixed-floor checks](13-reliable-tests.md#m135--2026-12-28--keeping-level-selections) showed why picks that already stayed level must keep their original result.

### M10.4 / 2026-12-28 / Steep dome

- On the academy dome at X 642, Y 276, Z 1232, a top pick selects a 16-block ring. One Grow selects 25 blocks. Material family selects 259 deepslate bricks and walls over 12 layers. Repeated on all four sides. The south pick starts at 11 blocks and the other three at 16. Grow and Material family gave the same counts as on top.
- Added both options to the [guide](../guide.md). Check the outline before applying, since matching by family can reach adjoining walls. The precise selection still depends on the clicked face.
- Compared 134 local captures across 22 cases, including all six before and after outlines and the five original picks. Checked that every image loads locally and that the comparison works by keyboard. The full run and speed checks are next.

### M10.1 to M10.4 / 2026-12-28 / Regression checks

- On `70977b9`, formatting, both Clippy targets, all 176 regular Rust tests and seven input-dependent test invocations passed. The release build passed 63 browser runs covering 61 scripts. Repeated all 16 scripts changed in `adb949a`. All 87 source hashes matched. The frozen detector still matches all six file hashes.
- Reopened a copy of a 1.0 library with no game inputs. The original decisions, 252 item rows, 93 resource rows and notices matched. Running detection on a new manual academy crop gave 251 item rows and 93 resources. Verified each count and image, both for the whole build and for a layer.
- A temporary database lock preserved the edits and undo history. Saving succeeded on retry. Interrupting a save after writing the file and before the database commit left the prior revision readable. An unfiltered academy save took 184 ms. Offline reopening took 82 ms through decoding and 450 ms until the viewer appeared.
- Checked all 20 points of the [visual review](../specifications/user-interface.md#visual-review) on 69 synthetic captures. Tested small-window height recovery, readable error messages, keyboard activation, preview limits, cancel and undo. Normal and hovered wand actions measured 5.99 and 4.78 to 1. Warning text on navy measured 10.59 to 1. No exceptions.

#### Speed and memory

Repeated the [1.0 measurements](archive/08-performance.md#measurements-after-review) at `adb949a` with headless Chrome 159.0.8154.113, Metal 3, macOS 27.3 and an Apple M1 Max with 32 GiB. Three fresh starts per row, each with a new library and client cache. The optimized Wasm was 7,514,868 bytes. Detection was off. The academy had 1,711,461 non-air blocks and 960,792 exposed faces. The solid fixture had 3,276,800 blocks and 133,120 exposed faces.

Cold values are medians. Wall times include polling. Page timings cover the first usable button and each click through GPU completion and the next frame. Process memory is sampled every 250 ms. Each row pools 525 orbit intervals, 180 steps, 120 jumps and 120 reversals. These [timings](../verification.md#performance-protocol) include the next animation frame. They do not measure the physical display.

| Scene | Wall ms, JAR / map / preview | Page ms, button / map / preview | Peak MiB, server / renderers / GPU | Orbit ms, median / p95 / max | Mean FPS |
| --- | --- | --- | --- | --- | ---: |
| Academy 1280 × 840 at 1× | 152 / 300 / 329 | 57 / 213 / 297 | 92 / 425 / 122 | 16.7 / 17.9 / 23.6 | 59.998 |
| Solid 1280 × 840 at 1× | 166 / 130 / 318 | 51 / 114 / 231 | 36 / 374 / 122 | 16.7 / 17.9 / 19.6 | 60.009 |
| Academy 1280 × 840 at 2× | 154 / 306 / 329 | 60 / 215 / 297 | 91 / 422 / 117 | 16.7 / 18.4 / 22.7 | 60.003 |
| Academy 1920 × 1200 at 2× | 151 / 413 / 330 | 59 / 313 / 298 | 91 / 433 / 117 | 16.7 / 17.2 / 20.8 | 60.010 |

| Scene | Steps ms, median / p95 / max | Jumps ms, median / p95 / max | Reversals ms, median / p95 / max |
| --- | --- | --- | --- |
| Academy 1280 × 840 at 1× | 33.3 / 34.0 / 35.0 | 33.3 / 34.2 / 34.9 | 33.3 / 34.1 / 35.0 |
| Solid 1280 × 840 at 1× | 33.3 / 34.5 / 35.2 | 33.3 / 34.3 / 34.9 | 33.3 / 34.4 / 35.3 |
| Academy 1280 × 840 at 2× | 33.3 / 34.7 / 35.3 | 33.3 / 34.5 / 35.0 | 33.3 / 34.4 / 34.9 |
| Academy 1920 × 1200 at 2× | 33.3 / 33.5 / 34.2 | 33.3 / 33.5 / 34.1 | 33.3 / 33.5 / 33.6 |

- All 1,680 layer changes arrived within 35.3 ms, down from a maximum of 35.6 ms in 1.0. None needed another vertex buffer. The slowest of 2,100 orbit intervals was 23.6 ms.
- The standard academy averaged 59.998 FPS, just below the 60 FPS target. Two of 12 runs fell below 60. The range was 59.987 to 60.020. The standard academy still took a median 329 ms to preview on the wall clock. The separate browser suite averaged 60.01 FPS on each scene with a maximum layer change of 33.8 ms.
- In 144 consecutive offline edits, each cycle repeated detection, changed a block, undid the edit, saved, loaded 251 items and 93 resources and changed layers ten times. The median rose from 1,099.5 ms in 1.0 to 1,245 ms. There were 69 listeners throughout. The Wasm heap held at 65,929,216 bytes from cycle two. Server, renderer and GPU peaks were 136, 641 and 120 MiB, compared with 118, 646 and 119 MiB. The server reached 136 MiB near the end. The renderer fell below 500 MiB on cycle 25 and ended at 443 MiB.
- Repeated the same test with timers for each operation. Ran 1.0, M10, M10 and 1.0, ten cycles per session. The median cycle changed from 1,129 to 1,196.5 ms. Detection accounted for most of this difference, from 152 to 211 ms, including the browser wait for the connected terrain scan. Opening took 213 and 217 ms, saving took 540.5 and 539 ms and ten cuts took 183 and 185 ms. The more expensive scan reduces the two labeled sections from 61 corrections to six.

#### Cross-version checks

- Used the [eight patch saves](09-minecraft-versions.md#evidence) with a small house above a flat world. Outlined X and Z from -8 to 8. Without typing either height, all eight proposed Y 58 to 63. Each kept 648 blocks and the armor stand, with no extras and 178 uncertain positions. Repeated detection and an offline restart preserved every decision and material total.
- Repeated [the remaining browser script](../../tests/browser/java-world.cjs) on all 19 Java releases. Folders and ZIPs produced identical volumes. The sampled 3,414 states and 805 decorations had no missing models. On each offline restart the volume, decisions, item and resource counts and notices matched. That covers all 62 browser scripts on this build.

Next, request the independent M10 review. The [reserved scores](#evidence) include errors on the ruined crossing and some older sites. Those sites remain outside calibration.

### Final review

Claude Opus 5.6 reviewed `7d2ab48..1075e3b` at high effort on 2026-12-28 and gave M10 the green flag. It checked the source, tests, measurements and six contact sheets covering 69 synthetic captures. It opened 22 images at full size. No blocking findings or visual exceptions. The review used the recorded test results. The private images remain local.

The reviewer noted two smaller timing changes against 1.0. The academy map took 15 to 17 ms longer in the browser, including 213 ms at standard size against 198 ms before. The solid preview took 231 ms against 215 ms. Both changes are about one frame.

The 144-cycle server reading rose from 114 MiB at cycle 95 to 136 MiB at 123, then ranged from 133 to 136 MiB through 144. On 2026-12-28 a 288-cycle repeat peaked at 137 MiB at cycle 98 and ended at 114 MiB. On a separate 500-cycle run the server reached its peak of 135 MiB at cycle 57. The last 50 readings ranged from 117 to 135 MiB with a median of 126 MiB. At 50-cycle intervals from 250 to 500, `vmmap -summary` counted 57,750 to 57,752 live allocations using 27.0 to 27.5 MiB. WebAssembly memory held at 65,929,216 bytes and the browser kept 69 listeners after warmup. Neither repeat showed continuing growth per edit.

Next is [M11.1](11-interface.md#tasks). Include clearing a manually entered height and focusing a field while the suggestion arrives. Check the synthetic height route against exact bounds in [M13](13-reliable-tests.md).

### M10.3 follow-up / 2026-12-28 / Ice near clipped leaves

[Blue ice occurs in icebergs](https://www.minecraft.net/en-us/article/around-block--frozen-ocean). [Frosted ice can come from walking over water](https://www.minecraft.net/en-us/article/frosted-ice). The [classifier](../../crates/extraction/src/terrain/kind.rs) used to treat either as proof of construction. Both now follow the same uncertain rule as the other ice types. The change came from the block definitions, without tuning on the evaluation worlds.

- In an isolated test, placed each type next to clipped foliage on each of six faces. In all 12 cases the ice stayed included and both it and the leaves remained uncertain. All 135 extraction checks passed.
- The buildings, academy, terrain and full walkthrough scripts passed in Chrome. The automatic crops kept 885, 690 and 302,045 blocks in the lodge, round tower and academy. The corrected academy reopened offline with all 9,527,516 decisions and 251 material totals intact.
