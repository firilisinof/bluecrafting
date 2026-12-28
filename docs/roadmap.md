# Implementation roadmap

**Status** Version 1.0 is released. [M09 passed](milestones/09-minecraft-versions.md#final-review) with all 19 Java releases. [M10.3](milestones/10-selection.md#evidence) reduced the two academy sections to six corrections. The [M10.4 wand](milestones/10-selection.md#tasks) passed all five clicks. The [second detector](milestones/10-selection.md#evidence) kept all 227 pieces on two swamp paths and left one water block. Four of five new reserved sites matched every label. The [wand](milestones/10-selection.md#evidence) matched all 249 roof tiles and kept the tower landing separate from its stairs. Next are the full checks and M10 review.

Start with the [agent guide](README.md). Take the milestones in this order. The approved [interface](specifications/user-interface.md) and the [decisions](decisions/README.md) still apply unless a newer decision replaces them.

| Milestone | Status | Depends on | What the player gets |
| --- | --- | --- | --- |
| [M09 Newer Minecraft versions](milestones/09-minecraft-versions.md) | Done | M08 | Open worlds saved after Java 1.21 |
| [M10 Precise selection](milestones/10-selection.md) | In progress | M09 | A crop that starts at the building, better terrain detection and a wand that selects the part you meant |
| [M11 Interface polish](milestones/11-interface.md) | Planned | M10 | Every screen reviewed in a real browser and its defects fixed |
| [M12 Mac app](milestones/12-mac-app.md) | Planned | M11 | A Mac app with locally tested Homebrew and Nix packages |
| [M13 Reliable tests](milestones/13-reliable-tests.md) | In progress | M12 for releases only | Checks on every push and tests measured by the bugs they catch |

M09 comes first because detection, wand families, map colors and recipes all depend on the list of blocks. M11 follows the tool changes in M10. M12 packages the result. M13 runs alongside the others on its own branch. Only its release task waits for M12.

The [version 1.0 milestones](milestones/archive/README.md) are archived with their evidence and measurements.

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. The [version 1.0 measurements](milestones/archive/08-performance.md#measurements-after-review) are the baseline for speed and memory. A new milestone must not make them worse without recording why.

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
