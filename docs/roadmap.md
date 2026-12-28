# Implementation roadmap

**Status** Version 1.0 is ready. See the [setup guide](../README.md#run-locally), [full workflow](milestones/08-performance.md#evidence) and [final measurements](milestones/08-performance.md#measurements-after-review).

Start with the [agent guide](README.md). M00 established the runtime and tested graphics and terrain assumptions. The product owner approved the [interface](specifications/user-interface.md) on 2026-12-27. Use those layouts and [decisions D10 onward](decisions/README.md#d10-inspect-layers-in-3d-only) for implementation. The watchtower grid was a graphics experiment. Each milestone links to its evidence from the running app.

| Milestone | Status | Depends on | Verified workflow |
| --- | --- | --- | --- |
| [M00 Foundation and prototypes](milestones/00-foundation.md) | Done | None | Run locally, link Figma prototypes, test graphics and terrain assumptions |
| [M01 World import and map](milestones/01-world-import.md) | Done | M00 | Open, cancel or retry an import and find the academy from spawn or X and Z |
| [M02 Region selection](milestones/02-region-selection.md) | Done | M01 | Outline a footprint, set heights and continue to a 3D preview |
| [M03 Textured models and layers](milestones/03-rendering.md) | Done | M02 | Switch between the complete model and a 3D cutaway on one canvas, then scrub layers |
| [M04 Building materials](milestones/04-materials.md) | Done | M03 | Inspect by name, measure and open Materials for a layer or the whole build |
| [M05 Library](milestones/05-library.md) | Done | M04 | Save to the viewer, rename, check occupied dimensions and edit without the world |
| [M06 Assisted extraction](milestones/06-extraction.md) | Done | M05 | Review uncertain blocks, reveal terrain, correct the proposal and undo edits |
| [M07 Raw materials and crafting](milestones/07-crafting.md) | Done | M06 | Switch to Raw resources for the same scope and read totals from default recipes |
| [M08 Performance and full workflow](milestones/08-performance.md) | Done | M07 | Run the four approved walkthroughs offline and measure performance at academy scale |

## Verification across milestones

Use [controlled examples and the academy](verification.md) for different purposes. Small cases make errors measurable. The actual world tests whether the workflow remains practical at scale. The [final measurements](milestones/08-performance.md#measurements-after-review) cover three desktop display settings and report the missed targets.

## Engineering results

| Question | Measured result |
| --- | --- |
| What did the academy download contain? | [The ZIP and folder matched](milestones/01-world-import.md#evidence) at data version 3953. The 28 Overworld regions contained 12,855 full chunks and 6,930 at earlier generation stages. Only full chunks can supply a crop. |
| Do picks and cuts stay accurate beyond the fixed camera probe? | [Region checks](milestones/02-region-selection.md#evidence) covered signed bounds and hidden interiors. [Rendering checks](milestones/03-rendering.md#evidence) covered 384 layers and seams. [Close turns](milestones/08-performance.md#evidence) kept the inspected upside-down stair in view. |
| How much geometry was tested? | [The final measurements](milestones/08-performance.md#measurements-after-review) cover 960,780 exposed faces on the academy and 3,276,800 occupied positions in the solid fixture. The solid fixture exposed 133,120 faces. All 1,680 layer changes took at most 35.6 ms. Five of twelve runs averaged just below 60 FPS. |
| How does the library retain a crop? | [Format 1](specifications/blueprint-format.md#file-format-1) stores the full volume and decisions in a compressed, checksummed file. [Interrupted saves](milestones/05-library.md#evidence) left the previous committed revision readable. |
| Does continuity protect the basement? | [The floor check](milestones/06-extraction.md#evidence) reduced missed basement blocks from 16 of 96 to zero on the controlled scene. The two labeled academy sections still needed 61 corrections. |
| How are recipe choices made? | [The defaults](specifications/materials.md#choosing-a-conversion) resolve recipes and ingredient ties. [The Java 1.21 audit](milestones/07-crafting.md#evidence) checked 850 conversions and 359 gathering rules. An unknown cost stays visible as a question mark. |

Use the [decision record](decisions/README.md) for changes to scope. Keep implementation discoveries with the relevant task and update the specification if behavior changes.
