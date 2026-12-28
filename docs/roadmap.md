# Implementation roadmap

**Status** Version 1.0 is released. [M09 passed](milestones/09-minecraft-versions.md#final-review) with all 19 Java releases. [M10 passed](milestones/10-selection.md#final-review) with six corrections on the academy sections and no missed construction there. Review stone supports and crossings by hand. The [desktop review](milestones/11-interface.md#evidence) found 12 blocking defects and eight minor ones. The centered dots are gone. M11.3 fixed import, dialog focus, height entry, input switching, keyboard selection, resizing close-ups and compact toolbars. Next is [library targets and confirmations](milestones/11-interface.md#tasks).

Start with the [agent guide](README.md). Take the milestones in this order. The approved [interface](specifications/user-interface.md) and the [decisions](decisions/README.md) still apply unless a newer decision replaces them.

| Milestone | Status | Depends on | What the player gets |
| --- | --- | --- | --- |
| [M09 Newer Minecraft versions](milestones/09-minecraft-versions.md) | Done | M08 | Open worlds saved after Java 1.21 |
| [M10 Precise selection](milestones/10-selection.md) | Done | M09 | A crop that starts at the building, better terrain detection and a wand that selects the part you meant |
| [M11 Interface polish](milestones/11-interface.md) | In progress | M10 | Every screen reviewed in a real browser and its defects fixed |
| [M12 Mac app](milestones/12-mac-app.md) | Planned | M11 | A Mac app with locally tested Homebrew and Nix packages |
| [M13 Reliable tests](milestones/13-reliable-tests.md) | In progress | M12 for releases only | Checks on every push and tests measured by the bugs they catch |

M09 comes first because detection, wand families, map colors and recipes all depend on the list of blocks. M11 follows the tool changes in M10. M12 packages the result. M13 runs alongside the others on its own branch. Only its release task waits for M12.

The [version 1.0 milestones](milestones/archive/README.md) are archived with their evidence and measurements.

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. The [version 1.0 measurements](milestones/archive/08-performance.md#measurements-after-review) are the baseline for speed and memory. A new milestone must not make them worse without recording why.

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
