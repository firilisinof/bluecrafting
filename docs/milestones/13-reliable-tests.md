# M13 Reliable tests

**Status** Done

All four targets passed [technical review](#technical-review). The [draft trial](#m137--2026-12-29--draft-trial) passed and the temporary draft and tag were removed. Version 1.1.0 remains unpublished.

**Depends on** Nothing for M13.1 to M13.6, which run alongside M10 to M12. M13.7 needs [M12](12-mac-app.md).

[Roadmap](../roadmap.md) · [Verification plan](../verification.md) · [D24](../decisions/README.md#d24-measure-the-tests-and-check-every-push)

## Objective

Know how much the tests can be trusted, and run them on every push. A contributor should learn within minutes that a change broke something.

## Targets

| Metric | What it tells us | Target |
| --- | --- | --- |
| Line coverage | Which code never runs in a test | 85% in total and 70% for the server. It never drops |
| Bugs caught | How many deliberate bugs make a test fail | 80% each for `blueprint`, `extraction` and `materials` |
| Flaky tests | Whether a result can be trusted | 20 full runs in a row without a random failure |
| Check time | Whether people will wait for the checks | Under 10 minutes for each push |

Coverage alone is a weak goal. The first property tests raised it by less than one point and still found a [real defect](#evidence). Don't add a test that only runs lines without checking a result.

## Baseline

### Initial measurement (with inline test blocks)

Measured at `9377e24` on 2026-12-28 with Rust 1.99.0 and LLVM 23.1.7. This is line coverage from the 115 regular native tests.

| Part | Lines | Covered |
| --- | ---: | ---: |
| `crates/blueprint` | 685 | 92.6% |
| `crates/extraction` | 1,281 | 97.7% |
| `crates/materials` | 992 | 95.7% |
| `crates/minecraft` | 4,380 | 78.9% |
| `crates/renderer` | 625 | 79.4% |
| `apps/server` | 1,717 | 44.3% |
| Total | 9,680 | 78.0% |

The count leaves out dependencies, examples, files under `tests/`, files named `tests.rs` and the client audits. It also leaves out `apps/web`, which only runs as Wasm in a browser and is checked by the browser suite. Inline test modules in other files are still counted. The browser suite exercises the server too, but adds nothing to these numbers.

### Production-only baseline (M13.1)

Measured at `bbbc45a` on 2026-12-28 with `python3 tests/coverage.py` (Rust 1.99.0, `cargo-llvm-cov` 0.9.4, 149 regular native tests).

| Part | Lines | Covered |
| --- | ---: | ---: |
| `crates/blueprint` | 536 | 95.9% |
| `crates/extraction` | 1,443 | 98.7% |
| `crates/materials` | 881 | 95.9% |
| `crates/minecraft` | 3,717 | 77.3% |
| `crates/renderer` | 413 | 80.1% |
| `apps/server` | 1,424 | 39.8% |
| Total | 8,414 | 77.9% |

The two tables differ for two reasons. First, `tests/coverage.py` excludes every `#[cfg(test)]` block inside source files, which removes 1,266 test lines from the denominator and lowers `apps/server` from 44.3% to 39.8% (at `727b5e8`, before M10.3 landed, the same script measured 77.1% in total across 8,097 lines and 39.8% for `apps/server`). Second, commits between `9377e24` and `bbbc45a` added property tests across all six crates and M10.3 added 317 well-covered production lines in `crates/extraction`.

### Deliberate bugs baseline (M13.1)

Measured on 2026-12-28 with `cargo-mutants` 27.1.0 (`-- --locked`). `blueprint` was measured at `727b5e8` and `materials` across `7866980` and `c7abc43` (identical `crates/blueprint` and `crates/materials` trees as `bbbc45a`).

| Crate | Tested | Caught | Timeout | Missed | Unviable | Caught share (viable) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `crates/blueprint` | 442 | 341 | 1 | 84 | 16 | 80.3% (342 / 426) |
| `crates/materials` | 376 | 272 | 1 | 93 | 10 | 74.6% (273 / 366) |
| `crates/extraction` | [831 of 1,850](#m135--2026-12-28--extraction-boundaries) | 604 | 38 | 183 | 6 | Partial, no score |

The caught share counts a timeout as caught (without timeouts: 80.2% for `blueprint` and 74.5% for `materials`).

The [first green push](#m133--2026-12-28--push-and-nightly-workflow) established the GitHub check times. The [consecutive runs](#m136--2026-12-28--consecutive-runs) cover the Rust workspace and the browser suite.

## Tasks

- [x] **M13.1** Make the measurements repeatable. Add one documented command for coverage and one for deliberate bugs, such as `cargo llvm-cov` and `cargo mutants`. Leave all test code out of the coverage count and record the new baseline next to the old one. Record a baseline for deliberate bugs in `blueprint` and `materials`. Measure `extraction` once the detector and the wand from [M10](10-selection.md) are final.
- [x] **M13.2** Add property-based tests for the rules that must always hold. Cover coordinates across zero and section seams, selection edits with undo and redo, saving and reopening, outlines, recipe totals, damaged input and the parts of the 3D model that must be redrawn. A failure must print what is needed to repeat it. Keep each failure that was found as a regular test.
- [x] **M13.3** Check every push on GitHub. Run formatting, Clippy for both targets, the Rust tests, coverage, and the browser tests that work there. Find out early whether the hosted machines can run WebGPU. List each test that stays local because it needs a private world, the official game files or a real GPU, and keep those in the local suite. Run the property tests with new random cases every night.
- [x] **M13.4** Raise coverage to the target. Start with the server, where crops, saves, worlds and game files are the least covered. Then cover the special models in `crates/minecraft`. Fail the check when coverage falls below the recorded value, and raise that value as coverage improves.
- [x] **M13.5** Raise the share of deliberate bugs caught to the target. For each one that survives, add a test or record why it changes nothing a player could notice. Run this on a schedule, since it is too slow for every push.
- [x] **M13.6** Remove flaky tests. Fix the `waitForResponse` calls that can fail outside their test, then run the full suite 20 times in a row. A retry can't count as a pass. Bring the checks for a push under 10 minutes.
- [x] **M13.7** Prepare releases. When a version tag is pushed, build the Mac app on GitHub, calculate checksums and create a draft release. The product owner reviews and publishes it. Signing and notarization stay out until the product owner sets them up.

## Rules

- Never commit or upload game files, private worlds or pictures made from them, including in logs and check results. The repository is public.
- Give each workflow read-only access and pin every action to a full commit hash. Only the job that creates a draft release may write.
- Never weaken or delete a check to reach a target. Explain every changed expected value.
- Report a defect in the app before changing the test that found it.

## Acceptance criteria

All four targets hold on the final build. A deliberate mistake pushed to a test branch makes the checks fail, and the message shows where. A trial tag produces a draft release that stays unpublished.

## Verification

1. Repeat both measurements from a clean checkout with the documented commands.
2. Push one mistake of each kind to a test branch: formatting, a Clippy warning, a failing Rust test, a failing browser test and lower coverage. Confirm that each one is caught.
3. Read the results of 20 full runs in a row. Record every failure and its cause.
4. Search the logs and files from the checks for private data.
5. Confirm that the draft release isn't visible to the public, then delete the trial draft and its tag.

## Evidence

### First property tests / 2026-12-28

- Six commits on the branch `tests` added 22 tests, taking the regular native tests from 115 to 137. They compare the app with independent, simpler versions of the same rules. They still need approval before reaching `main`.
- Without the new test code in `apps/server`, coverage went from 78.0% to 78.8%.
- They found that `Models::decode` accepts model data with a missing piece at the end.
- The reviewer made nine deliberate changes to `blueprint`, `extraction`, `materials` and `renderer`, then ran the tests of the changed package. The older tests caught five and the new ones caught eight. Neither caught a change at the seam between two parts of the 3D model. Nine hand-picked changes are too few for a baseline.

### M13.2 / 2026-12-28 / Model transfer

- Integrated the six reviewed property test commits. All 138 regular Rust tests passed with both Clippy targets.
- Reproduced the reported failure by removing all 4,096 bytes of the last row from a two-row texture. Added the original byte count to the [session packet](../architecture.md#resource-limits). The decoder now rejects a whole row missing or added in both previews and icons. The saved file format is unchanged.
- The regression failed before the fix and passed afterward. The blueprint tests, Clippy, release build and the Models, Furniture, Game versions and Resources browser runs passed. Continue the test measurements in M13.1 alongside the detector comparison in M10.3.

### M13.1 / 2026-12-28 / Coverage and mutation baselines

- Added [coverage.py](../../tests/coverage.py) and documented the coverage and `cargo mutants` commands in the [verification plan](../verification.md#coverage-and-deliberate-bugs).
- Ran `python3 tests/coverage.py` at `bbbc45a`: 77.9% total line coverage (8,414 production lines, excluding all `#[cfg(test)]` blocks) and 39.8% for `apps/server` (1,424 lines). Verified `--min-total 77.9 --min-server 39.8` passes while `--min-total 78.0` and `--min-server 39.9` exit non-zero.
- Ran `cargo mutants` on `blueprint` (341 caught, 1 timeout, 84 missed, 16 unviable across 442 mutants, 80.3% caught share) and `materials` (272 caught, 1 timeout, 93 missed, 10 unviable across 376 mutants, 74.6% caught share).
- Main surviving mutation groups for M13.5: in `blueprint`, `JavaVersion` conversions, `NoticeKind::incomplete`, `ChunkIssue::from_tile`, `Volume::validate` and `Models::unpack` boundary checks (`Selection` `|` vs `^` on disjoint bitfields are equivalent). In `materials`, `parts.rs` multi-block orientations, `recipe/defaults.rs` choice rules and `recipe/read.rs` JSON limit and furnace-type arms.

### M13.3 / 2026-12-28 / Push and nightly workflow

- Added [checks.yml](../../.github/workflows/checks.yml) with `permissions: contents: read` and all actions pinned to 40-character commit SHAs.
- Split the checks into `rust` (`ubuntu-latest`: formatting, native and Wasm Clippy, workspace tests, production coverage gate at 78.5% total and 39.8% server with `cargo-llvm-cov@0.9.4`), `browser` (`macos-latest`: release build, pinned `playwright-core@1.62.1` installed with `--ignore-scripts`, Chromium WebGPU probe with default and `--enable-unsafe-webgpu` flags, and `import.cjs`, `versions.cjs` and `game-versions.cjs`) and `nightly-properties` (five fresh random `BLUECRAFTING_PROP_SEED` runs per night). Each job uses a 25-minute timeout while keeping 10 minutes as the target, and only pull request runs cancel in progress.
- Classified all 62 runnable browser scripts in [verification.md](../verification.md#automated-github-checks): 3 run in GitHub CI, 13 stay local for private worlds and 46 stay local for an official Java client JAR.
- Verified locally with `BLUECRAFTING_WORLD` and `BLUECRAFTING_JAR` unset: `import.cjs`, `versions.cjs` and `game-versions.cjs` passed in 11 seconds on port 4617, and all `rust` job commands passed locally.
- On the first green push (`6e66bfa`), the Linux Rust job took 323 s and the macOS browser job took 354 s without a cache. With a warm cache on `183721b`, they took 154 s and 146 s. Each job finished within 10 minutes.
- Pinning Rust 1.99.0 brought the Linux line count on `6e66bfa` into agreement with macOS. Both counted 9,117 production lines with 79.2% covered overall and 39.8% in the server.
- On a loopback page on `macos-latest`, Chromium found no WebGPU adapter by default. With `--enable-unsafe-webgpu` it found the SwiftShader software adapter. M13.6 will check which additional 3D flows can run there with synthetic assets.

### M13.2 / 2026-12-28 / `proptest` pilot on `crates/extraction`

- Added `proptest` 1.12.0 (`default-features = false`, `features = ["std"]`) under `[dev-dependencies]` in `crates/extraction/Cargo.toml`. Confirmed all seven new crates locked in `Cargo.lock` (`proptest`, `chacha20`, `core_detect`, `rand`, `rand_core`, `rand_xorshift`, `unarray`) are licensed `MIT OR Apache-2.0` under [D22](../decisions/README.md#d22-license-under-mit) and neither `bluecrafting-server` nor `bluecrafting-web` includes `proptest` in normal dependencies.
- Converted all six tests in `crates/extraction/tests/properties.rs` to shrinkable `proptest` strategies (1,024 cases for polygons and rectangles, 512 for history and wand, 128 for the detector) with fixed `RngSeed::Fixed` seeded from `BLUECRAFTING_PROP_SEED` (while still honoring `PROPTEST_RNG_SEED`), independent star-polygon simplicity verification without filtering through `polygon::validate` and small 2 to 4 entry block palettes so adjacent same-name differing states recur frequently. All six pass in 0.48 s across default and random seeds.
- Verified shrinking against a deliberate bug (removing `self.redo.clear()` in `History::record`): `proptest` shrank a 60-step walk down to a `2 × 1 × 2` volume with one decoration and three operations (`Apply`, `Undo`, `Apply`) in 0.01 s and printed the regression seed.
- Confirmed all four Note 93 deliberate bugs (`polygon.rs` `cross` `p == 0` to `p == 1`, wand limit `==` to `>`, wand missing `&& self.visible(other)`, and `Match::State` comparing only names) are caught on the fixed default seed and 3 of 3 on `PROPTEST_RNG_SEED` 1, 2 and 3.

### M13.2 / 2026-12-28 / Remaining five crates migrated to `proptest`

- Migrated `crates/blueprint`, `crates/materials` (`tests/properties.rs` and `recipe::read::tests`), `crates/renderer`, `crates/minecraft` (`tests/properties.rs` and `nbt::properties`) and `apps/server` (`library::properties`) to `proptest` 1.12.0 (`default-features = false`, `features = ["std"]`, no new crates added to `Cargo.lock`). Every suite uses `RngSeed::Fixed` seeded from `BLUECRAFTING_PROP_SEED` while still honoring `PROPTEST_RNG_SEED`.
- Deliberate-bug comparisons across the default seed and `PROPTEST_RNG_SEED` 1, 2 and 3:
  - `blueprint` (0.07 s): caught all 4 of 4 (3/3 + default), up from 2 of 4 before (`bounds` `div_euclid`, `MAX_BLOCKS` `>` to `>=`, `apply_suggestions` `!=` to `==` and `Models::unpack` pixel-length check).
  - `materials` (0.07 s + 0.05 s): caught all 4 of 4 (3/3 + default) for furnace coal rounding, overflow wrap, graph self-loops and recipe ordering.
  - `renderer` (0.03 s): caught all 3 of 3 `mesh::touched` seam mutations (3/3 + default), including the one-cell neighbor chunk check.
  - `minecraft` (0.50 s + 0.03 s): caught `nbt::limited` exact cap and nested sign `translate` slot mutations.
  - `apps/server` (2.17 s): caught both `library::format` checksum removal and leaked revision-file cleanup (3/3 + default).

### M13.2 and M13.6 / 2026-12-29 / Property seeds and server polling

- On `8624db7`, all eight property suites passed with a mistyped `BLUECRAFTING_PROP_SEED`. The [shared configuration](../../tests/property.rs) now names the invalid variable and the allowed range. On macOS all eight suites rejected each of 17 invalid inputs or combinations, including empty, out-of-range and non-UTF-8 values. Across 17 groups and seven valid configurations, the effective seeds and case counts matched the previous rules.
- The [server route tests](../../apps/server/src/worlds/tests.rs) now allow ten seconds for polling a world, game, crop or terrain operation on a busy runner. The old limit was 200 polls. The 10 ms interval, status checks and expected results are unchanged.
- Ran the eight property suites and the five in-process world tests 20 times without retries, including the default seeds, both ends of the valid range, direct overrides and 15 fresh seeds. All 980 results passed. The local recipe audit stayed ignored. This targeted check is separate from the [full series](#m136--2026-12-29--browser-series-on-856a8b4). Formatting and native Clippy passed. All 3,444 names in the four mutation plans still matched `856a8b4`.

### M13.6 / 2026-12-29 / Last status after a pause

- On macOS, a separate in-process router returned a pending state to each of the four [polling helpers](../../apps/server/src/worlds/tests.rs). Paused the helpers for 10.11 seconds before letting them continue. The versions from `b60024e` timed out without reading the next response, even when the operation had finished.
- Each helper now makes one final request after the deadline. In all four cases, a completed operation returned its result, a reported failure reached the caller, a pending operation timed out and HTTP 500 failed the status assertion. An immediate result still took one request. The deadline, polling interval and assertions stayed the same.
- All five world route tests passed 20 times in a row, giving 100 passes without retries. Formatting and server Clippy passed.

### M13.4 / 2026-12-28 / Server HTTP route coverage

- Sent requests through the [server router](../../apps/server/src/worlds/tests.rs) with synthetic worlds and client archives. Covered world import, tiles, region refresh, rectangle and polygon height suggestions, the four-world limit, client mismatch recovery, cold cache reload, corruption, icons, crops, models, materials, terrain, footprint validation and saving. Checked thumbnails, renames, copies, deletions and reopening without the original world or client.
- Each router owns its launch paths. Tests can run concurrently without changing the environment of other threads. Moving the world or replacing a synthetic client exercises missing files and retries. The native picker still opens when no path was supplied.
- The [library tests](../../apps/server/src/library/tests.rs) reject a mismatched build ID or occupied size and try to save the same revision from two library handles. Removing `AND token=?9` made that test fail.
- All 21 server tests passed. Raised the [coverage minimum](../../.github/workflows/checks.yml) to 87.0% overall and 90.0% for the server. Next, check stale revisions across the crop routes and confirm coverage on the merged build.

### M13.4 / 2026-12-28 / Stale crop requests

- Once a second crop is ready, asking for data, models, the selection or materials from the first revision returns HTTP 409. Verified each response before closing the session.
- Repeated all 21 server tests 20 times, using four test processes in parallel and eight threads per process. All 420 passed. In a clean build, [the coverage check](../../tests/coverage.py) reported 90.7% across 1,444 server lines and 87.6% across 9,146 lines overall.
- Next, confirm the numbers on the hosted runner and check the special model assertions.

### M13.4 / 2026-12-28 / Hosted coverage

- The [Linux and macOS jobs on 70977b9](https://github.com/firilisinof/bluecrafting/actions/runs/52300433360) passed. Both systems counted 9,146 production lines. The server measured 90.7% on both. Extraction measured 97.4% on Linux and 98.1% locally.
- Set the minimum to the hosted result, 87.4% overall and 90.7% for the server. Checked the local report against both unrounded limits. The special model tests remain open.

### M13.4 / 2026-12-28 / Special models and decorations in `crates/minecraft`

- Added [special.rs](../../crates/minecraft/tests/special.rs) using synthetic client archives (0.13 s runtime) verifying exact Java bounding boxes in sixteenths, exact Y-axis rotations across all four facings and 16-step rotations, all six shulker box orientations, marker-painted entity UV rectangles sampled directly from `models.pixels`, version gates (4786 and 4903), missing-texture fallback, and sign glyph bounds strictly inside and in front of or behind each board for beds, standing/wall/hanging signs, standing/wall banners, all seven skull and head types (including piglin and dragon heads), shulker boxes, decorated pots, conduits, technical markers, end portal/gateway, bell/enchanting table/lectern add-ons, single/double/ender/trapped/copper chests, copper golem statues across poses, and attached/free decorations (sherds, banner patterns, glowing sign glyphs, item frames, paintings).
- Verified 11 of 11 deliberate position and rotation mutations in `crates/minecraft/src/assets/bake` fail `special.rs` (all 8 changes from review note 100 plus chest latch moved to the back, sitting golem head offset removed and decorated pot rim height shortened).
- Production coverage measured by `python3 tests/coverage.py`: `crates/minecraft` rose from 77.7% to 90.8% (3,717 lines), `apps/server` stays at 90.7% (1,444 lines) and total coverage reached 92.9% across 9,146 production lines (92.7% expected on Linux given the 0.2% `extraction` difference). Raised the workflow floor in [checks.yml](../../.github/workflows/checks.yml) to 92.6% total and 90.7% for `apps/server`. Task M13.4 is complete.

### M13.6 / 2026-12-28 / Closing the local listener

- At `7c14e0e` the [server test](../../apps/server/src/access/tests.rs) failed three times in 300 runs alongside the library import tests on macOS. A connection appeared to succeed during teardown even though the listener was gone. A second attempt was refused.
- The test now sends the same authenticated status request if a connection opens during shutdown. Any response byte fails the test. The port must refuse a connection within one second. There is no fixed delay or test retry.
- Ran three concurrent copies of the full server group on macOS, 300 runs in total, including the pending import recovery test. All 10,200 checks passed in 807 seconds. This stress check is separate from the final 20 workspace runs.
- The reviewer repeated the affected group with four copies running at once. All 176 runs passed. In a separate check, ran the shutdown assertion from `fd65835` with a simulated socket and clock. It accepted a refusal after a reset, but failed on a single response byte even after a reset. A stalled read and repeated disconnects past the one-second deadline also failed.

### M13.6 / 2026-12-28 / Remaining synthetic `waitForResponse` pairing

- Audited every `waitForResponse` call across `tests/browser/` and paired all remaining unpaired calls in 16 synthetic browser scripts (`counts`, `crop`, `draft`, `furniture`, `game-versions`, `game`, `heights`, `import`, `library`, `manage`, `missing-recipe`, `models`, `notices`, `polygon`, `raw`, `terrain`) with `Promise.all`, plus replaced a hardcoded port 4317 URL in `import.cjs` with `origin`.
- Verified all 16 scripts pass in a clean scratch run on port 4617 in 99 s. The [private browser checks](#m136--2026-12-28--private-browser-waits) followed separately.
- Ran the same 16 scripts on the merged build in Chrome 159. All passed, including cancellation during imports and terrain edits.

### M13.4 / 2026-12-28 / Height scans

- The [route test](../../apps/server/src/worlds/tests.rs) now requires `[3, 6]` for both outlines. The grass at Y 3 supplies the lower fifth of supported surfaces and the plank walls end at Y 6. An ungenerated chunk returns HTTP 422 with instructions for manual entry.
- Dropping the request before the next tile stops a scan of readable terrain. A missing chunk on a live request still reports a read error. In separate runs, the new test failed when the chunk progress check always succeeded and when the error handler treated all requests as disconnected.
- All 22 tests in `cargo test --locked -p bluecrafting-server` and the server Clippy check passed.
- The production report measured 8,519 of 9,164 lines overall and 1,333 of 1,462 server lines on macOS. Raised the minimums to 92.7% and 91.1%, allowing for the previously measured Linux difference in extraction. Both floors passed on `e1d1a55`.

### M13.5 / 2026-12-28 / Lid depth and mattress sides

- In [the special model tests](../../crates/minecraft/tests/special.rs), check the 12-pixel shulker lid in all six orientations. It overlaps the eight-pixel base by four pixels. Distinct markers identify the four 6 × 16 side strips of the head and foot of a south-facing bed.
- Both tests passed with `cargo test --locked -p minecraft --test special`. Shortening the lid by two pixels and swapping the width and height of a mattress strip each failed the geometry and texture test in isolation.

### M13.5 / 2026-12-28 / Saved crop and title boundaries

- In a scratch copy, `cargo test --locked -p blueprint` initially passed with an unchecked decoration anchor, a palette index equal to the palette length or a title limit in bytes. Each change now fails a test. All 13 tests passed on the unchanged implementation.
- The [crop test](../../crates/blueprint/tests/validation.rs) checks the first invalid index in the saved bytes and each of the six sides of the crop. A title with 100 multibyte characters and surrounding spaces is valid after trimming. One more character exceeds the limit.

### M13.5 / 2026-12-28 / Recipe boundaries

- The [recipe tests](../../crates/materials/src/recipe/read/tests.rs) resolve 16 nested tags to an oak log and reject a seventeenth. A 3 × 3 hay bale recipe consumes nine wheat. Four rows or four columns are invalid. Reducing the tag depth to two and allowing a fourth row both passed before this change and failed afterward.
- The [placement suite](../../crates/materials/tests/placements.rs) already failed when the whole build showed a placement from below or when a single split object lost its notice. All 28 regular tests in `cargo test --locked -p materials` passed. Two client audits stayed local.

### M13.5 / 2026-12-28 / NBT and save guards

- The [NBT test](../../crates/minecraft/src/nbt.rs) reads 262,144 byte entries and rejects a declaration of 262,145 before reading the payload. Lowering or raising the limit by one passed before this change. Each now fails the test. All 54 regular tests in `cargo test --locked -p minecraft` passed. Three client audits require local files.
- Replayed the remaining server changes in separate scratch builds. The [library tests](../../apps/server/src/library/tests.rs) caught removal of the build ID comparison, the occupied size comparison and the revision token condition in the update.

### M13.5 / 2026-12-28 / Placement rules

- The [placement tests](../../crates/materials/tests/placements.rs) check six directions for both piston types and four for beds. Removing either part must leave one item and a split notice at the remaining position. Other cases cover mismatched neighbors, mature pitcher crops, wall moss without its base, stacked candles, fluids and planting supplies.
- Checked source labels and the order of both lists with tied quantities, repeated names and a missing conversion. All 32 regular tests in `cargo test --locked -p materials` passed, as did Clippy. The new mutation score still needs a full run.

### M13.5 / 2026-12-28 / Default conversions

- Used the [conversion rules](../specifications/materials.md#choosing-a-conversion) to check three ingots each of iron, copper and gold, one sugar and two dye colors. Reversing the recipes still gave three of each raw metal, two coal, one sugar cane, one poppy and one oxeye daisy.
- Checked the choice of unstripped stems, all four cooking methods and a transmutation with a variable yield. The 35 regular `materials` tests and Clippy passed.

### M13.5 / 2026-12-28 / Recipe reader limits

- The [reader tests](../../crates/materials/src/recipe/read/tests.rs) accept nine keys or slots, a 65,536-byte JSON file and 64 distinct alternatives after tag expansion. They reject the first value over each limit, retain readable recipes alongside damaged inputs and check that a duplicate option uses no extra slot.
- Checked the separate limits of 512 resolved tags, 4,096 recipes and 131,072 expanded entries. At the last limit exactly 2,048 recipes using a 64-item tag remain usable. All 40 regular tests in `cargo test --locked -p materials` and Clippy passed.
- Added the ingredient name boundary found in review. The reader accepts 128 characters after the `minecraft:` prefix and rejects 129 even without the prefix. All 41 regular materials tests and Clippy passed.

### M13.5 / 2026-12-28 / Shared blueprint data

- The [protocol tests](../../crates/blueprint/tests/protocol.rs) match five [release and data version pairs](../specifications/world-import.md#supported-java-releases), reject an unlisted version, read two warnings after the map tile planes and reject short or malformed tiles. Checked incomplete material notices, reserved height values and the liquid flag used by the shader.
- Checked the [saved selection bytes](../specifications/blueprint-format.md) of attached details and a free frame after a manual edit. A second application of the same proposal reports no change. Checked the inclusive limits of 64 million positions and 4,096 chunks separately. All 19 regular `blueprint` tests and Clippy passed.

### M13.5 / 2026-12-28 / Crop format limits

- Checked both sides of the [65,536-entry palette and decoration limits](../specifications/blueprint-format.md#file-format-1) and round-tripped exactly 16 MiB of crop metadata. A single extra byte failed both encoding and decoding, even with well-formed JSON.
- Invalid states, missing or malformed sections, empty or repeated decoration IDs and nonfinite positions or rotations failed before serialization. All 22 `blueprint` tests passed. The six [validation tests](../../crates/blueprint/tests/validation.rs) took 0.09 s together.

### M13.5 / 2026-12-28 / Preview decoration keys

- A [regression test](../../crates/blueprint/tests/validation.rs) failed before the fix. In a synthetic preview packet, replacing a free frame's selection key with its anchor block's key passed the decoder. The renderer would use the block's selection for both. The server generates these packets for each preview. No player report or saved file was involved.
- The [decoder](../../crates/blueprint/src/models.rs) now checks the available pairs of selection keys and anchors, including their counts. Tests accept an omitted detail and a sign sharing its block key. They reject a reused frame key, an independent sign key, a wrong anchor and an invalid face range. The packet format and error message are unchanged.
- Confirmed that reversed face ranges fail. Round-tripped 32 MiB of model metadata, 500,000 faces and a 4,096-row texture. A single extra byte, face or row failed the corresponding check.
- All 210 regular workspace tests passed. The 11 validation tests took 0.22 s together. Clippy passed for `blueprint` and the Wasm targets. The browser suite passed with the fix, including Models, Pictures and Furniture. Java World also passed with a separate client for each of the 19 supported releases.

### M13.6 / 2026-12-28 / Five 3D checks with a generated client

- Added Saves, Restore, Crop, Wand and Materials to the [push workflow](../../.github/workflows/checks.yml). The [browser runtime](../../tests/browser/runtime.cjs) can generate a Java 1.21 archive in each test's temporary directory. It contains 50 original JSON and PNG entries, with checkerboards and simple shapes. No test assertions or time limits changed. Local runs still use the real client by default.
- In a local Rust check, opened the five synthetic saves and loaded their crops and models. No block or item picture was missing. The saved frame and diamond had their own entries, all four retained items matched and all six Harbor Gate layers summed to the expected inventory. Checked the workflow syntax and the [inventory of 64 browser scripts](../verification.md#automated-github-checks).
- On a clean local copy without private inputs, the five new checks and the three original ones passed in 34 s on Metal and 41 s on SwiftShader. The browser reported the software adapter after forcing it on this Mac.
- Added Focus and Keyboard after both passed unchanged with the same archive on both adapters. Together they took another 14 s on each. These times cover only the browser scripts. The first hosted run below covers the original eight scripts.

### M13.6 / 2026-12-28 / Private browser waits

- Paired seven remaining response waits with the actions that trigger them in Java World, Roundtrip, Walkthrough and Performance. The cancellation check still releases the delayed import only once the home control is visible. The two measured clicks still start the clock after registering the listener.
- All 68 JavaScript files passed `node --check`. Of the 74 response waits, 72 are inside `Promise.all` and two join it immediately after reading the clock. No retries, longer waits or changed expectations. Java World passed on all 19 releases. Roundtrip and Walkthrough passed too. Performance also ran alone after the response changes.
- In a rehearsal, 20 consecutive runs of `cargo test --locked --offline --workspace` passed on the same revision. Each ran 211 tests and skipped the same five ignored checks. All 4,220 results passed without retries.

### M13.6 / 2026-12-28 / Deliberate failures

Applied each mistake separately to a clean copy. All five failed locally at the intended step.

| Check | Deliberate change | Local result |
| --- | --- | --- |
| Formatting | Removed spaces around the type and value of `TILE` | Diff in `crates/blueprint/src/lib.rs` |
| Native Clippy | Added zero to `TILE` | `clippy::identity_op` on that expression |
| Workspace tests | Expected one extra block at the crop limit | `crop_limits_include_the_last_allowed_block_and_chunk` reported 64,000,000 against 64,000,001 |
| Browser | Expected success for oversized bounds | `crop.cjs` reported HTTP 422 against 200 with the generated client on SwiftShader |
| Coverage | Removed the idle client eviction test | Server coverage fell to 90.22%, below the unchanged 91.10% floor |

The clean macOS report after the preview and recipe tests covered 8,553 of 9,172 production lines (93.25%) and 1,333 of 1,462 server lines (91.18%).

On GitHub each temporary branch contained one mistake in a single commit on `c2d8077`. In each case the intended step failed and the other job for that push passed.

| Branch | Failed step | What the log showed |
| --- | --- | --- |
| `check-failures-fmt` | Check formatting | Diff for `TILE` at `crates/blueprint/src/lib.rs:16` |
| `check-failures-clippy` | Clippy native workspace | `clippy::identity_op` in `blueprint` |
| `check-failures-rust` | Run Rust test suite | `validation.rs:84` reported 64,000,000 against 64,000,001 |
| `check-failures-browser` | Run self-contained synthetic browser checks | `crop.cjs:46` reported HTTP 422 against 200 |
| `check-failures-coverage` | Check production line coverage | Overall 92.97% below 93.00% and server 90.22% below 91.10% |

Review of all 15 job logs found no personal paths, names, email addresses, tokens or private world details. The jobs uploaded no artifacts. All five trial branches were deleted. A check of the remote showed only `main`.

### M13.4 and M13.6 / 2026-12-28 / First hosted run with the generated client

- Both jobs passed on `e1d1a55`. Linux reported 93.1% over 9,183 production lines, including 91.2% over 1,462 server lines. The table rounds to one decimal place. Raised the total minimum from 92.7% to 93.0% and kept the server at 91.1% so each threshold holds before rounding.
- macOS counted the same 9,183 lines, with 8,564 covered. Checking that report at 93.0% and 91.1% passed. Raising the limits to the displayed 93.3% and 91.2% failed at 93.26% and 91.18%.
- Rust took 201 s and the browser job took 194 s. All eight scripts finished in 65 s. The five with the generated client took 39 s. Chromium 151 on hosted macOS found no default adapter and used SwiftShader with `--enable-unsafe-webgpu`.
- A review of both logs found no private paths, names, email addresses or private world details. The [failure trials](#m136--2026-12-28--deliberate-failures) received the same review.

### M13.4 / 2026-12-28 / Comparable coverage on Linux and macOS

- Kept the [production baseline](#production-only-baseline-m131) of five shared libraries and the server. These run on both systems. The browser suite checks the web client. The Mac window, web view and native integration belong to the [packaged app checks](12-mac-app.md#verification). Shared code in the six measured components still counts.
- A report containing just one covered server line passed the old check with 100% total coverage. The [coverage command](../../tests/coverage.py) now fails if any of the six components has no measured production lines. The [push tests](../../tests/test_coverage.py) omit each component in turn, exclude client and test code and compare both thresholds before rounding.
- Reprocessed the macOS report for `97c414f` against its own source. The full report still gave 8,672 of 9,242 lines overall and 1,333 of 1,462 server lines. Removing each component in turn produced six failures, each naming the missing component.
- A synthetic server report covered 10 of 11 lines (90.91%). Repeating one covered line raised the old count to 11 of 12 (91.67%), enough to pass. The [coverage reader](../../tests/coverage.py) now counts a line once per source file and credits a hit in any record. The example stays at 10 of 11 until the last line runs. Rechecked seven saved macOS reports against their own revisions. All six components kept their original counts, even when each report was included twice.
- [Linux on `3109a12`](https://github.com/firilisinof/bluecrafting/actions/runs/52343063428) covered 93.7% of 9,248 production lines. With the same Rust sources and tests, macOS on `bc505e5` covered 8,679 of 9,248 lines (93.85%). Both systems reported 91.2% for the server, with 1,333 of 1,462 lines covered on macOS. Raised the [total minimum](../../.github/workflows/checks.yml) to 93.5% and kept the server at 91.1% before rounding.

### M13.4 / 2026-12-28 / Coverage on `856a8b4`

The [push on Linux](https://github.com/firilisinof/bluecrafting/actions/runs/52378293954) and a clean export on macOS used [the same coverage script](../verification.md#coverage-and-deliberate-bugs). Both counted the same production lines. Coverage is shown to one decimal place.

| Part | Lines | Linux | macOS |
| --- | ---: | ---: | ---: |
| `crates/blueprint` | 549 | 98.5% | 99.5% |
| `crates/extraction` | 2,225 | 99.0% | 99.7% |
| `crates/materials` | 881 | 99.7% | 99.7% |
| `crates/minecraft` | 3,717 | 90.8% | 90.8% |
| `crates/renderer` | 420 | 80.5% | 80.5% |
| `apps/server` | 2,025 | 93.1% | 93.1% |
| Total | 9,817 | 93.9% | 94.1% |

- Raised the [push limits](../../.github/workflows/checks.yml) from 93.5% to 93.7% overall and from 91.1% to 92.9% on the server. Each limit is 0.2 percentage points below the lower displayed result.
- Checked the new command with synthetic line reports. Exactly 9,370 of 10,000 lines overall and 2,787 of 3,000 on the server passed. Removing one hit from either count while keeping the other at its limit failed the corresponding check. Both checks failed when both counts fell by one. The displayed percentages stayed the same in all four cases.

### M13.5 / 2026-12-28 / Scheduled measurements

- Added a [weekly and manual workflow](../../.github/workflows/mutations.yml) and a [single local command](../verification.md#coverage-and-deliberate-bugs). On a push only the small scoring tests run alongside the existing checks. The eight scheduled jobs each write one file containing the four counts. They keep no raw mutation files as artifacts.
- Compared `cargo mutants --list` with the combined job lists. Blueprint had 446 changes and materials had 376. The four extraction jobs covered 1,850 and the two model baking jobs covered 739. All 3,411 names appeared exactly once. These are counts of proposed changes. See the [complete run](#m135--2026-12-29--complete-run-on-856a8b4) for scores.
- The [scoring tests](../../tests/test_mutations.py) passed. The report accepted 80%, failed 79.99% and combined unequal counts before comparing. A missing result, a failed baseline and a build timeout all failed the measurement. Reading the original blueprint output reproduced 342 of 426 viable changes. Checked the workflow syntax and action pins locally.
- In a damaged report, repeating one caught change in both the plan and the results turned 3/4 into a passing 4/5. The scorer now rejects repeated names within a job. The regression test failed before the fix and passed afterward. Rechecked 14 complete local reports with 294 results. Their counts stayed the same. On `1356ec2` the eight job lists matched the four full lists with 3,444 distinct names, including 1,879 for extraction.
- In the [first hosted measurement](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999), extraction part 2 lost its runner after a test replacing `has` with `true` timed out. That change lets the traversal revisit cleared columns indefinitely. The log shows a shutdown signal and leaves the cause unresolved. This run cannot supply a complete score.
- The [mutation command](../../tests/mutations.py) now caps each Linux process at 8 GiB of address space and preserves stricter limits. The new Linux check asks a child to reserve 1 MiB and then 8 GiB without writing to the pages. Only the first request should succeed. On macOS all three scoring tests passed and the allocation test was skipped.
- On the Ubuntu push run for `1054b7a`, all four [runner tests](../../tests/test_mutations.py) passed without skips. The child inherited the limit, reserved 1 MiB and got `ENOMEM` at 8 GiB. The parent recovered its previous limits.
- The [height scan unit test](../../crates/extraction/src/terrain/heights.rs) checks an empty level and all 130 columns after marking four across three words. In a separate copy, replacing `has` with `true` failed the empty level check in the library tests, before the integration tests traverse a basement. Restoring it passed all seven library tests. The same test passed on the original helpers in isolation and failed on all 19 proposed changes to `mark` and `has`. All 121 extraction tests and native Clippy passed on macOS.

### M13.5 / 2026-12-29 / Complete run on `856a8b4`

All three crates cleared 80% in the [hosted run](https://github.com/firilisinof/bluecrafting/actions/runs/52379947364). The eight jobs started from clean checkouts and used Rust 1.99.0 and `cargo-mutants` 27.1.0. The eight plans matched `cargo mutants --list` on the same revision. All 3,444 names appeared once. Each survivor and timeout matched its planned job.

The [score](../verification.md#coverage-and-deliberate-bugs) counts failed tests and test timeouts among changes that compile. A test failure means the suite detected the change. Every survivor counts as missed, including the equivalent ones.

| Group | Proposed | Failed a test | Timed out | Passed | Failed to compile | Score |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `blueprint` | 450 | 424 | 0 | 10 | 16 | 424/434 (97.7%) |
| `materials` | 376 | 363 | 1 | 2 | 10 | 364/366 (99.5%) |
| `extraction` | 1,879 | 1,774 | 36 | 34 | 35 | 1,810/1,844 (98.2%) |
| `bake` | 739 | 317 | 0 | 359 | 63 | 317/676 (46.9%) |

- Excluding timeouts gives 424/434 (97.7%) for blueprint, 363/365 (99.5%) for materials and 1,774/1,808 (98.1%) for extraction. If every timeout counted as missed, test failures alone would still cover 97.7%, 99.2% and 96.2%.
- The ten [blueprint survivors](#m135--2026-12-28--blueprint-at-the-world-border) and two [materials survivors](#m135--2026-12-28--material-counts-and-recipes) match the previously explained changes. None of the four boundary changes appeared among the survivors or timeouts. The materials timeout left the recipe scan at index zero.
- All four extraction jobs finished. Parts 0 through 3 proposed 470, 470, 470 and 469 changes and missed 5, 4, 13 and 12. Among the 34 misses, 21 have equivalent results, one changes a tie and 12 expose gaps. Earlier checks explain [eight changes](#m135--2026-12-28--rechecking-the-first-183-extraction-survivors), [one visit counter](#m135--2026-12-28--soil-over-a-buried-ceiling), [two height checks](#m135--2026-12-28--height-suggestions-at-the-world-limits), [six selection changes and the tie](#m135--2026-12-28--faces-spires-and-short-roofs) and [four terrain and tool changes](#m135--2026-12-28--the-remaining-14-extraction-changes).
- **Model baking is the weakest part at 46.9%.** This group has no threshold. It measures only `cargo test`. The [browser checks](../verification.md#browser-regression-checks) that draw the models run separately. The same 359 changes passed as in the [first run](#m135--2026-12-28--model-baking-on-97c414f). Of these, 153 affected decorations, 59 affected inventory icons and 147 affected special models.
- The eight measurements and the score job passed in 205 minutes. The reviewer compared each of the eight count files with its job log. The counts agreed. A search of all nine logs and eight artifacts found no local home path, email address, token or private world name.

The current [height, terrain and selection rules](../specifications/extraction.md) handle the cases below. The Rust suite missed 12 deliberate changes to those rules. The examples describe what those changes could break. The [regression tests](#m135--2026-12-29--regression-tests-for-the-12-extraction-changes) below detect all 12 changes.

| Changed rule | Missed | What could go wrong |
| --- | ---: | --- |
| [`Level::follow`](../../crates/extraction/src/terrain/heights.rs), change `<` to `<=` or replace `+` with `-` in the bound | 2 | From column 56 of an 8 by 8 footprint, either guard allows a step to 64. That tries to read a second word from a one-word map. |
| [`Survey::finish`](../../crates/extraction/src/terrain/heights.rs), seed one level below grade | 1 | If a distant build raises Top, a buried brick can start the descent by itself and lower Bottom. |
| [`Ground::support`](../../crates/extraction/src/terrain/structure.rs), change either multiplication by the layer size to addition or division | 4 | Take a two-block stone pier on two clay layers under a one-block deck. The deck check or the descent can read clay and miss the pier. |
| `Ground::support`, replace `start - 1` with `start + 1` or `start / 1` | 2 | With water beside the upper clay layer, checking the rock above or at the current position can include the clay in the pier. |
| `Ground::support`, add the bottom level to the height | 1 | A one-block pier and its deck can pass the three-block minimum. |
| [`select`](../../crates/extraction/src/tools/part.rs), change `!=` to `==` | 1 | Pick the middle of a long edge of a 3 by 7 plank terrace with two steps and Down off. The seed always matches, so all 21 planks can replace the seven on the edge. |
| [`cap`](../../crates/extraction/src/tools/part/roof.rs), change `<=` to `>` | 1 | Pick the second plank on a long edge of a 17 by 3 top with four rings. Following the lower rings shifts the center by two. The crown falls from 51 to 45 of 187 tiles, below a quarter, so the slope wins. |

### M13.5 / 2026-12-29 / Regression tests for the 12 extraction changes

Four new tests and two more shapes in an existing test cover the 12 gaps above. On macOS, all five tests passed against the extraction code from `856a8b4`. A local script applied each change at its recorded line and column in a separate copy. It rebuilt with overflow checks, ran the affected test and restored the source before the next change. **All 12 changes failed a test.** The hosted score above still counts all 34 original misses.

- The [height tests](../../crates/extraction/tests/heights.rs) put the basement at both ends of an 8 by 8 footprint. One change caused subtraction to overflow and another read past the last word. Seeding below grade let a buried wall lower Bottom from 0 to -2 without a connection to the surface.
- The [pier test](../../crates/extraction/tests/terrain/piers.rs) varies the water depth and the height of the pier over clay. Four changes lost a two-block pier, two kept the clay beneath it and one kept a one-block pier under a single layer of decking. The [terrain rules](../specifications/extraction.md) now give the three-block minimum for the pier and deck together.
- The [terrace tests](../../crates/extraction/tests/parts/platforms.rs) check every selected position. With Down off, one change selected a plank outside the seven along the edge. The other included part of the slope when all 51 tiles of a 17 by 3 top should stay together. The test also checks the rotated shape.
- All 154 extraction tests passed on macOS with `cargo test --locked --offline -p extraction`. Formatting and Clippy passed.

### M13.5 / 2026-12-28 / Model baking on `97c414f`

- Both [hosted jobs](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999) finished. Part 0 caught 121 of 333 viable changes (36.3%) and part 1 caught 196 of 343 (57.1%). In all, 317 of 676 failed a test (46.9%), 359 passed and 63 more failed to compile. None timed out.
- This measurement has no target and counts only `cargo test`. The [browser checks](../verification.md#browser-regression-checks) that draw these models run separately. In part 0, 153 misses affected decorations and 59 affected inventory icons. Part 1 included changes to chest, head and statue parts. The [rendering specification](../specifications/rendering.md) and M09 screenshots give no independent corner measurements for those examples. Using the renderer's own coordinates as expected values could preserve a misplaced part.

### M13.5 / 2026-12-28 / Blueprint at the world border

- The [first hosted run](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999) completed the blueprint job on `97c414f`. Of 450 changes, 420 failed a test, one timed out, 13 passed and 16 failed to compile. That gives 421 of 434 viable changes (97.0%), or 420 of 433 (97.0%) with the timeout left out. Test failures alone accounted for 96.8% of all viable changes.
- A huge crop spanning both borders can fail a size check even if a border check is broken. The [bounds test](../../crates/blueprint/src/bounds.rs) now checks single cells at the inclusive limits on each axis and one block beyond. The only section of each valid cell must be that cell.
- On `6af1570` with these examples, the single bounds test caught the three surviving validation changes and the change to `Bounds::section` that had timed out. Requiring both borders to be crossed admitted a cell beyond the negative limit. Changing `>` to `==` or `>=` rejected a cell at the positive limit. Dividing a section coordinate by 16 instead of multiplying it reversed the bounds of a distant cell. All 29 blueprint tests and native Clippy passed on macOS.

The other ten changes still count as missed. The three [encoder](../../crates/blueprint/src/volume.rs) changes affect spare capacity and can affect allocation cost. None changes the bytes saved. Here `n` is the number of palette indices stored in a section.

| Change | Why the result stays the same |
| --- | --- |
| OR to XOR in [selection](../../crates/blueprint/src/selection.rs) at `MANUAL`, `apply_suggestions`, `included`, both joins in `set_suggestion` and the join in `set_override` | Each pair of masks is disjoint. Class uses bits 0 and 1, outside uses bit 2 and the manual decisions use bits 3 and 4. Each of the six joins gives the same byte. |
| Delete the `[0]` case in `Volume::expand` | The general uniform case writes zeros to a slice already filled with zeros. Each row is visited once. |
| Reserve `4n` bytes per section in `Volume::encode` | A uniform section still requests four bytes. Larger sections overestimate. At 64 million indices the hint requests at most 256 million bytes. |
| Reserve `4 + n` bytes per section | A uniform section requests one extra byte. With more than two indices the buffer can grow during the same two-byte writes. |
| Reserve `2 + 2 / n` bytes per section | Validation requires at least one index per section. The division is defined and the buffer can grow as needed. |

### M13.5 / 2026-12-28 / Stone under a separate room

- A [height test](../../crates/extraction/tests/heights.rs) failed on a synthetic basement with a disconnected room. A single stone under that room made Bottom one block too low. The height scan counted stone supports across the entire level.
- The [scan](../../crates/extraction/src/terrain/heights.rs) now records support by column and checks the lowest connected part of the basement. Stone under either end of the wall extends the suggested crop by one layer. Stone under the other room leaves it unchanged.
- The regression failed before the fix and passed afterward. On `b7efaa2` all 214 regular workspace tests and Clippy for extraction passed. The clean macOS report covered 8,572 of 9,191 production lines (93.27%). Heights and Buildings passed. The three private building checks kept their original height suggestions. The partial extraction run on `7fa9230` stopped before reaching `heights.rs`. Only a later measurement covers the fix.

### M13.6 / 2026-12-28 / Push times and browser inventory

- On `ad42d65`, Rust took 162 s and the browser job took 203 s. The release build took 77 s and the ten browser scripts took 83 s. On `c2d8077` the jobs took 171 s and 185 s, with 65 s for the build and 75 s for the scripts. Both pushes finished within ten minutes.
- Compared the [commands and inventory](../verification.md#browser-regression-checks) with the browser files and the workflow. Of 69 JavaScript files, 65 run a test. Four provide helpers. The review runner had counted two helpers that exit successfully without running a test. It now excludes all four and treats an empty log as a failure.
- The review of `b7efaa2` ran 64 scripts. Java World needs a release and a client file and runs separately. Running Performance alongside other scripts checks only that the flow completes.
- On `2c66f69`, all 64 scripts passed again. Java World also passed on each of the 19 supported releases with its own client. All 69 files passed `node --check`. The 74 response waits still paired with their actions.
- In a separate quiet run on `9e1f9f0` with the paired waits, Performance checked one controlled model and three combinations of window size and pixel density on a larger model. Each run recorded 140 layer changes. The three runs for each setup gave 420 changes with a median of 33.3 ms. The maximum across all 1,680 changes was 35.4 ms. Mean frame rates ranged from 60.00 to 60.03 FPS. Only the height scan, its regression test and this document changed between that run and `2c66f69`.

### M13.6 / 2026-12-28 / Consecutive runs

- Ran `cargo test --locked --offline --workspace` 20 times on macOS at `2c66f69`, with two build jobs and the default property-test seeds. The checkout stayed clean at the same revision before and after each run.
- Checked all 20 logs by test name and status. Each run passed the same 215 tests across 33 groups and skipped the same five [local client audits](../verification.md#local-java-client-audits). All 4,300 results passed on the first attempt. The series took 155 s.
- On the same revision, the first 17 full browser runs passed all 65 scripts each, or 1,105 passes. On run 18, Harvest failed and the other 64 passed. The series stopped there. Both suites needed 20 new runs on one build.
- The [browser runtime](../../tests/browser/runtime.cjs) reported `browserType.launch: Timeout 180000ms exceeded`. Chrome started and registered with macOS but never opened its debugging pipe. The server and page had yet to start. There was no crash report. In a separate diagnostic check, all 150 starts in groups of six finished within 1.3 s. The cause remains unknown.
- A launch now times out after 30 s. The error names the script and preserves the original error. A local stub simulated a launch timeout, a missing executable, success and a subsequent page timeout. Each made exactly one launch attempt. Only the launch timeout gained a new message.
- As a second check, a process accepted the launch and never opened a debugging connection. Harvest reported its name and the original timeout after 30 s. The process exited after 60 s including cleanup. Confirmed one start and no remaining process. A separate run with Chrome passed. All 69 scripts passed syntax checks. The 74 response waits and page time limits stayed unchanged.

### M13.6 / 2026-12-28 / Rehearsal with the new launch limit

- On a clean `97c414f`, the same workspace command passed 20 times in 204 s on macOS with two build jobs. Checked all logs by name and status. Each ran the same 278 regular tests across 33 groups and skipped the same five client audits. All 5,560 results passed on the first attempt.
- In a separate local check of the nightly workflow, ran all eight property commands with five fresh seeds. All 44 tests passed for each seed. The macOS coverage run counted 8,672 of 9,242 production lines (93.83%) and 1,333 of 1,462 server lines (91.18%).
- The full check passed formatting, both Clippy targets, 64 browser scripts and Java World on each of the 19 releases. Roundtrip and Walkthrough passed. The browser scripts lacked a mixed-material floor, which exposed a Wand regression in a separate check. These checks were a rehearsal for the final [M12](12-mac-app.md) build.

### M13.6 / 2026-12-28 / Rust series and push on `856a8b4`

- Ran `cargo test --offline --locked --workspace` 20 times in a row from a clean Git export on macOS 27.3. The runner used two build jobs and default property seeds. Before the series and after each run it compared all 325 tracked files and their modes with Git. It allowed four generated Tauri schemas alongside those files.
- Checked every log by group, test name and status. Each of the 20 runs passed the same 119 unit tests and 209 integration tests across 36 groups. The same five [local client audits](../verification.md#local-java-client-audits) stayed ignored. All 6,560 results passed on the first attempt. No test was filtered out. The first run took 200.84 s including compilation. The next 19 took 7.52 to 7.92 s each. The full series took 346.6 s.
- The [push checks](https://github.com/firilisinof/bluecrafting/actions/runs/52378293954) finished in 170 s. Rust took 161 s, Mac packaging 120 s and the ten browser scripts with their build 166 s. The nightly job stayed idle. The three jobs uploaded no artifacts.
- The reviewer searched all three job logs and the seven count files from the [first mutation run](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999). No local home path, email address, token or private world name appeared. Each count file held only four numbers.
- Checked all 65 [browser scripts](../verification.md#automated-github-checks) against the inventory and the 74 response waits against their actions. The [browser series](#m136--2026-12-29--browser-series-on-856a8b4) followed on the same build.

### M13.6 / 2026-12-29 / Browser series on `856a8b4`

**Both suites passed 20 times in a row on the same revision.** The 328 regular Rust tests and 65 browser scripts ran in separate series, giving 6,560 Rust passes and 1,300 browser passes. The [earlier series](#m136--2026-12-28--consecutive-runs) that stopped on run 18 contributed no passes to this result.

- Before the series, the 12 private scripts and Java World on 1.21 all passed on the original academy. The import loaded 279 states with no missing models. After an offline restart the volume, selection, 98 item rows and 52 raw rows matched. Those preliminary checks are separate from the 20 runs.
- The reviewer used Chrome 159 on macOS 27.3 and one unchanged server binary. Each run covered the 64 scripts in its plan plus Java World on 1.21. All 20 result files matched the [inventory of 65 scripts](../verification.md#automated-github-checks). Each script passed once per run with a nonempty log. All 1,300 logs, the plans, the result files and the summary matched the archived copies byte for byte. There were no retries, timeouts or hang reports.
- The browser suite took 112 to 129 seconds per run, with a median of 113 seconds and 2,287 seconds in all. Up to four scripts ran at once, so Performance checked that the flow worked under load. Use a quiet machine for speed comparisons.

### M13.5 / 2026-12-28 / Platforms and domes

- A pick on a level 4 by 5 top surrounded by steps selected 32 blocks, only ten of them on top. The old check rejected a dome and then tried slopes. On an 8 by 8 or 12 by 12 top with four rings of steps, different picks could select different faces of the same roof.
- The [Wand](../../crates/extraction/src/tools/part/roof.rs) now centers the [bounded sample](../specifications/extraction.md) on the connected crown. The [platform tests](../../crates/extraction/tests/parts/platforms.rs) cover the quarter threshold, every top position in both orientations, a skylight under leaves, a hole, an L shape, a section cut and the preview limit. The [roof tests](../../crates/extraction/tests/parts/roofs.rs) keep a low gable and an oblong hip roof sloped.
- Compared the sets of selected positions with `2c66f69`. For each width and length from 3 to 12, tried one to four rings with five combinations of solid blocks, slabs, stairs and fill. Checked each top pick against the expected horizontal panel or the complete stepped surface. All 2,000 shapes gave one result per top. For the smaller shapes, also checked every step against the original selection.

| Pick in the centered sample | Unchanged | Wrong selection corrected | Top alone became a dome | Total |
| --- | ---: | ---: | ---: | ---: |
| Step | 33,840 | 0 | 0 | 33,840 |
| Crown at or above a quarter | 85,233 | 14,859 | 0 | 100,092 |
| Crown below a quarter | 8,392 | 2,820 | 1,196 | 12,408 |
| Total | 127,465 | 17,679 | 1,196 | 146,340 |

- The old window centered on the pick classified 100,690 picks as broad by geometry alone. Of those, 95,130 also cover a quarter of the full footprint. The centered window clips the far rim for 1,860 more. In 740 others the adjacent stairs are five quarter blocks below the top, too far to join the sample. The remaining 2,960 looked broad only from the edge and now agree with the dome at the center. The same gap above the stairs puts another 2,362 picks on platforms. Those picks looked narrow by geometry alone.
- Five regression tests failed on the earlier code. With the fix, all 70 extraction tests and Clippy on both targets passed. All 1,245 labeled roof picks, 11 small-building clicks, five academy clicks and 20 steep-dome comparisons kept their original sets.
- Across 2,000 wider profiles up to 257 blocks long, all 150,960 sampled picks agreed within each top at a limit of 10,000. At the default 4,096 limit a 65 by 65 top stops with a warning. A separate set of 16,856 picks moved one skylight, stair, upper slab or different wood through short platforms. Every pick kept the full top.
- The two searches cover at most 33 by 33 and 17 by 17 columns before following the selection. In an optimized native check with a 1,024 by 1,024 flat roof, the median of 100 default-limit picks went from 0.582 to 0.690 ms. This measures the selection alone on a shared Mac.
- An early fix took only the top of a thick wall when the player clicked the side of its top row. On walls two and three blocks thick it took 42 and 63 tiles instead of 147. Only a click from above now triggers the platform check. Three new tests failed on that early version. They cover both sides of the wall, a platform edge and a stair riser.
- Repeated all 146,340 picks from the four sides, from below and without a face. All 878,040 selections and limit flags matched the original.

### M13.5 / 2026-12-28 / Mixed floors on `97c414f`

- A separate check of 73 groups had treated stair and slab rims as full blocks because the fixture omitted the properties. Set stair `half` and slab `type` explicitly. Compared every selected position and limit flag with `2c66f69`. All 1,770 picks matched. Adding inverted stairs and upper slabs gave 2,920 matching picks across 103 groups.
- Checked the block ID and property at every pick in the two larger comparisons. Both already used the [roof helper](../../crates/extraction/tests/parts/roofs.rs). The 146,340 picks included 22,500 lower slabs, 13,536 upright stairs and 6,768 inverted stairs. The 54,252 picks included 12,140 lower slabs, 12,820 upper slabs and 15,796 upright stairs.
- A new comparison covered 38 materials in seven arrangements, including rims, beams, hatches and overhanging leaves. It found a regression. On a 9 by 9 deck with a log rim, all 49 interior picks lost the rim, taking 49 blocks instead of 81. A closed trapdoor in the center of the floor disappeared from the selection on all 80 plank picks. On a 7 by 7 terrace with a rim of upright stairs and four descending rings, all four corners of the inner 5 by 5 square took 225 blocks instead of 49.
- Of 25,080 top picks, 24,658 previously stayed on the level surface. Of those, 11,820 changed, including cases with leaves directly above the floor. All 150,480 side, underside and unspecified picks kept the original sets and limit flags. See the [correction and comparison](#m135--2026-12-28--keeping-level-selections).

### M13.5 / 2026-12-28 / Extraction boundaries

- Added 43 tests after the platform fix. All 113 extraction tests passed on macOS, as did native Clippy. The changes in the source files are inside test modules.
- The [outline](../../crates/extraction/tests/polygon.rs) accepts 256 distinct corners. Another corner or contact with a nonadjacent edge fails. A free frame follows its anchor column. The 257th small edit evicts just the oldest operation. Undo and redo retain the other 256.
- Checked the [height estimate](../../crates/extraction/tests/heights.rs) on either side of the lower fifth, over negative tile seams, along steps in all four directions and across row ends. [Wand and brush checks](../../crates/extraction/tests/tools.rs) compare packed preview words, individual decoration keys and material filters. [Part checks](../../crates/extraction/tests/parts.rs) cover edge and corner contacts, directional growth, shrinking and overlapping previews at the limit.
- The [terrain tests](../../crates/extraction/tests/terrain) distinguish a path from a planting strip, a deck from a hillside, a pier from open ground and clipped leaves from furnishings. Water and lava cases vary bank contacts, walls, sheet length and the outline. The lower pool must be at least half covered. On a 4,096-chunk crop, progress covers every value from 0% to 100%. The detector also checks for Skip while following large groups of connected blocks.
- Stopped the local extraction measurement on `7fa9230` to free the shared Mac for the newer build. Checked the first 831 results against all 1,850 proposed changes. Tests failed for 604, timed out for 38 and passed for 183. Six changes did not compile. Some test processes approached the 20 s limit under load. One build paused during a separate performance check. The remaining 1,019 changes have no result. This partial run supplies no score toward the 80% target.

### M13.5 / 2026-12-28 / Rechecking the first 183 extraction survivors

Replayed the 183 changes that passed all the tests in the [partial run](#m135--2026-12-28--extraction-boundaries) on `7fa9230`. Every source span and replacement matched. The table shows the replay on `7425430`, identical to `4f788ba` on main. This selection supplies no crate score.

| Source | Replayed | Failed a test | Interrupted | Passed all tests |
| --- | ---: | ---: | ---: | ---: |
| [`history.rs`](../../crates/extraction/src/history.rs) | 3 | 2 | 0 | 1 |
| [`polygon.rs`](../../crates/extraction/src/polygon.rs) | 7 | 5 | 0 | 2 |
| [`terrain.rs`](../../crates/extraction/src/terrain.rs) | 84 | 76 | 0 | 8 |
| [`terrain/components.rs`](../../crates/extraction/src/terrain/components.rs) | 82 | 72 | 1 | 9 |
| [`tools/mod.rs`](../../crates/extraction/src/tools/mod.rs) | 7 | 7 | 0 | 0 |
| Total | 183 | 162 | 1 | 20 |

- A performance check paused the worker while it was testing `==` to `!=` in `Ground::fluids` at line 84. Discarded the timeout and repeated that change on `8f89d76` with identical Rust sources and tests. Both existing progress tests failed at 82% because the detector polled on almost every cell. The tests finished in 2.6 seconds.
- The [stone facing tests](../../crates/extraction/tests/terrain/gardens.rs) check whether a second layer or a third stone continues a wall. Two adjacent stones alone can still be part of a hillside. At ground level beside a wall, replacing the third layer down with soil breaks the continuous rock bed.
- [Progress and cancellation](../../crates/extraction/tests/terrain/progress.rs) check a single cell of water or lava and a square of 4,096 chunks. Even a one-cell pool allows Skip during the fluid pass. The full scan must show each percentage with fewer callbacks than rows. The [server](../../apps/server/src/worlds/crops/terrain.rs) locks the crop on each callback.
- [Loose stone](../../crates/extraction/tests/terrain/fragments.rs) at the crop edge stays when floating or when there are only 63 placed blocks. At 64 placed blocks the detector removes the pair touching both the bottom and the edge. A walkway beside masonry stays uncertain on the bottom slice and becomes construction one block up.
- On `4c2df68` with the new tests, 12 of the 20 survivors failed a test. Six were in `terrain.rs` and six in `terrain/components.rs`. All 128 extraction tests and native Clippy passed on macOS.

All eight equivalent changes still count as missed.

| Change | Why the result stays the same |
| --- | --- |
| `History::record` checks the budget at one edit (`>` to `>=`) | Recording clears Redo. At eight bytes per group of 16 keys, 64 million blocks plus 65,536 decorations need at most 32,032,768 bytes. One edit fits both limits of 256 steps and 33,554,432 bytes. |
| Either `<` in the orientation test in `cross` becomes `<=` | When the other product is strictly negative, a collinear endpoint is on the other segment. The endpoint checks already accept it. Checked each change separately against a parametric intersection test for all 360,000 ordered pairs of nonzero segments on a 5 by 5 grid. Changing both at once would give 512 false intersections. |
| `Ground::bridge` multiplies by one at the start of a span instead of adding one | The first cell is already inside the outline, at this height and away from a wall. The loop checks it again and advances. Both endpoints stay the same. |
| The `k.natural()` guard in `detect` always matches | Outside, air and placed blocks have already been handled. Other cells above the ground return Uncertain immediately. Stone relabeled as an upright or support inside the ground reaches the protected fallback, also Uncertain. |
| Count visits down in `anchor_ground`, `fragments` or `attached_stone` (`+=` to `-=`) | The signed counters are used only to poll on multiples of 32,768. A number and its negative reach those together. Each walk visits at most 64 million cells, well within the signed range. |

### M13.5 / 2026-12-28 / Soil over a buried ceiling

- The [soil test](../../crates/extraction/tests/terrain/continuity.rs) now places the bank on either side of the same two rows of bricks. At the far edge, the [terrain rule](../specifications/extraction.md#terrain-detection) excludes the first two layers of earth. The bricks stay Construction and the third layer stays Uncertain.
- On `f1d3678`, changing OR to AND between `mass` and `overburden` in the [queue](../../crates/extraction/src/terrain/continuity.rs) passed all the old tests. With the bank on the right, the scan reaches the far edge first. Only the queue can return to it. The change left the first layer Uncertain and failed the new case. All 135 extraction tests and native Clippy passed without the change.
- Counting visits down in `Ground::connect` also survived the interrupted job and counts as missed. Each cell joins the queue at most once in a pass. Even at the crop limit of 64 million cells, the signed counter fits in either direction and reaches multiples of 32,768 on the same visits.

### M13.5 / 2026-12-28 / Extraction jobs on `97c414f`

Three parts of the [first hosted run](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999) finished. Their 1,249 test failures and 35 timeouts account for 1,284 of 1,378 viable changes (93.2%). Without timeouts, 1,249 of 1,343 failed a test (93.0%). [Part 2 stopped early](#m135--2026-12-28--scheduled-measurements), so these figures give no score for the crate.

| Part | Proposed | Failed a test | Timed out | Passed | Failed to compile |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 469 | 448 | 7 | 11 | 3 |
| 1 | 469 | 426 | 21 | 19 | 3 |
| 3 | 466 | 375 | 7 | 64 | 20 |

- Matched the 94 survivors to their original jobs. Twenty are among the [183 already checked](#m135--2026-12-28--rechecking-the-first-183-extraction-survivors). Twelve now fail a test and eight are equivalent. Of the other 74, 60 affected picking a building part, ten involved terrain, three resized a preview and one grouped materials.

### M13.5 / 2026-12-28 / Faces, spires and short roofs

- Replayed all 60 changes in [part selection](../../crates/extraction/src/tools/part.rs) and [roof profiles](../../crates/extraction/src/tools/part/roof.rs) on `9f0c968`. Compared the source lines and replacements after five changes moved in `select` and one moved to `cap`. The [platform test](../../crates/extraction/tests/parts/platforms.rs) already caught the change to `Plane::follow`. The other 59 passed.
- The [face tests](../../crates/extraction/tests/parts/faces.rs) distinguish a six-brick panel from an eight-brick ledge at the same corner. They check a beam with a side branch, a low return wall and a row of open or closed trapdoors. The [spire limits](../specifications/extraction.md#selection-tools) include the posts. At 17 layers and five blocks wide the selection reaches the base. At 18 layers or six blocks wide it follows the shaft's exposed face instead.
- The [roof tests](../../crates/extraction/tests/parts/roofs.rs) separate a single step from a slope. They swap upper and lower slabs, check a steep edge from below and move a ceiling out of the active section. A stair at the crown can leave one side only three quarters of a block lower. In that case the selection must leave the opposite slope alone.
- During a preliminary check a benchmark paused the worker for 57 seconds. Only the change from `<` to `<=` at line 199 of `Plane::score` overlapped the pause. Discarded the timeout and repeated that change alone. Two roof assertions failed in under two seconds.
- Repeated all 60 on `58fe09d` with the new cases. Verified a failing test in each of 53 logs, including 52 changes that had passed on `9f0c968`. No change timed out. All 145 extraction tests and native Clippy passed without the changes.

Six equivalent changes and one tie still count as missed.

| Change | Why it still passes |
| --- | --- |
| `v > 0` to `v >= 0` in `allowed` | Zero has already passed the first part of the OR. |
| Either addition to subtraction in `along` | Each axis has one nonzero entry. Reversing its sign preserves parity for the half step. The dome checks both signs, so only their order can change. |
| Subtract the bias in `Pitch::level` | The difference is twice the bias. Both uses take the remainder modulo two. |
| Divide by the direction in `Pitch::step` | Dividing by 1 or −1 gives the same result as multiplying. |
| Divide the highest tile by the lowest in `level_square` | Roof heights are 2, 3 or 4 quarters. Integer division exceeds one only for 4 over 2, the only pair whose difference exceeds one. |
| Add the rise in `Pitch::level` | On five stair rows at heights −1, −1, 0, 1, 1, a center pick took six tiles uphill instead of six downhill. Both slopes have the same score. The specification gives neither direction priority. |

### M13.5 / 2026-12-28 / The remaining 14 extraction changes

- The [terrain tests](../../crates/extraction/tests/terrain/continuity.rs) join a cave arch above a gap, follow two layers of earth over a basement in the first column and keep the bank beside a pool from claiming a lily pad or overhanging leaves. A leaf resting on the ground gets the same clearance around a building as a trunk.
- The [Grow test](../../crates/extraction/tests/tools.rs) uses a free item frame with the first key after the block cells. Mistaking that key for a block would let Grow reach an unrelated brick in the top corner. This exercises the library directly. The [editor](../../apps/web/src/scene/edit/controls.rs) offers Grow and Shrink only for Wand picks, which exclude decorations.
- All 14 changes passed on `9f0c968`. With these cases on `3988b62`, nine terrain changes and one change to Grow failed a test. None timed out. All 150 extraction tests and native Clippy passed without the changes.

The four equivalent changes below still count as missed.

| Change | Why it still passes |
| --- | --- |
| Multiply by the plane size in the depth check in `overburden` | A qualifying ceiling one or two blocks below already interrupts the column of natural ground. Both the real height and the product are above that depth. Each factor is at most 64 million, so the product fits on the [64-bit server](../../apps/server/src/worlds/crops/terrain.rs). |
| Always try to strip `_pane` in `family` | Across all 19 supported client releases, the only pane IDs were `glass_pane` and 16 stained glass colors. Both groups already map to glass of the same color. Other IDs lose no suffix and other namespaces return earlier. |
| Include the first decoration key in `shrink` | Its computed position is one block above the crop. No axis can have a selected block on both sides, so it never enters the result. |
| Subtract the step in `shrink` | This swaps the two neighbors. A mismatch still removes the block. When the neighbors agree, either gives the same answer. |

Of the 94 survivors from the three completed jobs, 75 now fail a test, 18 are equivalent on supported inputs and one changes a tie. These replays give no final score.

### M13.5 / 2026-12-28 / Trees, caves and paving

- Tried nine changes to [block classification](../../crates/extraction/src/terrain/kind.rs) from the interrupted extraction job. On `5da4669` (the same tree as `8750189`), two failed existing tests and seven passed. These local checks supply no score for the interrupted job.
- The [new cases](../../crates/extraction/tests/terrain/continuity.rs) keep beams, stripped logs and persistent leaves in the build. A natural creaking heart connects both halves of a pale oak to the ground. A placed heart stays in the build and leaves the upper log uncertain. Diamond ore in deepslate and a bud on the exposed amethyst face follow the cave wall.
- With these tests on `8750189`, all seven remaining changes failed a test. Three changed the natural heart check, three affected horizontal or stripped logs and persistent leaves, and one ignored ore. All 131 extraction tests and native Clippy passed on macOS.
- Of ten further changes to the paving rules, seven failed existing checks on `06153c9`. Extended two tests on that revision. The [path end](../../crates/extraction/tests/terrain/fragments.rs) distinguishes ordinary colored terracotta from glazed decoration. The [planting strip](../../crates/extraction/tests/terrain/gardens.rs) follows the path beside a fence or a low wall. All three survivors failed the extended tests. All 135 extraction tests and native Clippy passed on macOS.
- Five of six changes to the water, ice, leaf and log rules failed existing tests on `23f2dab`. Dropping the ice rule left ice in the crop but marked it as construction. The [clipped leaves test](../../crates/extraction/tests/terrain/fragments.rs) now checks the neighbor on every face. A campfire shows construction. An isolated log, water, lava, ice, packed ice or brittle ice stays available for review. The sixth change failed the new assertion. Native Clippy and all 135 extraction tests passed on macOS. The wider check passed 275 tests with `cargo test --locked --offline --workspace --exclude bluecrafting-server`. The sandbox denied the server's request to open a local listening socket, so that check cannot count toward the full series.
- On `3d53bfb`, two isolated runs of the same test with blue ice and frosted ice failed. Both counted as construction. After [the classifier fix](10-selection.md#m103-follow-up--2026-12-28--ice-near-clipped-leaves) on `e262f3d`, the ice and both leaves stayed available for review on all six faces for each type. All 135 extraction tests and native Clippy passed on macOS.

### M13.5 / 2026-12-28 / Rock below floors and bridge decks

- Checked 24 [wall, floor and pier changes](../../crates/extraction/src/terrain/structure.rs) from the interrupted extraction job. On `1db2a76`, 19 failed a test, one failed to compile and four passed. The extraction and blueprint sources and tests were identical on `7c14e0e` before adding the new cases.
- The [floor test](../../crates/extraction/tests/terrain/gardens.rs) breaks the corner of a 2 × 2 brick floor, exposes the rock on one side and replaces a neighboring stone with soil, one change at a time. Each keeps the stone at the corner available for review. A complete floor with rock continuing into the hillside leaves that stone in the terrain.
- The [pier tests](../../crates/extraction/tests/terrain/piers.rs) check a break through the deck and a break immediately below it. A two-block pier under a single layer of stone stays in the build when the crop stops above the riverbed. Filling both openings with stone removes the evidence of a bridge.
- On `7c14e0e` with these tests, both changes to `under_floor` and one each to `opening` and `support` failed a test. All 134 extraction tests and native Clippy passed on macOS. This sample supplies no crate score.

### M13.5 / 2026-12-28 / Height suggestions at the world limits

- Compared the 13 [height tests](../../crates/extraction/tests/heights.rs) on `ef5da07` with three added cases in an isolated check of [the scan](../../crates/extraction/src/terrain/heights.rs). Of 14 selected changes, two failed to compile, six failed existing checks and four failed only the added ones. This sample supplies no crate score.
- A wall can end exactly at the world floor or start at the ceiling. Changing either of the two strict bounds in the descent to include one more level caused an overflow or an invalid index. Treating a sculk sensor as masonry connected a wall to an unrelated room. Checking for a stone footing at grade lowered Bottom without a basement. A separate edit forcing a read of every tile read four tiles instead of the three touched by the triangle.
- Two changes survived. Skipping the special case for amethyst buds still maps all three Java bud sizes to `Other` through [`Kind::Cover`](../../crates/extraction/src/terrain/kind.rs). Changing the footing check from `bottom > first` to `bottom >= first` adds a check on the lowest occupied level. A footing there would need rock one level lower, contradicting the choice of `first`. Both changes count as missed.
- All 124 extraction tests and native Clippy passed on macOS.

### M13.5 / 2026-12-28 / Visit a column only once

- The [height scan](../../crates/extraction/src/terrain/heights.rs) clears a column before it joins the queue. Leaving that bit set lets the same column join again without limit. Moved the existing check and clear into `take`. The unit test takes each of 130 columns twice. Only the four marked columns can succeed, each on its first visit.
- Ran only that unit test against all nine proposed changes to `take`. Both constant return values and all seven changes to the bit operation failed the test before the traversal ran. No test timed out.
- All 134 extraction tests passed on `993a85f` and again with the change, with identical test names. Native Clippy passed. In an isolated comparison of the two walks, tried every pair of occupied column sets on adjacent levels for 1 × 6, 6 × 1, 2 × 3, 3 × 2 and 3 × 3 footprints. All 278,528 cases gave the same visit order and remaining bits. The visited sets also matched a separate check that repeatedly added columns touching the set by a side or directly below.
- Compiled both walks in isolation with `rustc -O` on Apple silicon. The assembly instructions were identical. Only a source line number in the data changed.
- The [private building checks](../../tests/browser/buildings.cjs) printed the same seven lines on the release servers at `993a85f` and `83d0257`. Alternated 60 height requests per build for the largest outline. All 120 returned the same 257 layers. Median time was 126.1 ms before (125.0 to 127.4 ms) and 125.9 ms after (124.9 to 128.5 ms).

### M13.5 / 2026-12-28 / Repeated visits in flood fill and selection

- The [flood fill test](../../crates/extraction/src/terrain/components.rs) visits four cells out of order across three 64-bit words. It checks every cell twice more. A cell can enter the queue only on the first visit. The [selection test](../../crates/extraction/src/history.rs) checks duplicate insertions, the count, membership of all 66 positions and the order of the 13 selected keys.
- Ran just these two unit tests against all 11 changes to `Seen::first` and all 10 to `Targets::contains` on `83d0257` with these test edits. All 21 changes failed a test. Three of the first group and four of the second had timed out in the [partial run](#m135--2026-12-28--extraction-boundaries). No traversal was needed to catch them. All 135 extraction tests and native Clippy passed on macOS.

### M13.5 / 2026-12-28 / Model packet size

- The [encoder and decoder](../../crates/blueprint/src/models.rs) now use the same checked byte count. One face stores six groups of four 32-bit floats, or 96 bytes. The existing limit of 500,000 faces allows 48,000,000 bytes. A 1,024 by 4,096 atlas at four bytes per pixel adds 16,777,216. The largest valid body is 64,777,216 bytes. The header has its own limit. Blocks in a crop can share a face template.
- Replacing the sum in the old reservation with a product could request 196,608,000,000 bytes for the maximum face count and just one row of pixels. Calculated that case without requesting the allocation. The new tests check the size and both arithmetic overflow paths before any body allocation.
- The [transfer test](../../crates/blueprint/tests/validation.rs) reopened a crop of 64 million blocks across 4,096 chunks with the full face and atlas budgets at once. The last face and pixel survived. One extra byte failed before reservation with “Too much model detail. Choose a smaller crop.” This exercises both packet readers without drawing the crop.
- All 29 blueprint tests passed on macOS, along with native and WebAssembly Clippy.

### M13.5 / 2026-12-28 / Material counts and recipes

- The [first hosted run](https://github.com/firilisinof/bluecrafting/actions/runs/52336865999) on `97c414f` completed all 376 materials changes. Of these, 363 failed a test, one timed out, two passed and ten failed to compile. That gives 364/366 (99.5%) including the timeout and 363/365 (99.5%) without it. The timeout changed `index += 1` to `index *= 1` in [the recipe graph](../../crates/materials/src/recipe/graph.rs), leaving the traversal on the first member of a nonempty group.
- On `1a2c76c`, replayed 36 of the 93 changes that passed the original materials tests. Verified a failing test in each of 34 logs. Seven affected counts, sorting or warnings, four affected item mapping, eight affected multipart blocks and 15 affected recipe choices or parsing. This sample gives no score for the crate.
- The same two changes passed in both runs and count as missed. In [`Hits::record`](../../crates/materials/src/lib.rs), changing `<` to `<=` only adds ties. The ordering includes the key itself, so a tie writes back the same key. Both paths add the same quantity.
- In [`List::block`](../../crates/materials/src/mapping.rs), always taking the last wall alias branch changes only the path for IDs without `_wall_`. Replacing an absent substring leaves the item ID unchanged.

### M13.5 / 2026-12-28 / Canceling a material count

- In the [placement tests](../../crates/materials/tests/placements.rs), one and 16 uniform sections give 256 and 4,096 stone blocks. The longer scan checks for cancellation more often. Replacing the row increment with multiplication would check every row, exceeding the bound. Canceling on the second check returns the original error without a partial list.
- All 42 regular materials tests and native Clippy passed. Two local Java audits stayed ignored.

### M13.5 / 2026-12-28 / Eaves on stepped roofs

- At a hip roof corner, three stairs and one full tile passed the level-square check. Moving the sample turned a slope of 66 tiles into a dome of 165. The [regression test](../../crates/extraction/tests/parts/roofs.rs) checks every position selected from all four corners and both end eaves. It failed on `8f1cf4e`. When the picked tile lies below the crown, the Wand now uses the original 17 by 17 sample centered on the click.
- Compared 54,252 picks across gables, hip roofs and domes with `2c66f69`. All 19,008 eave picks and 28,200 interior slope picks kept their original selection. Of the 1,765 changes, 1,149 were on crowns and 616 on adjacent treads. The follow-up restored just the 128 eave corners that had changed.
- Repeated all 146,340 picks in the [platform table](#m135--2026-12-28--platforms-and-domes). The counts and selected sets held. All 896 wide-roof checks, 114 extraction tests and both Clippy targets passed.
- On `0734116` the 878,040 side, underside and unspecified picks still matched, including the preview limits. All 273 regular workspace tests passed with five ignored. The clean macOS report covered 8,654 of 9,242 production lines (93.64%), including 1,333 of 1,462 server lines (91.18%).
- Checked the proposed changes again with the new packet and roof code. The eight jobs cover each of the 3,438 names once. The lists contain 450 for blueprint, 376 for materials, 1,873 for extraction and 739 for model baking.

### M13.5 / 2026-12-28 / Planting, special recipes and damaged input

- The [detector](../../crates/extraction/tests/terrain/continuity.rs) follows a sapling or tulip rooted in soil and keeps its potted counterpart. A [height check](../../crates/extraction/tests/heights.rs) on a tree includes the leaves at the top and keeps the soil at the bottom.
- Loaded the two [special recipes with fixed costs](../specifications/materials.md) separately, without a client archive. One decorated pot needs four bricks. One blue shulker box needs one box and one blue dye. Each [test case](../../crates/materials/src/recipe/read/tests.rs) leaves the missing recipe unknown.
- Checked warnings for missing or invalid directions on a piston and bed, out-of-range quantities, invalid liquid levels and a foreign block ID. Two [damaged frames](../../crates/materials/tests/placements.rs) still cost two frames and give a grouped warning for unreadable contents. A two-block [crop section](../../crates/blueprint/tests/validation.rs) rejects both zero and three indices even when all declared bytes are present.
- On macOS all 190 regular tests in the three crates passed, with two Java client audits ignored. Native Clippy passed for all three.

### M13.5 / 2026-12-28 / Browser checks on stepped platforms

- On a 4 by 6 top, five of seven clicks took 24 blocks but missed 18 on top and took 18 from the steps. The [browser test](../../tests/browser/wand.cjs) now clicks a corner, checks the preview, applies the change, compares every position and checks both positions and material counts after Undo. It failed before the correction with both the local Java client and the generated client. Both now pass.
- In Chrome 159 on Apple silicon, repeated seven clicks on each of eight platforms, from 3 by 7 to 12 by 12. Exact matches went from 23 of 56 to 56 of 56. Applied and undid each selection. On walls one, two and three blocks thick, all 12 clicks still took the 147 blocks on the chosen side. On the stepped hip roof all ten eave clicks again took 66 or 42 blocks, including the corner that briefly took all 165.
- In a native comparison, all 1,208,928 side, underside and unspecified-face picks kept the original positions and limit flags. That includes 878,040 checks on the platforms, 325,512 on gables, hip roofs and domes and 5,376 on wide surfaces at four limits. On top faces the 896 wide checks went from 462 errors to zero. The [M10 roof and academy checks](10-selection.md#m104--2026-12-28--slabs-steep-roofs-domes-and-wall-details) still passed.
- Repeated the Wand, Parts, Refine, Buildings and Harvest checks with local inputs. A saved cliff edit and its material list matched after a restart without the source files. The ten checks used on GitHub also passed locally. A clean coverage run measured 93.8% overall and 91.2% on the server. The [desktop fixes](11-interface.md#m113--2026-12-28--camera-keys-during-detection) and this test are ready for a fresh series on a single revision. The next product task is [M12.1](12-mac-app.md#tasks).

### M13.5 / 2026-12-28 / Keeping level selections

The platform fix on `97c414f` could treat a deck like a roof. A click on a plank skipped flush log beams and closed hatches. The earlier [platform table](#m135--2026-12-28--platforms-and-domes) records that intermediate version. The [Wand](../../crates/extraction/src/tools/part.rs) now checks the original result first. It only reconsiders a slope or dome picked from above when the result crosses heights. A corrected platform uses the ordinary exposed panel.

Compared positions, counts and limit flags with `24a785d`. All 33,840 picks on steps matched.

Every originally level selection stayed identical. The last three columns partition all picks. The last column counts changed results that still span multiple heights.

| Top picks | Picks | Originally level | Unchanged | Became level | Changed across heights |
| --- | ---: | ---: | ---: | ---: | ---: |
| Platforms and domes, including steps | 146,340 | 89,237 | 128,661 | 14,859 | 2,820 |
| Gables, hip roofs and domes | 54,252 | 2,611 | 52,487 | 1,509 | 256 |
| Wide roofs at four limits | 896 | 434 | 434 | 462 | 0 |
| Longer profiles up to 257 blocks | 150,960 | 129,428 | 129,500 | 21,244 | 216 |
| Seven arrangements of 38 materials | 25,080 | 24,658 | 24,828 | 240 | 12 |
| Random mixed decks and terraces | 107,656 | 94,406 | 101,401 | 5,423 | 832 |

- All 100,092 picks on broad crowns in the first set and 150,624 in the longer set took the full top. All 16,856 inlay checks passed. On crowns below a quarter we deliberately kept the old 1,196 level picks in the first set. That leaves 112 of 2,000 shapes where a different click can take the dome. For example, four of 49 clicks on a 7 by 7 crown with four rings take the top. The other 45 take the dome. The [test](../../crates/extraction/tests/parts/platforms.rs) checks those exact positions. A covered skylight stays out of an exposed deck unless picked directly. Seven level picks already excluded it.
- Repeated all 36 deck examples and 103 groups of pillar, wall, stair, slab and platform checks with actual properties. All 103 deck picks and 2,920 other picks matched. In the seven arrangements above, 182 picks still left the level surface, all of which did so before. Separate comparisons matched all 1,208,928 side, underside and unspecified picks on roofs and 150,480 on mixed decks.
- Generated 1,200 more decks, with seed `0x202612280182`, sides from 3 to 14 and all 38 accent types. Tried random inlays, rims, grids, holes, leaves and up to four step rings. The total includes 18,318 picks with one direction off and a limit between 1 and 256.
- Also tested two crops at the 64 million block limit, with and without log beams. All 200 picks on a 992 by 992 platform stopped at 4,096 positions with the limit flag and stayed on top. At the plain edge 25 of 50 picks changed. The median for that group went from 0.878 to 1.758 ms, with a maximum of 2.267 ms. Other medians stayed below 0.6 ms. These are native selection times on a shared Mac.
- An independent set of 4,096 decks with sides from 3 to 19 and up to four rings used seed `0x5ca1ab1e34120bba`. Of 63,439 top picks, all 54,999 originally level picks stayed identical on `1054b7a`. On `97c414f`, 22,810 of those had changed. Of 6,574 step picks, all 1,710 originally level picks also stayed identical on `1054b7a`.
- The [browser test](../../tests/browser/wand.cjs) failed with 21 of 81 blocks selected. Clicking the planks, beam or frame now picks the same 81 blocks. Compared every position after Apply and restored the original crop and totals with Undo. In Chrome 159 the rim, beam, hatch, grid and slab examples went from 10 of 20 exact picks to 20 of 20. The 56 platform, 12 wall and ten eave picks passed again. The 1,245 labeled roof checks, 11 small-building picks and five academy picks still matched.
- All 282 regular Rust tests, formatting and both Clippy targets passed. Seven affected browser scripts and the ten checks used on GitHub passed locally. Next, recheck the complete browser suite and request the follow-up review before [M12.1](12-mac-app.md#tasks).

### M13.7 / 2026-12-28 / Offline draft rehearsal

- Ran [the Mac packager](../../scripts/package-mac.sh) on a clean export of `856a8b4` with Rust 1.99.0, `wasm-bindgen` 0.2.131 and the locked dependencies offline. Stopped the first build when the Rust series started and used a fresh export after it finished. With two jobs the web build took 108 s and the native build 189 s. Clippy, one window test, two [bundle checks](../../tests/test_bundle.py) and five [archive checks](../../tests/test_package.py) passed.
- Ran the staging step of the [draft workflow](../../.github/workflows/release.yml) locally. The ZIP and SHA-256 file agreed. All entries matched [the packager's file list](../../scripts/package_mac.py) and the original bundle byte for byte. The arm64 executable kept its permissions after extraction. The standard library notice and four license texts matched the installed toolchain. No local home, worktree or runner path appeared.
- Repeating the package step on the same bundle gave the same ZIP and checksum. The local archive was 7,269,160 bytes. A separate [M12 build](12-mac-app.md) produced 7,269,161 bytes. Removing each required file in turn, changing or removing ten metadata values and introducing two links gave 22 refusals with no output.
- Used a simulated GitHub client and tag references, with no network or credentials. The checks accepted lightweight and annotated tags and rejected a different version, a commit outside main, a moved or missing tag, a simulated Intel build, a damaged ZIP, a checksum naming another file and an existing release. The symlink pointed to the wrong contents, so the checksum alone could reject it. The final check failed on a published release, a different tag, an incomplete response and missing, extra or truncated assets. No tag or release was created in this rehearsal.

### M13.7 / 2026-12-29 / Tag and file checks on macOS

- Ran the [workflow](../../.github/workflows/release.yml) revision step with Bash 3.2.57 in a disposable checkout of a local bare repository. When checkout left the commit under an annotated tag name, the original step recorded the commit. Fetching just that tag now restores the annotation. Both lightweight and annotated tags gave the expected object. A deleted tag, a tag moved to a different commit, a commit outside `main` and a version mismatch stopped the step.
- On the same shell, `set -e` stopped after a failed `test` but continued after a failed `[[ ... ]]`. The original file checks reached the API step with a symlink to either valid file, both files missing or an empty ZIP with a matching digest. The loop now exits explicitly. Of ten cases, only the valid pair passed. The other nine stopped before the API call, including both links and a wrong digest.
- Repeated the simulated draft checks with the real local package. No invalid file reached the simulated client. The [review instructions](../verification.md#review-a-mac-release) require a green push check on the exact commit before tagging. These offline checks used no public tag or release.

## Technical review

On 2026-12-29 the independent reviewer approved M13.1 through M13.6 at `9cdb138` and found the draft workflow ready for an authorized trial. The review covered the production changes, workflows, property tests, browser waits and both scoring scripts. All four targets passed.

- [Checks on `9cdb138`](https://github.com/firilisinof/bluecrafting/actions/runs/52483852510) passed on the first attempt. GitHub reported 248 seconds from the start of the workflow to its final update. The first and last entries across the three job logs were 240 seconds apart. Linux covered 93.9% of 9,817 production lines and 93.1% of 2,025 server lines. A clean offline Mac build covered 94.1% and 93.1% over the same lines. The three jobs uploaded no artifacts.
- The [20 runs](#m136--2026-12-29--browser-series-on-856a8b4) and [mutation scores](#m135--2026-12-29--complete-run-on-856a8b4) apply to `856a8b4`. Application code stayed the same. Four later tests for the 12 selection gaps brought the Mac suite to 332 passing tests. The five client audits run separately.
- The [manual GitHub run](https://github.com/firilisinof/bluecrafting/actions/runs/52485509841) on `9cdb138` passed all four jobs. Its nightly property job ran 44 tests under each of five fresh seeds.
- GitHub started the [first scheduled run](https://github.com/firilisinof/bluecrafting/actions/runs/52518104308) on `b60024e` at 12:13:20 UTC on 2026-12-29, over eight hours after the configured 04:00 UTC start. All four jobs passed on the first attempt. The property job passed all 44 tests under each of five new seeds.

### Follow-up checks

- [Tag and file checks](#m137--2026-12-29--tag-and-file-checks-on-macos) in [`8624db7`](https://github.com/firilisinof/bluecrafting/actions/runs/52486976716) addressed two findings. On macOS Bash 3.2.57 only the valid ZIP and checksum reached the simulated API in ten cases. Replayed 14 cases with a simulated GitHub client. A changed or missing tag, a failed release lookup and an existing release prevented creation. Only a draft with the expected tag, files and sizes passed the final check.
- Kept the archive in one job to avoid uploading it as a public workflow artifact. Only the last step explicitly sets `GH_TOKEN`. The pinned [checkout action](https://github.com/actions/checkout/blob/11d5960a326750d5838078e36cf38b85af677262/action.yml#L12-L24) and [tool installer](https://github.com/taiki-e/install-action/blob/b36b4e6350e00acc48a8ae693c5e5a637a0b4786/action.yml#L13-L57) can receive the job token by default. With `persist-credentials: false`, checkout removes the credentials from the local Git configuration when it finishes. The [release instructions](../verification.md#review-a-mac-release) require owner approval and passing checks on the exact commit before tagging.
- After the [seed and polling changes](#m132-and-m136--2026-12-29--property-seeds-and-server-polling) in `8e942fd`, all eight groups rejected a mistyped, empty, negative or out-of-range seed. Replayed the five seeds from GitHub on the Mac. All 220 tests passed, as did 44 tests at each end of the valid range. All six components kept the same coverage counts, with 9,239 of 9,817 lines covered overall and 1,885 of 2,025 on the server.
- On the same revision, all 332 regular Rust tests, formatting and both Clippy targets passed. The [Nix build](../verification.md#nix-on-apple-silicon) passed offline on Apple silicon. Compared with the Nix app from `856a8b4`, all nine resource and metadata files matched. The executables differed in linker stubs, with the same `__text` section, linked libraries, indirect symbols and minimum macOS 26.0.

### M13.7 / 2026-12-29 / Draft trial

The product owner approved a temporary public tag, an unpublished draft and removal of both. The independent reviewer confirmed that `b60024e` was ready after the [push checks](https://github.com/firilisinof/bluecrafting/actions/runs/52488158603) passed in 203 seconds. The project reviewer then ran the [trial](../verification.md#review-a-mac-release). A mistyped command stopped locally before contacting GitHub. The lightweight tag `v1.1.0` reached GitHub once.

- Both workflows passed on their first run. [Draft Mac release](https://github.com/firilisinof/bluecrafting/actions/runs/52602505102) took 9 minutes 55 seconds. [Checks](https://github.com/firilisinof/bluecrafting/actions/runs/52602505285) took 4 minutes 26 seconds. Neither uploaded a workflow artifact.
- With write access the reviewer saw a draft with exactly two files. Without signing in, the public release list was empty. Requests for the release by tag, the latest release and the ZIP returned HTTP 404.
- The 96-byte checksum file matched the 7,267,781-byte `Bluecrafting-v1.1.0-macOS.zip`. Its SHA-256 was `983ca9e12c9136b59eaabb16503e750ce8b6cf4819e89d7377b81bc2c34dfbb6`. This digest belongs to the trial archive only.
- Independent checks found one app, all ten expected regular files with the right permissions and no links. The executable was arm64, version 1.1.0, minimum macOS 26.0, with an ad hoc signature and no team identifier. [Developer ID signing and notarization](../mac.md#future-distribution-by-the-owner) remain with the owner.
- The native executable and Wasm file differed from the local build. The other eight files matched. The Wasm differences were confined to one generated marker name and the build tool metadata. All 6,190 function bodies and both data segments matched exactly.
- Checks of all 3,158 log lines found no private paths, email addresses, credentials or world names. Four warnings reported that the runner used Node.js 24 for actions targeting Node.js 20. All four named checkout and three also named cache.
- The reviewer deleted the draft by ID and removed the tag, then confirmed the release list was empty with write access. Independent public checks found no trial release, download or tag. Only `v1.0.0` remained, still pointing to `a543666`. The two workflow runs and their logs remain public.
