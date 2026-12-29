# Verification plan

[Agent guide](README.md) · [Roadmap](roadmap.md) · [Product](product.md)

Use these checks to verify development work. Add the actual command or manual procedure and observed result to the milestone that owns each check. Only the milestone evidence records what has run.

## Small, reproducible cases

Build synthetic fixtures during development. Keep expected outcomes independent of the code under test. Once the relevant feature exists, repeat its checks when changing a dependency or shared data type.

| Case | What to construct | What to check |
| --- | --- | --- |
| Local runtime | Fresh data directory and an offline restart after setup | All listeners on loopback, no remote browser requests, same application and library available |
| Reader | One save as folder and nested ZIP, blocks crossing X = -1 and X = 0, signed Y, missing chunk | Same metadata and states, explicit missing data, unchanged source files |
| Visibility | Solid column across a section seam, enclosed room, partial blocks and decorations | Cut exposes the new top face, the pointer identifies the block at that position |
| Selection | Stone cliff touching a foundation, buried room and planted courtyard | Review uncertain areas, correct the proposal, rerun and cancel without losing overrides |
| Supplies | Door, double slab and nine stone brick stairs | [Item and raw resource totals](specifications/materials.md) match hand calculations |
| Persistence | Save a crop, remove source access, restore a block, rename the build, interrupt a later save | Original states, the new name and last good revision survive |

## Approved workflows

Test each interaction as its milestone lands. In [M08](milestones/archive/08-performance.md), repeat all four [walkthroughs](specifications/user-interface.md#walkthroughs) offline. Use the approved frames for layout and exercise the inputs and transitions that Figma simulated or omitted.

| Walkthrough | First checks | What to verify in the app |
| --- | --- | --- |
| Find and isolate | M01, M02, M05, M06 | Cancel an import and retry. Type X and Z, draw different footprints and edit both heights. Go back and revise the crop. Remove cliff blocks, reveal Terrain, restore the foundation and undo several edits. Empty selection disables Save. Saving opens the viewer. |
| Revisit a guide | M05 | Restart without the world. Check the card's occupied X × Z × Y size. Open by name or thumbnail. Type a rename, cancel it, then save a new name. Edit from the card and test both outcomes of Delete. |
| Place an awkward block | M03, M04 | Orbit the layer 4 stair. Switch views, drag and click the slider, step below the stair and return. Check the outline and name disappear and return. Measure a known span. |
| Plan supplies | M04, M07 | Open Materials, switch tabs and compare [Harbor Gate](specifications/materials.md#harbor-gate) at both scopes. Change the layer, camera and dimming independently. Only the requested scope and membership determine totals. |

Exercise every [recovery case](specifications/user-interface.md#recovery-in-the-running-app) and a damaged library card. Check that the player can continue or return to the library without losing a valid save. Record observed behavior and any gaps in the owning milestone.

## Local Java client audits

Use a local client file for one release, or point the second command at a folder with all [supported releases](specifications/world-import.md#supported-java-releases). Both a flat directory of JARs and the launcher's per-version folders work. These commands read the archives without executing game code.

```sh
python3 tests/audit-java.py "$BLUECRAFTING_JAR"
python3 tests/audit-java.py "$CLIENT_FOLDER" --states "$PROPERTY_FOLDER"
```

Check the version and resource counts against the table first. For each block, bake a representative state, check its English name and map color, and follow every referenced alternate model to its textures. Air has no surface. The [moving piston](specifications/rendering.md#java-121-block-entities) is the single expected transient placeholder. Check tint decisions, item pictures, recipe counts, missing or cyclic dependencies and the consumption of supplies in simulated crafting plans. The directory audit fails if any client is missing or fails a check.

Check each item in the inventory and in the hand of an invisible stand. Air is the only empty item. Before 1.21.4, match item models to item or block names to skip alternate frames. Check the registry total independently. Also test worn armor including both leather layers, sherds, paintings and banners against each definition.

To check the actual pictures at 30 px, point `BLUECRAFTING_JAR` at each client in turn. Use a private output folder under `target`. Look at every item whose model depends on display context, including spyglasses, tridents and spears. Verify that the leather tunic is brown and its overlay remains untinted.

```sh
QA="$OUTPUT_FOLDER" node tests/browser/java-pictures.cjs
```

For an exhaustive check, add `--states` to either command. Use a folder of local `RELEASE.blocks.json` reports from [mcmeta](https://github.com/misode/mcmeta), for example [1.21.blocks.json](https://raw.githubusercontent.com/misode/mcmeta/1.21-summary/blocks/data.json). The optional check compares the IDs, tries every combination of each block's properties and checks the result of placing that block alone. From 26.3 it also expands each bare block ID and compares every default key and value to the report. It includes combinations with [no vanilla geometry](specifications/rendering.md#changes-after-java-121). Treat the reports as test inputs and keep them outside the repository.

## Real Java saves

Use local copies of [RestWorld](https://cleanpack.art/restworld/), the test world by [Cleanpack](https://cleanpack.art/restworld/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Keep each ZIP outside Git. Only the save metadata and Overworld region and entity files are needed for the extracted copy. Some distant chunks still use older or preview formats. Never rewrite their versions to make a test pass.

Set `BLUECRAFTING_WORLD` to a ZIP and `BLUECRAFTING_FOLDER` to its folder. Compare both inputs. In mixed mode only identical unsupported-version errors at the same chunk are allowed. The ordinary comparison still fails on any error.

```sh
cargo run --locked --release -p minecraft --example check_world -- "$BLUECRAFTING_FOLDER" "$BLUECRAFTING_WORLD" --mixed
```

Run `java-world.cjs` separately from the browser tests that take no arguments. With the browser prerequisites below, check a 32 × 32 crop around spawn. Supply the actual release and both inclusive XYZ corners. Set `BLUECRAFTING_JAR` to the matching client for the preview, model checks, counts, save, server restart and offline reopen. Leaving it unset tests only import and the first prompt. Verify those outcomes separately.

```sh
node tests/browser/java-world.cjs 26.4 -16 96 -16 15 119 15
```

## Browser regression checks

Build with `./run.sh --build-only` and stop any running instance. The tests launch an isolated server on port 4317 with a temporary database and block external requests. Use Node with `playwright-core` on its module search path. Set `CHROME` to the Chrome executable and `BLUECRAFTING_WORLD` to a single Java 1.21 save (folder or ZIP). Set `BLUECRAFTING_JAR` to an unmodified local Java 1.21 client JAR for 3D cases. The game test uses Python 3 to generate a version mismatch and validate the cache. It also damages a temporary cache, reopens a saved guide and replaces the cache using the client JAR. A final restart checks the original save and supplies with neither input. The versions test checks the chooser and mixed-age chunks. The game versions test opens two synthetic releases in separate windows, compares names, pictures and recipes, saves, restarts without inputs, then swaps one cache to check recovery.

```sh
node tests/browser/map.cjs
node tests/browser/import.cjs
node tests/browser/versions.cjs
node tests/browser/footprint.cjs
node tests/browser/heights.cjs
node tests/browser/crop.cjs
node tests/browser/preview.cjs
node tests/browser/revisions.cjs
node tests/browser/region.cjs
node tests/browser/edges.cjs
node tests/browser/game.cjs
node tests/browser/game-versions.cjs
node tests/browser/models.cjs
node tests/browser/transparency.cjs
node tests/browser/layers.cjs
node tests/browser/seams.cjs
node tests/browser/inspect.cjs
node tests/browser/grid.cjs
node tests/browser/focus.cjs
node tests/browser/keyboard.cjs
node tests/browser/counts.cjs
node tests/browser/materials.cjs
node tests/browser/pictures.cjs
node tests/browser/catalog.cjs
node tests/browser/colors.cjs
node tests/browser/containers.cjs
node tests/browser/furniture.cjs
node tests/browser/pots.cjs
cargo test --locked -p minecraft audit_client_ -- --ignored --nocapture
cargo test --locked -p materials audit_client_recipes -- --ignored --nocapture
node tests/browser/notices.cjs
node tests/browser/saves.cjs
node tests/browser/draft.cjs
node tests/browser/interrupted.cjs
node tests/browser/disconnect.cjs
node tests/browser/library.cjs
node tests/browser/manage.cjs
node tests/browser/conflict.cjs
node tests/browser/reload.cjs
node tests/browser/roundtrip.cjs
node tests/browser/terrain.cjs
node tests/browser/detection-retry.cjs
node tests/browser/detection-device.cjs
node tests/browser/sections.cjs
node tests/browser/distance.cjs
node tests/browser/polygon.cjs
node tests/browser/wand.cjs
node tests/browser/refine.cjs
node tests/browser/brush.cjs
node tests/browser/box.cjs
node tests/browser/restore.cjs
node tests/browser/buildings.cjs
node tests/browser/bridge.cjs
node tests/browser/academy.cjs
node tests/browser/parts.cjs
node tests/browser/walkthrough.cjs
node tests/browser/loading.cjs
cargo build --locked -p materials --example check_plan
target/debug/examples/check_plan "$BLUECRAFTING_JAR"
node tests/browser/raw.cjs
node tests/browser/missing-recipe.cjs
node tests/browser/smithy.cjs
node tests/browser/harvest.cjs
node tests/browser/resources.cjs
cargo run --locked -p materials --example check_items -- "$BLUECRAFTING_JAR"
```

The map check covers missing WebGPU, adapter failure, device rejection and loss, signed input, panning, zoom, resize, spawn and returning to the library. The import check generates disposable saves for cancellation, late results, damaged chunks, invalid versions, broken archives and choosing among worlds. Test the actual native panel separately with the environment variable unset.

The footprint check draws across zero, then tries invalid heights and excessive sizes. Heights checks a basement, a hillside, a frame above the roof, delayed replies during typing, redraw, Back and recovery. Remove the lowest block and check the layer numbers in Preview. After Undo, save and reopen offline. Compare the slider to material offsets for a gap, a notice and a free decoration. The crop and revisions checks test incomplete data, cancellation and responses arriving out of order. Preview orbits an 18-block cube with eight distinct corners and then crops down to the hidden gold block. Region checks retry a damaged entity file. Edges checks recovery after GPU failure, an empty crop and the bottom and top of the Overworld. Models omits a model from a temporary copy of the JAR. It picks a crossed placeholder, stairs, partial blocks, water and decorations in both color modes. It checks the color and pick of the placeholder below the cut. Transparency compares front and back glass and water samples in the model and on a cut from above and below. Seams checks two wall edges for gaps in the color and picking buffers. Inspect clicks and drags the slider on Harbor Gate, picks the layer 4 stair, measures straight spans and a diagonal, then zooms in, turns above and below that stair and picks it again. It checks close turns with Brush, Box, Wand and no active tool. Delay a pick past pointer release, then repeat with Escape, a tool switch and another drag. Only an uninterrupted turn should move the camera. Counts checks the material API and canceled crop. Materials checks the two scopes, out-of-order results, retry, desktop layouts and all Harbor Gate totals. Pictures closes a guide with icon requests in flight, checks that reopening reuses the loaded images, and restarts the server in the same tab to verify that all nine distinct Harbor Gate pictures are requested afresh. Notices checks split objects, affected positions, cycling, separate placement notes and the compact panel. Catalog checks area and span in 64 px icons and their 30 px display. Review the saved contact sheet and its row and column index when changing item pictures. Colors checks the rendered tints and six orientations of closed shulker boxes. Containers checks all seven head types and chest lids, paired halves, latches and inventory details. Furniture checks bed surfaces, four bell mounts, sherds, book states, hanging signs, banners, the other static block entities and an east-facing double chest. Pots compares all four sides of north- and east-facing pots to the original pattern pixels. The client audit resolves all models with tint indices from the local archive. The recipe audit reads each fixed recipe, validates its output and every alternative against the client registry and separates recipes that depend on the input data. Check each chosen batch against the alternatives and verify the resulting dependencies have no remaining cycles or missing ingredients. The local archive audit checks every block ID for a mapping or an explicit limitation. It exercises one representative state per ID. The Rust placement tests cover quantity variants and split objects. Set `QA` to an existing local directory under `target` to keep the synthetic browser captures for review.

Saves uses a signed crop with an upside-down stair and diamond in an item frame. It removes both edges, empties the selection, tests recovery, retries a failed save and compares the complete volume and decisions across a restart. Draft destroys the GPU device during editing, preview and revision, rejects a retry and verifies the recovered history, layer, totals and guarded exits. With no device, it simulates a failed write, saves without a thumbnail, reopens the guide and checks a conflict with another tab. Interrupted uses Python 3 to block the SQLite write in a temporary directory, terminates its own test server after the file reaches disk, and verifies the committed revision on restart. It also holds a real write lock through save, rename and delete timeouts, then releases the lock and retries from the same page. Disconnect stops the server with an edited crop open and checks the warning, expired crop and last good revision after restarting. Library creates four builds, checks the PNG bounds and dimensions and tests search, cancellation, a late result, a damaged crop and a missing thumbnail. It also checks recovery, browsing without WebGPU, and search and keyboard focus after renaming or deleting filtered results. Manage renames in all three workspaces, verifies the same file after a rename, restores a block and exercises Cancel and confirmation for deletion. Conflict changes the name from a second tab, saves the old draft as a copy and removes a damaged card without WebGPU. Reload checks one five-minute timer across six guides. It fires the timer manually, checks that only the active guide gets a request and checks that no request is sent from the library. It verifies release of the previous job across six reloads and after closing the guide. For the close itself, the test observes requests without intercepting them. Interception can drop the cleanup request when the tab disappears. Roundtrip requires the private academy ZIP. It measures the time from the thumbnail click to a visible guide after an offline restart. It checks every saved byte of the volume and selection and compares the whole-build and layer 81 material reports with both inputs disconnected.

Terrain uses the cliff house to verify the default suggestion, a manual start, clearing and rerunning, Skip before a delayed start, a late result after Cancel and a failed request followed by correction and retry. Compare with the [original experiment](#check-terrain-detection). Native tests also cover the courtyard, several origins, the footprint mask and cancellation in each phase. Detection-retry drops either a selection upload or its confirmation before rerunning, then cancels while a retry response is in flight and edits again. Detection-device rejects the initial 3D device, then destroys its replacement during the automatic pass. It also checks manual and cleared selections after a retry.

Sections samples adjacent uncertain and removed faces on light calcite and dark deepslate. It checks all three axes, picks, signed coordinates and the selection and totals with Terrain and Show below. Save with a section active and check the full thumbnail and guide for stray marks. Distance compares the marks at fit and close up on an original two-tower gatehouse. Preview all the included blocks at fit and at 26 pixels per block, compare the stone colors and check that Cancel restores the original image exactly.

Focus checks that closing a menu, canceling an import or leaving a dialog returns focus to the right control. Keyboard follows a crop from the map to the viewer, switches between mouse and keyboard and checks the selection tools, measurement and layers.

Grid looks down at layer 4 of Harbor Gate at 1× and 2×. It checks all four edges of the two-block margin and both sides of the measurement line over the stone.

Bridge restores both piers and the stone under the deck with three Box edits, then checks every position after Undo, Redo, detection and an offline restart.

Buildings draws the [lodge, round tower and academy](milestones/10-selection.md#baseline) in separate browser pages without typing either height. Check both endpoints, the exact included and uncertain counts, a second detection, material totals and the layer range.

Academy compares detection with hand labels from the private ZIP at Z 1,199. The path includes grass along its edges. The hill sample omits a torch and the pillars omit leaves. Cross-check an upright slice through the tower at X 704. Use a separate comparison at Z 1,250 for the mixed foundation, high walk, natural rock and the edge of a sloped path. Count the material inside the mixed foundation as part of the build, including ore. Exclude soil under the path. Use Box to exclude the entire revealed crop. Compare the count and history size across Undo and Redo. Revert that edit, correct only the disagreements, rerun detection and save. Disconnect both inputs, restart and compare the crop, all decisions, both sets of labels and all material totals. Keep world data outside the repository.

Walkthrough uses the private ZIP with a fresh library. Cancel the import, retry, crop the tower and extend it to include the cliff. Compare the geometry of an upside-down stair with the stored block state. Check the pick in each quadrant of a section. Reveal the terrain and mark all six blocks of a grassy strip with Wand. Five are already excluded. Undo and redo the corrections, add a garden and a step, empty the selection and recover. Save, use the layer slider and pick the stair again from below. Compare both tabs at both scopes, restart with neither input, check every byte of the crop and decisions and repeat the inspection and material checks. Rename, edit, cancel a deletion and then confirm it. Use Missing-recipe and Smithy for the unknown conversion cases.

Loading cancels the real academy mesh upload at a partial progress report and checks the restored outline and cancellation of the old crop. Open the selection again. Hold the reply from a real pass of Detect terrain while orbiting, panning and zooming. Cancel, release the older reply, compare all selection bytes and totals and verify the original pick after Fit.

Check_plan starts with the reported raw items and produces the requested items using a running inventory of spares and furnace capacity. Exercise each default alone at three quantities and all products together in both orders. Raw switches tabs on all six Harbor Gate layers, changes the cut and scope independently and checks updates after an edit and Undo. Missing-recipe removes a model and its conversion routes in a temporary archive, then checks the question mark, known totals and image retry. Smithy samples the colors of the roof, ridge and chimney on the map before choosing the JAR. It checks the saved build with four-digit quantities, two unknowns and a long list on a smaller desktop. Harvest distinguishes the crop label from the gathered item in a hay bale. It checks both scopes for a wall with framed wheat, a rabbit’s foot and a written book. Catalog includes a separate sheet for the raw resources.

Resources checks tower layer 78 against the [M04 hand count](milestones/archive/04-materials.md#evidence). Compare the complex as a full rectangle, then as a saved selection after detection. Repeat offline and replay all 250 layer plans and each combined plan. Check every row and picture in the reopened Raw resources tab against the report. The browser test invokes the local check_plan executable. Set `CHECK_PLAN` if it is in a different target directory.

Restore uses the synthetic cliff house. Exclude the cliff and one basement position. Keep a ground block. Delete the generated input, restore the basement from the library, then clear the override. Verify that a new pass and cancellation leave every decision as expected across another save and restart.

Wand checks opposite stairs, four matching modes, exact and truncated limits, direction, filter and sections. Brush compares fast and reversed strokes on a wall with two more rows behind it, including a gap. It checks interruption, repeated passes over the same block and clearing overrides. Box compares picked, dragged and typed corners, checks invalid entries and steps through mixed decisions with Undo and Redo.

Refine checks a 91-block pitched roof, a mixed wall, adding and subtracting picks, growth, shrinking, the block limit and recovery from an empty result. Parts uses the original five academy clicks and eleven clicks on the lodge and round tower at 1440 × 900. On the small buildings, accept both proposed heights, check every changed position against the roof, wall, landing and stair labels, undo each edit and compare every material total.

Polygon draws and fixes a crossing, pans and resizes, checks the entire mask and two frames, retries manually, restores a block beyond the outline and reopens it without the original world. The server rejects edits that change the underlying footprint.

## Desktop probe checks

Use the M00 revision for these historical checks of the [watchtower experiment](milestones/archive/00-foundation.md#evidence). Its grid, coordinates, fixed camera and database status belong to the probe. For the production viewer use the [approved workflows](#approved-workflows) above.

Follow the [setup instructions](../README.md). Use a new directory for the first run, then reuse it after stopping the server. Keep an existing library out of this check.

```sh
scratch="$(mktemp -d)"
BLUECRAFTING_DATA_DIR="$scratch" CARGO_NET_OFFLINE=true ./run.sh
```

In another terminal, run `lsof -nP -iTCP:4317 -sTCP:LISTEN` and `curl --fail http://127.0.0.1:4317/api/status`. Check for a single loopback listener and the same SQLite version as the page header. Use a fresh browser context with requests outside that origin blocked. The page, JS, Wasm and API must all succeed.

The watchtower uses a 1000 × 480 logical canvas. Scale these test points to the displayed canvas bounds. The two view labels should sit above the canvas without covering the tower.

| Cut | Model point | Grid point | Expected in both views |
| --- | --- | --- | --- |
| Y 9 | (258, 180) | (884, 368) | Stone at (10, 9, 9) |
| Y 7 | (258, 146) | (756, 240) | Copper at (6, 7, 5) |

Click each point independently. Check the name, coordinates and matching highlight. At Y 9, the grid center clears selection. At Y 0, check all four grid corners. Resize the window and repeat. Clicking a lower exposed face should change the cut height and highlight the matching cell.

For failure tests, use a fresh, isolated browser page per case. Install the override before client initialization, for example with Playwright's `page.addInitScript`. Hide `navigator.gpu`, return no adapter from `requestAdapter`, reject `requestDevice` with a multiline error, or destroy the created device after the first frame. Expect a short message with no stack trace, a disabled slider, a hidden canvas and a working database status. Separately return HTTP 503 for `/api/status` and verify that picking still works.

## Real-world benchmark

Use a private copy of [Ryuunin's Raya Lucaria Academy](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/). The page lists `elden_ring_v1_1.zip` and describes a Java 1.21 build. The [world import evidence](milestones/archive/01-world-import.md#evidence) records the verified version and scope.

1. In M01, record source label, actual data version, spawn and academy coordinates, time to first map, memory and decoding warnings. Confirm that the source was unchanged.
2. In M02 to M04, choose a repeatable crop around a recognizable building and a second crop covering the full complex. Record the bounds. Inspect a roof, a foundation and an interior. Audit a small layer by hand.
3. In M05 to M07, reopen the saved academy without the world. Compare suggestions with a labeled sample, restore excluded terrain and check a raw resource total by hand.
4. In M08, repeat a complete run offline, from import to material planning.

If the download is missing or incompatible, record that limitation against the relevant check. Continue with controlled cases. An alternative world cannot establish that the academy works.

## Performance protocol

Run `node tests/browser/performance.cjs` with the same environment as the browser checks and the academy ZIP. It measures a complete turn in 175 four-pixel steps, varying the pitch sinusoidally by 34 pixels. It then steps 60 times from 35% of the height, jumps 40 times in strides of 71 and reverses between the extremes 40 times. The benchmark checks GPU submission, completion and the layer displayed by the next frame. Run `layers.cjs` first to check the picks on exposed faces.

The standard viewport is 1280 × 840 at display scale 1. Repeat with `SCALE=2 ONLY=academy` and then with `LARGE=1 SCALE=2 ONLY=academy` for 1920 × 1200 at scale 2. Add `SAMPLES=1` to log individual timings for pooling across runs. Keep the M03 wall times, which include polling for controls. For a closer estimate of cold map and preview times, the test also measures in the page from the click to the frame after the GPU finishes drawing all visible tiles or the completed preview. Count WebGPU vertex buffer allocations separately from resident memory.

Run `node tests/browser/repeated.cjs` for 36 consecutive visits to the original academy crop from the same map. Pick (677, 201, 1204), preview and scrub ten times per visit. Run again with `EDIT=1` to reopen a saved build in Edit, rerun detection, exclude one block, undo, save, open both materials tabs and make the same cuts. Use `TABS=1` instead to open Materials, show all 251 item and 93 resource pictures, then close the panel in one guide. Both modes check that later cycles reuse the first set of pictures. Use `ROUNDS` to change the number of cycles. Sample in the editor after returning from Preview or in the saved viewer after the last cut. Each sample records elapsed milliseconds, DOM and listener counts, heap and Wasm bytes and resident MiB after a requested collection. Chrome and local test instrumentation also use memory. The sampled maxima can miss transient peaks.

For a memory control, compare the following in a fresh Chrome profile. The test saves the detected academy, restarts without either input and opens the same two lists on each pass. It uses a headless browser pipe so it can leave the DevTools Network domain off. The second command turns recording on. Both intercept HTTP and HTTPS and reject requests outside the local origin. The third repeats the entire editing cycle with recording off. These controls use scripted button clicks. Use them to check memory. For user-facing timing, use the same Playwright actions as the earlier runs.

```sh
node tests/browser/session.cjs
RECORD=1 node tests/browser/session.cjs
EDIT=1 ROUNDS=144 node tests/browser/session.cjs
```

Use the same desktop, browser, viewport, camera path, layer sequence and crop for baseline and follow-up measurements. Record browser and GPU details, build configuration, selected volume, occupied block count, peak memory and cache state. Use a separate synthetic scene with millions of occupied blocks to avoid assuming the academy's size.

- **Navigation target** is 60 FPS. Record frame times while orbiting and crossing chunk boundaries, including stalls.
- **Loaded layer target** is under 100 ms from input to the first correct frame. Test consecutive steps, jumps and rapid reversals. Reject timings for frames with stale geometry or missing faces.
- Report cold import and first view separately. For warm interactions, record sample count, median and 95th percentile. Compare like-for-like runs.
- During an expensive operation, navigate where supported and cancel. Verify that the last valid state survives and that a superseded result cannot replace it.

Record missed targets and the affected scenarios. Keep proprietary world data, local paths and captured game assets out of the evidence.

## Check terrain detection

```sh
cargo run --locked -p minecraft --bin terrain_probe
cargo test --locked -p minecraft --bin terrain_probe same_floor -- --nocapture
```

The first command writes a synthetic Java 1.21 region to memory, reads it back and compares a tentative terrain rule with hand-labeled blocks. It reports missed construction and retained terrain separately. It needs no game files. The second command checks the current detector on the same labels at three different origins, including across chunk and section boundaries.

For the current detector run `cargo test --locked -p extraction --test terrain` and `cargo test --locked -p extraction --test buildings -- --nocapture`. The latter checks ten calibration buildings and the five previously reserved controlled sites. Run `node tests/browser/buildings.cjs` with the private world and client for both swamp walks and the reserved causeway. Run `node tests/browser/bridge.cjs` with the client for the ravine bridge and its corrections. Do not use their scores to tune the detector.

## Coverage and deliberate bugs

Install `llvm-tools-preview`, `cargo-llvm-cov` 0.9.4 and `cargo-mutants` 27.1.0 once before running these measurements. Start from a clean checkout and fetch the locked dependencies before going offline.

```sh
cargo fetch --locked
python3 tests/coverage.py --min-total 93.7 --min-server 92.9
nice -n 15 env CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true python3 tests/mutations.py
```

The total covers production Rust in `apps/server` and the five libraries `blueprint`, `extraction`, `materials`, `minecraft` and `renderer`. All six must report lines. This keeps the same scope on Linux and macOS. Shared logic in the server or libraries counts even when the Mac app calls it. The browser suite checks `apps/web`. The [packaged app checks](milestones/12-mac-app.md#verification) cover the Mac window, web view and native integration. Both clients are outside this line count.

`tests/coverage.py` runs `cargo llvm-cov --locked --workspace --exclude bluecrafting-web --exclude bluecrafting-mac --lcov`. It strips test files (`tests/`, `tests.rs`, `properties.rs`), examples, client audits, `terrain_probe` and inline `#[cfg(test)]` blocks. The limits apply before rounding. Run `python3 tests/test_coverage.py` to check the scope, missing reports and both limits without rebuilding.

The [mutation command](../tests/mutations.py) runs each group in turn with one worker. Pass `blueprint`, `materials`, `extraction` or `bake` as its last argument for just that group. Inspect `missed.txt` and `timeout.txt` in `target/mutations/<group>/mutants.out/`. Keep the raw logs local. They include absolute paths.

On Linux, each process in a mutation run inherits an 8 GiB address space limit or the existing soft limit if lower. This includes the compiler and the unmodified baseline. A broken traversal that keeps allocating can fail its test before the runner runs out of memory. macOS does not enforce this limit. The weekly workflow uses Linux.

Divide caught changes plus test timeouts by all viable changes, including survivors. A failure to compile is unviable. A failed baseline, a build timeout or an incomplete result fails the measurement. Each of the three crates must reach 80% before rounding. The separate `bake` group covers files under `crates/minecraft/src/assets/bake/` and has no threshold. Run `python3 tests/test_mutations.py` to check the scoring rules without rebuilding Rust.

## Nix on Apple silicon

Use Nix with `nix-command` and `flakes` enabled on macOS 26 or newer. From the checkout, run the following commands. Quit the app before the last command.

```sh
nix flake check --no-write-lock-file
nix build --no-write-lock-file
nix path-info -rSh ./result
nix run --offline .
nix develop --command ./run.sh --build-only
```

The [flake](../flake.nix) runs the Mac build with `--check`, including Clippy, the window test and the [bundle checks](../tests/test_bundle.py). The result must contain `Applications/Bluecrafting.app` and the `bin/bluecrafting` launcher. The recursive path list should contain just Bluecrafting. Check the launcher through a profile as well. A direct symlink to the executable can prevent Tauri from finding the bundle.

The first build and the first shell may need network access to fill the Nix store. Repeat both with `--offline` once cached. The development shell uses a separate, read-only Cargo configuration backed by [Cargo.lock](../Cargo.lock). It includes Rust, Clippy, rustfmt, the Wasm target and the matching `wasm-bindgen` executable. To change dependencies, update the Cargo lockfile outside the shell. If the Wasm bindings change, update the CLI archive and dependency hashes in the flake and rerun both builds.

## Automated GitHub checks

[Checks](../.github/workflows/checks.yml) runs on every push and pull request with read-only repository permissions and SHA-pinned actions.

- The **Rust job** (`ubuntu-latest`) runs `cargo fmt --all -- --check`, both Clippy targets (native workspace except the Mac app and `wasm32-unknown-unknown`), `cargo test --locked --workspace --exclude bluecrafting-mac` and the Python tests for mutation scoring and coverage reports. It enforces both coverage limits with `python3 tests/coverage.py --min-total 93.7 --min-server 92.9`.
- The **Mac job** (`macos-26`) runs [the packaging script](../scripts/package-mac.sh). It builds the app from the lockfile, runs Clippy and the window tests, then checks the bundle, deployment target, linked libraries, notices and rejection of local build paths. It checks the ZIP, SHA-256 and [local cask](mac.md#test-homebrew-locally) inputs without installing or publishing anything.
- The **browser job** (`macos-latest`) builds the release bundle with `./run.sh --build-only` and runs the ten scripts below. Its WebGPU probe loads a loopback page in Chromium twice. On the first green push, the default launch found no adapter and `--enable-unsafe-webgpu` exposed SwiftShader. Use software rendering for correctness checks only.
- The **nightly property job** (`schedule`, `workflow_dispatch`) runs all property test targets five times with fresh random `BLUECRAFTING_PROP_SEED` values.

To replay a nightly failure, copy the logged `BLUECRAFTING_PROP_SEED` into the failing command, for example `BLUECRAFTING_PROP_SEED=123 cargo test --locked -p extraction --test properties`. Unset `PROPTEST_RNG_SEED` first. It overrides the seed for every property. The [shared configuration](../tests/property.rs) accepts decimal integers from 0 to 18446744073709551615 and rejects invalid values in either variable. With both unset, each group uses its fixed default.

The [mutation workflow](../.github/workflows/mutations.yml) runs on Sundays at 02:17 UTC and on manual dispatch. The workflow splits extraction into four jobs and model baking into two. Blueprint and materials each use one job. Each uploads only a JSON file with four counts, kept for one day. The final job adds the counts for each group before checking the target. Individual survivors appear in the job logs.

All 65 runnable scripts in `tests/browser/` (excluding the four helpers `fixture.cjs`, `harbor.cjs`, `memory.cjs` and `runtime.cjs`) are grouped by what they require:

| Group | Count | Scripts | Why it runs there |
| --- | ---: | --- | --- |
| GitHub CI (synthetic + WebGPU) | 3 | `game-versions.cjs`, `import.cjs`, `versions.cjs` | Generates synthetic worlds and synthetic archives locally. Needs WebGPU on the runner. |
| GitHub CI (generated client + WebGPU) | 7 | `crop.cjs`, `focus.cjs`, `keyboard.cjs`, `materials.cjs`, `restore.cjs`, `saves.cjs`, `wand.cjs` | Uses the same saves, interactions, selection bytes, item totals and icon checks as the local runs. |
| Local only (private world + WebGPU) | 2 | `footprint.cjs`, `map.cjs` | Reads `BLUECRAFTING_WORLD` for map and footprint coverage. |
| Local only (private world + client JAR + WebGPU) | 11 | `academy.cjs`, `buildings.cjs`, `java-world.cjs`, `loading.cjs`, `parts.cjs`, `performance.cjs`, `repeated.cjs`, `resources.cjs`, `roundtrip.cjs`, `session.cjs`, `walkthrough.cjs` | Requires the private academy world or a real Java save plus an official client JAR. `performance.cjs` also needs a quiet local machine. |
| Local only (client JAR + WebGPU) | 42 | `box.cjs`, `bridge.cjs`, `brush.cjs`, `catalog.cjs`, `colors.cjs`, `conflict.cjs`, `containers.cjs`, `counts.cjs`, `detection-device.cjs`, `detection-retry.cjs`, `disconnect.cjs`, `distance.cjs`, `draft.cjs`, `edges.cjs`, `furniture.cjs`, `game.cjs`, `grid.cjs`, `harvest.cjs`, `heights.cjs`, `inspect.cjs`, `interrupted.cjs`, `java-pictures.cjs`, `layers.cjs`, `library.cjs`, `manage.cjs`, `missing-recipe.cjs`, `models.cjs`, `notices.cjs`, `pictures.cjs`, `polygon.cjs`, `pots.cjs`, `preview.cjs`, `raw.cjs`, `refine.cjs`, `region.cjs`, `reload.cjs`, `revisions.cjs`, `seams.cjs`, `sections.cjs`, `smithy.cjs`, `terrain.cjs`, `transparency.cjs` | Uses synthetic saves but loads vanilla models, textures or recipes from an unmodified local Java client JAR. |

To reproduce the seven 3D checks with the generated client, follow the [browser setup](#browser-regression-checks) and leave both private inputs unset. The [runtime](../tests/browser/runtime.cjs) creates a [small archive](../tests/browser/client.py) in a temporary directory for each script. It contains only generated JSON and checkerboard PNGs. The offline restarts in Saves and Restore still supply an explicit missing path. Without the synthetic option, these scripts use the local client as before.

```sh
export BLUECRAFTING_SOFTWARE_GPU=1
for check in saves restore crop wand materials focus keyboard; do
    BLUECRAFTING_SYNTHETIC_CLIENT=1 node "tests/browser/$check.cjs" || exit 1
done
```

## Review a Mac release

The [draft release workflow](../.github/workflows/release.yml) starts on a newly pushed version tag such as `v1.1.0`. Before tagging, get the product owner's approval and confirm that [Checks](../.github/workflows/checks.yml) passed for that exact commit on `main`. Use an unused tag that matches [the Mac package](../apps/mac/Cargo.toml), which inherits the [workspace version](../Cargo.toml). Leave earlier tags in place. The tag is public even while the release is a draft. Pushing it starts both the draft workflow and a new Checks run. Removing the draft and tag leaves both runs and their logs public.

The job runs [the same packaging checks as a local build](mac.md#build-and-check-the-archive) on macOS 26 without a build cache. It checks the ZIP against `FILES` in [the packager](../scripts/package_mac.py) and requires an arm64 executable. Only this job has write access. Its last step checks that the ZIP matches its checksum, the tag still points to the same object and no release already uses it. It creates a draft and checks the draft flag, tag, filenames and sizes. It never publishes or replaces a release. If a step fails, inspect the release list for an incomplete draft before doing anything else.

1. With repository write access, confirm that the draft contains just the ZIP and its SHA-256 file. Open the public release list without signing in and confirm that the draft is absent.
2. Download both files into one directory. For `v1.1.0`, run `shasum -a 256 -c Bluecrafting-v1.1.0-macOS.zip.sha256` there and check for `OK`.
3. Extract the ZIP and check for one `Bluecrafting.app` at its root. Verify the app version, architecture and minimum macOS version. This build is not signed or notarized. Keep quarantine enabled. Follow the [distribution checks](mac.md#future-distribution-by-the-owner) before a public release.
4. Only the product owner publishes a release. For a trial, remove the draft and its test tag with the owner's approval and verify both are gone.
5. After the trial, inspect the logs of both workflows for credentials, personal paths or email addresses, private world names and game data.

## Check a running server

With the app running, `curl -i http://127.0.0.1:4317/api/status` shows the app version in the `X-Bluecrafting-Version` header and the SQLite version in the body. Check the browser network panel for local requests only.

For browser tests, setting `BLUECRAFTING_WORLD` to a folder or ZIP or `BLUECRAFTING_JAR` to the client file before launch replaces the corresponding file chooser. Unset both and restart for normal use.
