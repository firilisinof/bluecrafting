# M11 Interface polish

**Status** Planned

**Depends on** [M10](10-selection.md)

[Roadmap](../roadmap.md) · [User interface](../specifications/user-interface.md) · [Visual review](../specifications/user-interface.md#visual-review) · [D17](../decisions/README.md#d17-give-the-app-the-feel-of-a-physical-blueprint)

## Objective

Make every screen feel finished. Keep the blueprint look, the approved layouts and the plain wording.

## Tasks

- [ ] **M11.1** Review every screen and state in a real browser with Playwright. Look at each screenshot, then test the main action, the keyboard path, reduced motion, console errors, failed requests, overflow, long names and missing data. List the defects as blocking or minor, with the screen, the window size and a screenshot. Finish the list before fixing anything.
- [ ] **M11.2** Remove the centered dot as a separator. It appears in the map hints and coordinates, the footprint label, the block label in the editor, the measurement, the section list, the tool messages and the world details. Separate the parts with layout, spacing or wording. Do not swap the dot for another symbol.
- [ ] **M11.3** Fix the blocking defects, then the minor ones that a player would notice in normal use. Repeat the review on what changed. Stop after three rounds and record what remains.
- [ ] **M11.4** Update the approved layouts in the specification, the [user guide](../guide.md) and the screenshots in the main README.

Use windows of 820 × 610, 1,280 × 840, 1,440 × 900 and 1,920 × 1,080. Phones and tablets stay out of scope under [D01](../decisions/README.md#d01-run-entirely-on-the-players-mac).

## Acceptance criteria

No blocking defect remains and the running app has no centered dot separators. Every changed screen passes the visual review. Contrast is measured. The browser suite passes.

## Verification

1. Search the interface source and the text on every screen for the separator.
2. Repeat the full review on the final build and compare it with the first list.
3. Keep before and after screenshots of each changed screen for the product owner.

## Evidence

None yet.
