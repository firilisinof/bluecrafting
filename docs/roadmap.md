# Implementation roadmap

**Next task** [M00.2, complete the Figma prototypes](milestones/00-foundation.md). The local workspace, WebGPU probe and terrain experiment are verified. M01 remains planned until all three workspace prototypes and their interaction decisions are linked.

Start with the [agent guide](README.md). Each row links to the checklist, acceptance criteria and verification evidence for one milestone. The dependencies below express the agreed delivery order. A focused experiment in M00 can inform later work without closing a later milestone.

| Milestone | Status | Depends on | Result to demonstrate |
| --- | --- | --- | --- |
| [M00 Foundation and prototypes](milestones/00-foundation.md) | In progress | None | Run locally, link Figma prototypes, test graphics and terrain assumptions |
| [M01 World import and map](milestones/01-world-import.md) | Planned | M00 | Find the academy in an unmodified folder or ZIP |
| [M02 Region selection](milestones/02-region-selection.md) | Planned | M01 | Select exact bounds and inspect the volume in 3D |
| [M03 Textured models and layers](milestones/03-rendering.md) | Planned | M02 | View a complete model, cutaway and single-layer grid |
| [M04 Building materials](milestones/04-materials.md) | Planned | M03 | Identify blocks and count items for a selection or layer |
| [M05 Library and substructures](milestones/05-library.md) | Planned | M04 | Reopen the saved volume and combine overlapping parts |
| [M06 Assisted extraction](milestones/06-extraction.md) | Planned | M05 | Refine a terrain proposal and recover excluded blocks |
| [M07 Raw materials and crafting](milestones/07-crafting.md) | Planned | M06 | Explain gathering totals, recipe choices, fuel and surplus |
| [M08 Placement and performance](milestones/08-placement.md) | Planned | M07 | Rebuild at new coordinates and measure the full workflow |

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. Begin academy checks at M01. Do not claim benchmark results until the relevant checks run.

## Open engineering questions

| Resolve in | Question | Evidence to capture |
| --- | --- | --- |
| M00 | Can the available WebGPU adapter render the views accurately? | Adapter capabilities, picking result and a cut through solid blocks |
| M01 | What does the actual academy download contain? | Detected data versions, readable regions, checked coordinates and any compatibility gaps |
| M00 and M06 | Which terrain signals preserve construction? | Labeled sample, missed building blocks, retained terrain and user corrections |
| M03 and M08 | How much geometry fits the working set? | Frame times, layer latency, memory use and details of the tested scene |
| M05 | Which file layout and compression suit the retained crop? | Saved size, reopen time and interrupted-write recovery |
| M07 | How should competing recipes with dissimilar costs be ranked? | Example plans, visible assumptions, choice overrides and reproducible totals |

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
