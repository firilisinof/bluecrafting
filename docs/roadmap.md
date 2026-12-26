# Implementation roadmap

**Next task** [M01.1, Open a world](milestones/01-world-import.md#tasks). Start at [first launch](specifications/user-interface.md#library-and-extractor-layout). Open the same scratch save as a folder and inside a nested ZIP. Compare the name, spawn and data version, then check that the source bytes are unchanged. Map tiles come in M01.3 and the client JAR in M03.1.

Start with the [agent guide](README.md). M00 established the runtime and tested graphics and terrain assumptions. The product owner approved the [interface](specifications/user-interface.md) on 2026-12-27. Use those layouts and [decisions D10 onward](decisions/README.md#d10-inspect-layers-in-3d-only) for implementation. The watchtower grid was a graphics experiment. Each milestone below needs evidence from the running app.

| Milestone | Status | Depends on | Result to demonstrate |
| --- | --- | --- | --- |
| [M00 Foundation and prototypes](milestones/00-foundation.md) | Done | None | Run locally, link Figma prototypes, test graphics and terrain assumptions |
| [M01 World import and map](milestones/01-world-import.md) | Ready | M00 | Open, cancel or retry an import and find the academy from spawn or X and Z |
| [M02 Region selection](milestones/02-region-selection.md) | Planned | M01 | Outline a footprint, set heights and continue to a 3D preview |
| [M03 Textured models and layers](milestones/03-rendering.md) | Planned | M02 | Switch between the complete model and a 3D cutaway on one canvas, then scrub layers |
| [M04 Building materials](milestones/04-materials.md) | Planned | M03 | Inspect by name, measure and open Materials for a layer or the whole build |
| [M05 Library](milestones/05-library.md) | Planned | M04 | Save to the viewer, rename, check occupied dimensions and edit without the world |
| [M06 Assisted extraction](milestones/06-extraction.md) | Planned | M05 | Review uncertain blocks, reveal terrain, correct the proposal and undo edits |
| [M07 Raw materials and crafting](milestones/07-crafting.md) | Planned | M06 | Switch to Raw resources for the same scope and read totals from default recipes |
| [M08 Performance and full workflow](milestones/08-performance.md) | Planned | M07 | Run the four approved walkthroughs offline and measure performance at academy scale |

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. Begin academy checks at M01. Do not claim benchmark results until the relevant checks run.

## Open engineering questions

| Resolve in | Question | Evidence to capture |
| --- | --- | --- |
| M01 | What does the actual academy download contain? | Detected data versions, readable regions, checked coordinates and any compatibility gaps |
| M02 and M03 | Do picks and cuts stay accurate beyond the [fixed camera probe](milestones/00-foundation.md#evidence)? | Orbit, partial shapes and cuts at chunk seams |
| M03 and M08 | How much geometry fits the working set? | Frame times, layer latency, memory use and details of the tested scene |
| M05 | Which file layout and compression suit the retained crop? | Saved size, reopen time and interrupted-write recovery |
| M06 | Can floor continuity improve on the [M00 basement result](milestones/00-foundation.md#evidence)? | Missed construction, retained terrain and manual corrections |
| M07 | Which defaults remain ambiguous after [D15](decisions/README.md#d15-show-raw-totals-from-default-recipes)? | Tie-breaks for recipes and interchangeable ingredients, with reproducible totals |

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
