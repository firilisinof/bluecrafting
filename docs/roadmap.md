# Implementation roadmap

**Status** Version 1.0 is released. [M09 passed](milestones/09-minecraft-versions.md#final-review) with all 19 Java releases. [M10 passed](milestones/10-selection.md#final-review) with six corrections on the academy sections and no missed construction there. Review stone supports and crossings by hand. [M11 passed](milestones/11-interface.md#follow-up-review) with 41 desktop scenarios and corrections for mixed floors and keyboard focus. [M12 passed](milestones/12-mac-app.md#final-review) on Apple silicon. Nix launches the Mac app. The local cask installs and upgrades, but opening the quarantined copy needs a future signed release.

[M13 passed](milestones/13-reliable-tests.md#technical-review) with checks on every push, a verified nightly run and a [successful Mac draft trial](milestones/13-reliable-tests.md#m137--2026-12-29--draft-trial). The trial draft and tag are gone. Version 1.1.0 is ready for local use and remains unpublished. The [distribution steps](mac.md#future-distribution-by-the-owner) belong to the product owner.

Start with the [agent guide](README.md). Take the milestones in this order. The approved [interface](specifications/user-interface.md) and the [decisions](decisions/README.md) still apply unless a newer decision replaces them.

| Milestone | Status | Depends on | What the player gets |
| --- | --- | --- | --- |
| [M09 Newer Minecraft versions](milestones/09-minecraft-versions.md) | Done | M08 | Open worlds saved after Java 1.21 |
| [M10 Precise selection](milestones/10-selection.md) | Done | M09 | A crop that starts at the building, better terrain detection and a wand that selects the part you meant |
| [M11 Interface polish](milestones/11-interface.md) | Done | M10 | Every screen reviewed in a real browser and its defects fixed |
| [M12 Mac app](milestones/12-mac-app.md) | Done | M11 | A Mac app with locally tested Homebrew and Nix packages |
| [M13 Reliable tests](milestones/13-reliable-tests.md) | Done | M12 for releases only | Checks on every push and tests measured by the bugs they catch |

M09 comes first because detection, wand families, map colors and recipes all depend on the list of blocks. M11 follows the tool changes in M10. M12 packages the result. M13 runs alongside the others on its own branch. Only its release task waits for M12.

The [version 1.0 milestones](milestones/archive/README.md) are archived with their evidence and measurements.

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. The [version 1.0 measurements](milestones/archive/08-performance.md#measurements-after-review) are the baseline for speed and memory. A new milestone must not make them worse without recording why.

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
