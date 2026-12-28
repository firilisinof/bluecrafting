# M13 Reliable tests

**Status** In progress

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

There is no baseline yet for bugs caught, flaky tests or check time. Nothing runs automatically on GitHub.

## Tasks

- [ ] **M13.1** Make the measurements repeatable. Add one documented command for coverage and one for deliberate bugs, such as `cargo llvm-cov` and `cargo mutants`. Leave all test code out of the coverage count and record the new baseline next to the old one. Record a baseline for deliberate bugs in `blueprint` and `materials`. Measure `extraction` once the detector and the wand from [M10](10-selection.md) are final.
- [ ] **M13.2** Add property-based tests for the rules that must always hold. Cover coordinates across zero and section seams, selection edits with undo and redo, saving and reopening, outlines, recipe totals, damaged input and the parts of the 3D model that must be redrawn. A failure must print what is needed to repeat it. Keep each failure that was found as a regular test.
- [ ] **M13.3** Check every push on GitHub. Run formatting, Clippy for both targets, the Rust tests, coverage, and the browser tests that work there. Find out early whether the hosted machines can run WebGPU. List each test that stays local because it needs a private world, the official game files or a real GPU, and keep those in the local suite. Run the property tests with new random cases every night.
- [ ] **M13.4** Raise coverage to the target. Start with the server, where crops, saves, worlds and game files are the least covered. Then cover the special models in `crates/minecraft`. Fail the check when coverage falls below the recorded value, and raise that value as coverage improves.
- [ ] **M13.5** Raise the share of deliberate bugs caught to the target. For each one that survives, add a test or record why it changes nothing a player could notice. Run this on a schedule, since it is too slow for every push.
- [ ] **M13.6** Remove flaky tests. Fix the `waitForResponse` calls that can fail outside their test, then run the full suite 20 times in a row. A retry can't count as a pass. Bring the checks for a push under 10 minutes.
- [ ] **M13.7** Prepare releases. When a version tag is pushed, build the Mac app on GitHub, calculate checksums and create a draft release. The product owner reviews and publishes it. Signing and notarization stay out until the product owner sets them up.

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
