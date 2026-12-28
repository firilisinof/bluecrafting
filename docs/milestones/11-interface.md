# M11 Interface polish

**Status** Done

**Depends on** [M10](10-selection.md)

[Roadmap](../roadmap.md) · [User interface](../specifications/user-interface.md) · [Visual review](../specifications/user-interface.md#visual-review) · [D17](../decisions/README.md#d17-give-the-app-the-feel-of-a-physical-blueprint)

## Objective

Make every screen feel finished. Keep the blueprint look, the approved layouts and the plain wording.

## Tasks

- [x] **M11.1** Review every screen and state in a real browser with Playwright. Look at each screenshot, then test the main action, the keyboard path, reduced motion, console errors, failed requests, overflow, long names and missing data. List the defects as blocking or minor, with the screen, the window size and a screenshot. Finish the list before fixing anything.
- [x] **M11.2** Remove the centered dot as a separator. It appears in the map hints and coordinates, the footprint label, the block label in the editor, the measurement, the section list, the tool messages and the world details. Separate the parts with layout, spacing or wording. Do not swap the dot for another symbol.
- [x] **M11.3** Fix the blocking defects, then the minor ones that a player would notice in normal use. Repeat the review on what changed. Stop after three rounds and record what remains.
- [x] **M11.4** Update the approved layouts in the specification, the [user guide](../guide.md) and the screenshots in the main README.

Use windows of 820 × 610, 1,280 × 840, 1,440 × 900 and 1,920 × 1,080. Phones and tablets stay out of scope under [D01](../decisions/README.md#d01-run-entirely-on-the-players-mac).

## Acceptance criteria

No blocking defect remains and the running app has no centered dot separators. Every changed screen passes the visual review. Contrast is measured. The browser suite passes.

## Verification

1. Search the interface source and the text on every screen for the separator.
2. Repeat the full review on the final build and compare it with the first list.
3. Keep before and after screenshots of each changed screen for the product owner.

## Evidence

### M11.1 Desktop review before changes, 2026-12-28

Reviewed `897fdba` with Playwright, Chrome 159 and Metal on Apple silicon. Compared the running app with the six Blueprint frames and the 20 visual checks. Looked at all 1,012 full-page screenshots from 253 named states at the four required sizes. Kept another 15 at effective widths of 656, 853 and 960 CSS pixels for desktop zoom. The local review folder holds the original captures, keyboard logs and measurements. The table gives one example filename per finding. “All” means all four required windows.

Exercised first launch, multi-world choice, search, missing thumbnails and damaged cards, rename and delete, import and crop, editor tools, the actions in the four walkthroughs, materials, layer changes, missing models, retries, device loss, interrupted saves and conflicts. The 35 existing scenarios passed after taking the two live drags separately at each size. A window resize during a drag cancels the stroke. Six further scenarios covered keyboard paths, focus, contrast, racing requests, long names, wider translated labels and zoom. They exposed the failures below. Translations were temporary text replacements in the browser.

| ID | Severity | Screen and window | Observed behavior | Before |
| --- | --- | --- | --- | --- |
| U01 | Blocking | Map, all | Tab visits Polygon, the coordinate field and zoom. It skips the canvas. A keyboard cannot draw either footprint. | `polygon-tab-820.png` |
| U02 | Blocking | Editor, all | A keyboard can select a tool but cannot point the wand or brush, set a corner on the model or move the camera. | `box-tab-820.png` |
| U03 | Blocking | Viewer, all | Tab skips the 3D preview. Inspect, Measure and orbit need a pointer. | `measure-start-1280.png` |
| U04 | Blocking | Editor, all | Escape in Rename followed by Back before the next frame panics in the scheduled focus callback. Five errors in 32 fast runs and four in four forced within a frame. | `rename-back-1920.png` |
| U05 | Blocking | Library and import, all | Cancel leaves focus on the document. An outstanding status request returns 404 after its job is released. Reproduced at all four widths by delaying the GET. | `cancel-focus-1440.png` |
| U06 | Blocking | Editor and viewer, all | Escape inside Wand, Terrain or View options returns focus to the document. | `wand-escape-820.png` |
| U07 | Blocking | Delete and discard, all | Tab after the last dialog button loses focus. Escape after Back can close Terrain options behind the discard dialog first. Canceling discard loses the trigger. | `menu-discard-1280.png` |
| U08 | Blocking | Map, all | After a suggestion arrives, focusing an empty height field can leave “Finding heights” and a disabled Continue until blur. Clearing a value advertises Auto but leaves an invalid empty field. | `auto-cleared-820.png` |
| U09 | Blocking | Map, all | The amber focus ring on Spawn measures 1.10 to 1 against snow. | `snow-focus-820.png` |
| U10 | Blocking | Map, all | The first polygon edge and points measure 1.32 to 1 against snow. | `snow-draw-820.png` |
| U11 | Blocking | Editor, 820 × 610 | The end of Redo falls outside the window with German labels. | `german-edit-820.png` |
| U12 | Blocking | Map, editor and viewer, all | Centered dots separate unrelated text in six source files. A visible label or title contained one in 521 captures. The world picker already uses a slash between version and folder. | `measure-1440.png` |
| U13 | Minor | Library, all | A single-line name has only 20 pixels of target height. The same action has a larger thumbnail. | `library-1280.png` |
| U14 | Minor | Editor, 820 × 610 at 125% | Wand options cover part of the tool row and require scrolling to reach Clear override. | `zoom-limit-warning-656.png` |
| U15 | Minor | Viewer, resized to 820 × 610 | At close zoom a picked stair can move almost entirely out of view, leaving a leader to the bottom edge. | `stair-below-820.png` |
| U16 | Minor | Map and viewer, all | Tab jumps across the map before visiting the coordinate field and down to layer controls before the top Materials button. | `materials-tab-1280.png` |
| U17 | Minor | Library, 1,280 × 840 | A card and its open menu can share a blue fill on hover. The menu disappears into the thumbnail. | `menu-1280.png` |
| U18 | Minor | Viewer, 1,280 × 840 | The outer grid has gaps looking down at the layer at both 1× and 2×. Check the measurement line too. | `measure-2x.png` |
| U19 | Minor | Delete, all | The confirmation looks like a normal Save. The menu uses the warning color for the same action. | `delete-1280.png` |
| U20 | Minor | Editor and viewer, all | Fit changes from a button next to View options to an item inside it on entering the viewer. | `measure-materials-view-1280.png` |

No page overflow or off-device requests. No animation ran in the 238 states checked at each width with reduced motion. Also exercised normal motion. Search, 100-character names, missing data, text wrapping, layer keys, material tabs, focus return from Materials and library menus passed. The brightest paper pixel was RGB 34, 85, 160. Minimum text contrast was 4.71 to 1 on paper and 4.78 to 1 on button hover. Field edges on paper reached 3.39 to 1. The snow checks above used the actual RGB 213, 212, 206 behind the controls.

The other failed requests were expected failures exercised by the recovery tests, including malformed chunks, deliberately unavailable files, conflicting revisions and a stopped server. Height requests were also canceled on redraw. The test that samples material icon pixels logged one Canvas 2D readback warning. No other uncaught error appeared outside U04.

### M11.2 Labels and hints, 2026-12-28

U12. Added space between fields, kept each coordinate with its value and gave the action and filter separate lines. Measurements read “7 blocks with 5 between”. The world chooser separates version and folder with space. Copied text and accessible names keep word boundaries.

The source search found no centered dots in the apps, crates or tests. Checked 64 captures of 16 changed states in Chrome 159 across the four sizes. No centered dot appeared in visible text or titles, no controls overlapped and no page overflowed. All 178 Rust tests, both Clippy checks, 12 synthetic browser scenarios and four academy workflows passed. The delayed status request in U05 still failed on Cancel. Next, fix cancellation, focus and keyboard access in M11.3.

### M11.3 Import, focus and dialogs, 2026-12-28

U04 to U07. Closing an editor within a frame of Rename now leaves a detached button that the focus callback can safely ignore. Cancel stops the pending read before releasing its job. A late opening response still returns its handle for cleanup. Escape closes the front dialog first, and Tab stays inside it in both directions.

The first fix sometimes left focus on the document when the discard dialog opened. The device loss test caught this. The revised callback checks whether focus has moved since the click. In Chrome 159 all 32 rapid exits and all four forced same-frame exits passed. The delayed imports produced four canceled reads and zero late 404s. Reviewed 76 captures across the four sizes. Cancel had focus in the discard dialog every time. Escape restored Back and each of the three options buttons. [The regression test](../../tests/browser/focus.cjs) also held up a saved crop load from Edit and from a card. Both jobs closed and both triggers regained focus. All 178 Rust tests, formatting and both Clippy checks passed. Next, let a cleared height return to Auto.

On `6511cab` the chooser test still pressed Tab to reach the first world. With the new initial focus this moved to the second world. The [hosted check](https://github.com/firilisinof/bluecrafting/actions/runs/52310402150) and local run both caught it. Updated [versions.cjs](../../tests/browser/versions.cjs) to open by keyboard, assert initial focus, wrap backward to Cancel, return to the first world with Tab and open it with Enter. Both the 820 and 1,280 pixel runs passed locally.

### M11.3 Height entry, 2026-12-28

U08. An empty focused field now shows the suggested height as a placeholder. Continue uses the suggestion immediately. Clearing one typed value restores that side of the estimate. A redraw with two manual heights skips the scan until a field is cleared.

The new [height test](../../tests/browser/heights.cjs) found a second issue. Enter could remove the map before the browser sent the field its blur event. The handler now ignores that event after the map closes. With Bottom fixed at 7, clearing Top on a new outline suggested 8. Enter produced exactly Y 7 through 8 in the crop returned by the server. After Back, a redraw kept 7 and updated Top to 21. The keyboard checks showed 7 × 6 × 6 on Harbor Gate both while focused and after clearing. Reviewed 40 relevant screenshots at the four sizes. Eight browser scenarios plus the keyboard checks, 184 Rust tests, formatting and both Clippy checks passed. Next, let a keyboard draw on the map.

### M11.3 Map selection and contrast, 2026-12-28

U01, U09, U10 and the map part of U16. Tab visits Library, X and Z, the shape controls and the map in order. With the map focused, arrows move the center one block, Shift moves ten, plus and minus zoom and Enter sets each corner. Escape restores the previous rectangle. Backspace removes a polygon point. A crosshair and key hints appear for keyboard use. The normal pointer hints still fit on one line.

The [keyboard walkthrough](../../tests/browser/keyboard.cjs) reached the editor from launch with a 7 × 6 × 6 crop at all four sizes. It exposed a lingering polygon after switching to a rectangle, and Tab leaving the app at the game file request. The polygon now hides and Choose its file takes focus. Checked the switch with keyboard and mouse. Reviewed the four sizes including the game file prompts, mixed worlds, snow, a failed crop and the empty editor.

Sampled the composed pixels at 820 × 610. Against RGB 6, 20, 47, the snow measured 12.31 to 1, the amber focus mark 13.53 to 1 and the polygon edge and points 16.23 to 1. The keyboard test also checks contrast. The three hosted browser scripts, the academy map and footprint scripts, the game file, focus and polygon scripts, 188 Rust tests, formatting and both Clippy checks passed. Next, pick and navigate in 3D by keyboard.

### M11.3 Keyboard in the editor and viewer, 2026-12-28

U02, U03, U20 and the rest of U16. The 3D preview accepts focus once the model is ready. Arrows move the model under a crosshair. Shift moves it one pixel at a time. Enter or Space uses the same hit test as the pointer. The camera, tool choices and layer controls all have keyboard paths. Materials comes before the layer strip in Tab order. Fit sits beside View options on both screens.

At all four sizes the [keyboard walkthrough](../../tests/browser/keyboard.cjs) reached the same stone brick. Wand previewed 22 blocks, Brush removed one, Undo put it back and Box selected two. Inspect named the block, Measure counted three with one between and the layer controls moved to layer 2. Reviewed 32 walkthrough captures and 47 follow-up views including zoom, long names and wide labels. U11 and U14 still affect the editor toolbar. Thirteen existing scenarios including the three hosted ones passed, along with the focus and stress checks, 205 Rust tests, formatting and both Clippy checks. Next, keep a close inspection in view on resize.

### M11.3 Close inspections on resize, 2026-12-28

U15. A zoomed inspection now stays in the same relative position as the window changes size. When the block is outside the view or nothing is inspected, the point at the center stays there. The second case surfaced in the follow-up screenshots. A quarter turn with Brush and a resize could move the whole build off the canvas.

Both new [browser assertions](../../tests/browser/inspect.cjs) failed before the corresponding fixes. After a resize from 1,440 × 900 to 820 × 610 the pointer picked Stone Brick Stairs from below. In the editor, after a turn with Brush and the same resize, it found the stair at X 6 Y 3 Z 3. No edit was made. Reviewed the close-ups at the four widths. Eight browser scenarios, 213 Rust tests, formatting and both Clippy checks passed. Next, fit the editor controls in a narrow window.

### M11.3 Toolbar and options, 2026-12-28

U11 and U14. On narrow windows Terrain and the tool options now sit below the centered toolbar. On short windows the labels and fields share a row. At 125% zoom on the smallest desktop, the full Wand panel with a warning takes 245 of the 248 available pixels. [The Wand test](../../tests/browser/wand.cjs) checks the warning, Clear override and the hit areas with wider labels.

Checked six arrangements at 25 widths from 656 to 1,920 CSS pixels. The extra widths exposed another overlap between Measure and View options with wider labels. Materials and the viewer controls now move together to a second row. All 150 checks passed after the change. Reviewed 35 editor, crop and viewer pictures including the four required windows and zoom. Ten browser scenarios with the local client, the eight hosted checks with private inputs unset, 213 Rust tests, formatting and both Clippy checks passed.

A separate full run on `ea71b8d` found one failure in 63 browser scripts. In [Furniture](../../tests/browser/furniture.cjs) Escape after a click brought up the keyboard crosshair over a bell. Track this as U21, blocking on the map, editor and viewer at 1,280 × 840. Next, reproduce and fix the input switch.

### M11.3 Switching between mouse and keyboard, 2026-12-28

U21. Reproduced the extra frame and crosshair after Shift and Escape at 1,280 × 840 on all three screens. In `editor-Escape-1280.png` the hints also changed. The bell test measured RGB 152, 146, 84 at the crosshair. The canvas now checks how it received focus once. Aiming with keys turns on the indicators. A click, move or scroll turns them off. Shift and Escape leave that choice alone.

[The new mixed-input checks](../../tests/browser/keyboard.cjs) failed at Shift on the map before the change. Now the click, Shift, pan, Escape, arrow, move, Tab and wheel sequence passes on the map, editor and viewer. Reviewed 15 matched pairs. The four keyboard walkthroughs and the unchanged Furniture script passed. All ten hosted scenarios passed locally with private inputs unset, including the generated-client rerun of Keyboard. All 213 Rust tests, formatting and both Clippy checks passed. Next, improve card targets and destructive actions.

### M11.3 Library actions, 2026-12-28

U13, U17 and U19. The name target is at least 24 × 28 pixels. The Detect terrain label also extends the checkbox target to 34 pixels high. Opening a menu keeps a contrasting thumbnail behind it. Delete and Discard use the same warning colors, and Cancel takes focus in the confirmation.

The [library management test](../../tests/browser/manage.cjs) now checks the sizes, colors and hover state. The menu against the active thumbnail measured 3.09 to 1. Warning text reached 7.42 to 1, rising to 10.59 to 1 on hover. Reviewed 56 captures across the four sizes including long names, missing files and the two dialogs. Search, rename, cancel, discard, blocked stale deletion and confirmed deletion passed.

The mixed-input walkthrough now reverses the wheel step and asserts a 7 × 6 × 6 crop with both clients. Library, Manage, Focus, Keyboard, the ten hosted checks, 213 Rust tests, formatting and both Clippy checks passed. Next, check the layer grid and measurement stroke.

### M11.3 Layer grid and measurements, 2026-12-28

U18. The grid was drawn right to the edge of its surface. A small turn could cut away half a line. The surface now extends past the last line. The shader limits the ink to the original two-block margin. It smooths the edge between the light measurement stroke and the dark ink on either side.

At 1,280 × 840 a scan of all four edges on Harbor Gate found 801 missing samples at 1× and 1,396 at 2×. The light measurement stroke was continuous before the change. [The regression test](../../tests/browser/grid.cjs) now checks the light center and both dark sides over stone as well as the grid edges. It found zero gaps at both densities. The shader compiler returned no diagnostics. Reviewed the overhead and rotated views at all four sizes. Ten local browser scenarios, ten hosted scenarios, 213 Rust tests, formatting and both Clippy checks passed. Next, repeat the full review.

### M11.3 Returning to the original window size, 2026-12-28

The second pass covered 1,039 desktop views. It found one more issue with U15. At close zoom, [Distance](../../tests/browser/distance.cjs) passed three times at a fixed size. Capturing the four windows between drawing and canceling a box left 40 of 524,300 pixels different in the same clip on both attempts. The camera rescaled and rounded its pan on every resize.

The new [camera test](../../crates/renderer/src/camera.rs) reproduced the change in both axes. The camera now stores pan in projected blocks. Returning to the original size restores the exact projection. Distance passed with the four resizes and the original byte comparison. Reviewed all 16 captures. Six local and ten hosted browser scenarios passed, along with 214 Rust tests, formatting and both Clippy checks. Next, run the third and final review.

### M11.3 Camera and layer timings, 2026-12-28

Ran the [performance protocol](../verification.md#performance-protocol) on the release build of `9e1f9f0` with Chrome 159, Metal and an M1 Max. Layer picks and seams passed first. Other test jobs paused. Each row pools three turns of 175 frames and 420 loaded layer changes, including 120 jumps and 120 reversals. The layer time includes the frame after GPU completion. All 1,680 changes showed the correct layer within 100 ms.

| Model and display | Frames per second | Frame p95 | Layer median | Layer p95 | Slowest layer |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3,276,800 solid blocks, 1,280 × 840 at 1× | 60.03 | 18.3 ms | 33.3 ms | 34.7 ms | 35.4 ms |
| Academy, 1,280 × 840 at 1× | 60.00 | 17.4 ms | 33.3 ms | 33.6 ms | 34.2 ms |
| Academy, 1,280 × 840 at 2× | 60.00 | 17.3 ms | 33.3 ms | 33.5 ms | 35.3 ms |
| Academy, 1,920 × 1,200 at 2× | 60.01 | 17.1 ms | 33.3 ms | 33.5 ms | 34.0 ms |

The academy crop held 1,711,461 blocks and 16 decorations. The next commit, `2c66f69`, changed the height scan, its tests and documentation. The renderer is identical. The corrected scan still selected heights 95 through 107 on the lodge, 94 through 109 on the round tower and 62 through 318 on the academy.

### M11.3 Third desktop review, 2026-12-28

All 41 review scenarios passed on `2c66f69`. Checked 256 states at all four desktop sizes and 15 extra views at desktop zoom. The local comparison has 1,027 matching before and after views and 31 worked examples. The extra 12 captures cover the focused height, hovered Delete and resized stair. Also checked 35 keyboard pictures, both grid densities, two icon sheets and ten Playwright CLI captures of first launch and the map. Compared the lossless files with the second pass and inspected every difference.

- All 20 [visual checks](../specifications/user-interface.md#visual-review) passed. The six Blueprint references retain their layouts and controls. The paper, square panels, original textures and active-layer grid stay in their assigned places. The two-row controls keep the tools centered on small desktops.
- There was no page overflow, unreachable control or centered dot in the 1,039 views. Searching application and test sources for the literal and escaped forms found none. Fifty captures intentionally shortened long names in the top bar. The only covered controls were a thumbnail behind its own menu and the canvas beneath the loading screen.
- The weakest text contrast on a solid fill was 4.78 to 1. Muted text on the brightest part of the actual paper measured 4.71 to 1. Checked the snow outline, keyboard focus, active tools and warnings. Checked 964 views with reduced motion and 75 at the default setting. Neither set had animated controls.
- No unexpected console errors or failed requests remained. The browser reported the injected failures, canceled requests, deliberate disconnect and a pixel-read performance hint in the Materials test. A check for alerts by attribute found an element inside the hidden crop form. It had no rendered area or accessible alert.

All listed issues, the mixed-input regression and the resize rounding issue are resolved.

The release checks passed on the same revision. Formatting, both Clippy checks, three mutation scoring tests, 215 workspace tests and seven extra client checks passed. Ran 64 browser scripts with the session and repeated-use scripts in both modes, for 66 runs. Separately, all 19 Java releases passed the browser import test with a matching client and save. Each folder matched its ZIP. Reopening offline preserved the crop, selection, material lists and notices. No sampled model was missing. [The hosted checks](https://github.com/firilisinof/bluecrafting/actions/runs/52321961574) also passed. All 1,139 pairs in the local comparison opened without a network request.

Next, update the layouts, guide and screenshots.

### M11.4 Guide and screenshots, 2026-12-28

Updated the [approved layouts](../specifications/user-interface.md#desktop-controls) and [camera rules](../specifications/rendering.md). The [guide](../guide.md#keyboard-controls) describes each key, automatic heights, mouse controls and focus after a dialog closes.

Captured the running app at `2c66f69` with six original builds in a test world. The [README](../../README.md) shows a keep from map to layers, a lighthouse with its six materials on layer 13 and the library at 820 × 610. All six images came directly from the browser. Checked their dimensions and contents, including the color profile. The source world and game files stay outside Git.

Rendered the README, guide and interface specification locally at all four desktop sizes with network requests blocked. Each image decoded, each had a description and none of the pages scrolled sideways. Checked the keyboard table at 820 × 610. The next step is the independent review.

### M11.4 Library image, 2026-12-28

The first library export in `cdb2964` passed the 820 × 610 size check, but the last 87 rows were a flat fill. The running page had paper there. Reopened the six saved guides in a new 820 × 610 window and captured the page again. Three exports were identical. Compared the decoded images with all six full-page captures and inspected the bottom row in the rendered README. The paper now reaches the edge. Repeated the four-size documentation check. The next step is to include this correction in the review.

### Final review

On 2026-12-28 Claude Opus 5.6 at high effort reviewed M11 from `500bafe` and gave the green flag at `5c9f367`. It inspected the implementation, tests, verification log, 49 contact sheets, individual desktop views and all six README images. It found the library export defect in `cdb2964` and confirmed the correction in `5c9f367`. Only documents and pictures changed after the final desktop pass at `2c66f69`. [Hosted checks](https://github.com/firilisinof/bluecrafting/actions/runs/52326743486) passed.

The review noted two keyboard interruptions. While a detection result is pending, the camera responds to a mouse and ignores keys. Returning from a failed open loses keyboard focus. Reproduced both in Chrome. A long name can wrap just before the question mark in a Delete confirmation. The compact hover check used a real pointer at 820 × 610. At wider sizes its saved screenshots show the resting state.

The [third desktop review](#m113-third-desktop-review-2026-12-28) and release checks cover every M11 task. The [consecutive runs](13-reliable-tests.md#m136--2026-12-28--consecutive-runs) are a separate M13.6 check.

Next, finish the platform and keyboard corrections before the [M12.1 check](12-mac-app.md#tasks).

### M11.3 / 2026-12-28 / Camera keys during detection

U22. Held the terrain result in Chrome. The focused canvas ignored zoom, turn and pan keys while dragging worked. Camera controls now stay available during detection. The canvas ignores Enter and Space until the result arrives.

The [keyboard check](../../tests/browser/keyboard.cjs) failed on zoom before this change. A trial allowing picks failed because it showed the block label before the response. With the correction, the keys moved the model, Home restored the same pixels and Enter picked the intended stone brick afterward. Tried initial detection and a second pass at each desktop size. All 72 movements and resets passed. The terrain, retry and device loss checks passed along with 278 Rust tests and both Clippy targets. Next, restore focus when a file fails to open.

### M11.3 / 2026-12-28 / Returning from a failed open

U23. After the app failed to open a saved file, Escape and Back to library both lost the search text and keyboard focus. The library now checks the files again and focuses the affected card's menu. A damaged thumbnail and name may no longer be usable. If the card is gone or filtered out, focus goes to the search field, or Open a world in an empty library. If the list itself fails, Retry takes focus.

[Focus](../../tests/browser/focus.cjs) and [Library](../../tests/browser/library.cjs) failed before the change. The new checks exercise a failed edit and open, an incompatible file and both ways to dismiss the dialog. Six ways back to the library at each desktop size gave the expected focus and kept the search where available. Ran both the keyboard and focus scripts four consecutive times with a real client, then four times each with the generated client. All 16 runs passed on the isolated build. Rechecked the library with the new launcher timeout. The local comparison now includes 33 examples. All 1,147 pairs passed the comparison viewer check. The next step is a combined regression check.

### M11.3 / 2026-12-28 / Focus after Retry

U24. When the very first library request failed, Retry took focus but a successful second request left it on the page body. The [library](../../apps/web/src/library.rs) now remembers a previous card target when it has one. On an initial failure, Retry sends focus to Search builds or to Open a world when there are no saved builds.

The [library check](../../tests/browser/library.cjs) failed on the empty state before the change. At each of the four desktop sizes, forced two failures and used Enter twice. All eight attempts with empty and populated libraries lost focus before the fix. All eight now show the keyboard outline on the intended control. Inspected both sets of captures and the smallest size at full resolution. The library, focus and keyboard checks passed on a second loopback port. All 282 regular Rust tests and both Clippy targets passed. Next, run the complete browser checks and request the follow-up review.

### Follow-up review

On 2026-12-28 Claude Opus 5.6 at high effort found a [mixed-floor regression](13-reliable-tests.md#m135--2026-12-28--keeping-level-selections) on `97c414f`. It reviewed the correction and both keyboard follow-ups, then gave **GREEN FLAG M11** again at `ef5da07`. The review covered the changed source, tests, verification log, contact sheets and full-size views of the deck and Retry states. No open visual exception or blocking finding.

- All 282 regular Rust tests, formatting and both Clippy targets passed. The complete Chrome 159 run passed all 66 invocations of 64 browser scripts. For concurrent runs, the local copy used a second loopback port with the same release web client. All 19 Java versions matched between folder and ZIP, then reopened offline. The original 1.0 guide retained all decisions, 252 item rows, 93 resource rows and its notices. All 87 source hashes matched.
- All 24 ways back from a saved card matched the expected control. The 16 views repeated from U23 matched by pixel. The local comparison now covers 35 examples and 1,027 shared desktop views, with 1,155 pairs checked. The selection comparison covers 42 examples with 262 captures.
- [Hosted checks](https://github.com/firilisinof/bluecrafting/actions/runs/52340746631) passed on the normal port. Production line coverage was 93.7% on Linux and 93.8% on macOS, with 91.2% on the server in both.

Next is [M12.1](12-mac-app.md#tasks).
