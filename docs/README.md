# Bluecrafting

Start here when picking up work on the local desktop app for turning a Minecraft Java world into a guide for building by hand. The [roadmap](roadmap.md) tells you what is ready. The [product brief](product.md) defines what success looks like.

## Pick up a task

1. Read the [roadmap](roadmap.md), then open the linked milestone and its dependencies. Check the working tree and recent commits for changes since the last handoff.
2. Read the relevant [decisions](decisions/README.md), [architecture](architecture.md) and specifications below. For a user-facing task, follow the [approved layouts and controls](specifications/user-interface.md) and check which interactions still need testing in the app. The M00 probes and Figma demos cover only the cases in their [evidence](milestones/archive/00-foundation.md#evidence).
3. Take the first unfinished task whose prerequisites are met. Use its ID in your handoff. If another task is in progress, continue it or choose independent work.
4. Work within the current request. The plan describes future development. A planning request alone does not authorize implementing milestones.

## Find the right document

| If the question concerns | Read or edit |
| --- | --- |
| Using the app, step by step | [User guide](guide.md) |
| Mac builds, local installation and future signing | [Mac packaging](mac.md) |
| Audience, workflow, scope and exclusions | [Product](product.md) |
| Chosen approach and reasons | [Decision record](decisions/README.md) |
| Boundaries between Rust components | [Architecture](architecture.md) |
| World files, resources and map discovery | [World import](specifications/world-import.md) |
| Selection tools, terrain and corrections | [Extraction](specifications/extraction.md) |
| Saved volume, selection and coordinates | [Blueprint format](specifications/blueprint-format.md) |
| GPU views, cuts, picking and performance | [Rendering](specifications/rendering.md) |
| Item counts, recipes and gathering | [Materials](specifications/materials.md) |
| Approved flows, Figma frames and prototype limitations | [User interface](specifications/user-interface.md) |
| Test cases, real-world checks and evidence | [Verification](verification.md) |

## Maintain progress

Finished milestones move to the [archive](milestones/archive/README.md) after a release. The milestone file owns task completion and verification evidence. The roadmap summarizes milestone status and names the next task. Update both in the same change when status or the next task changes. Keep one checklist per milestone.

| Status | Meaning |
| --- | --- |
| Planned | A prerequisite remains open. |
| Ready | Prerequisites are complete and work can start. |
| In progress | Work has started and acceptance checks remain. |
| Blocked | No remaining task can proceed. Record the blocker and what would clear it. |
| Done | All tasks and acceptance criteria have supporting evidence. |

- Every contributor and milestone reviewer must use the [visual review](specifications/user-interface.md#visual-review) when a screen changes. Save screenshots from synthetic cases outside Git for each changed screen. Record fixes and exceptions before requesting review. A failed check blocks closure.
- Mark a task complete only after checking its result. Record the task ID, what ran, observed outcome, relevant environment and any limits under **Evidence**. A handoff can include partial evidence.
- If a check fails or cannot run, record the exact failure or missing input. Leave affected tasks open. Keep moving on independent work. Never infer a pass from a similar fixture.
- When a milestone closes, update the next eligible milestone and roadmap together. If a regression invalidates evidence, reopen the affected work and check its dependents.
- If the product owner changes a decision, record what changed and why. Update affected specifications, checks and milestones together. Label design proposals and performance targets explicitly.
- Keep world data, game assets, credentials, personal paths and generated caches out of version control. Reference private test data by a short label.

## Leave a useful handoff

Append a short entry to the active milestone's **Evidence** section. Replace the example fields with the real outcome.

> **Task ID · date · revision or change**
>
> - Checked ... using ...
> - Observed ...
> - Remaining risk or blocker ...
> - Next task and first action ...

This tracks engineering work. The app does not track a player's building or gathering progress.
