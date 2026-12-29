# M12 Mac app

**Status** Done

**Depends on** [M11](11-interface.md)

[Roadmap](../roadmap.md) · [D21](../decisions/README.md#d21-ship-a-mac-app) · [D01](../decisions/README.md#d01-run-entirely-on-the-players-mac) · [Architecture](../architecture.md)

## Objective

Install the app with Homebrew or Nix and open it like any other Mac app, without a terminal or a Rust toolchain.

## Tasks

- [x] **M12.1** Test the riskiest part first. Tauri draws pages with the system web view, while 1.0 was only measured in Chrome. Show the academy in a small Tauri window and check WebGPU, picking, frame rate, layer changes and memory against the [1.0 measurements](archive/08-performance.md#measurements-after-review). Record the oldest macOS version that works. If the web view falls short, compare the alternatives inside Tauri before going on.
- [x] **M12.2** Build the Tauri app around the existing client and server. Keep the server on loopback only and use a free port. Use the native file dialogs. Keep the library in the user's Application Support folder and offer to import an existing `data/` folder without changing it. Ask before closing with unsaved edits.
- [x] **M12.3** Add a Nix flake with a package, an app for `nix run` and a development shell that pins Rust and `wasm-bindgen`. Build from the lockfile and run the checks with `nix flake check`.
- [x] **M12.4** Keep a Homebrew formula or cask in this repository and test it locally. Produce a local release build with checksums. Compare a prebuilt app with a build from source. Record how macOS treats a quarantined build and document the signing and notarization steps for a future release.
- [x] **M12.5** Install each way in a clean local environment, then upgrade and uninstall. In the main README, put local installation before building from source. Clearly label any steps that require a future release.

## Release scope

Test both install paths from this checkout. The product owner will handle Apple signing and notarization later. Publishing a release and creating a tap repository are separate decisions outside this milestone.

## Acceptance criteria

The local Homebrew package and Nix flake each install a Mac app that opens and reaches a 3D preview without manual build steps. The app works offline after setup, accepts no connections from other devices and keeps the library across an upgrade. `./run.sh` still works for development.

**Local scope, 2026-12-28.** The owner reserved signing and notarization for a future release. The [Homebrew trial](#homebrew-package) confirmed that macOS requires this step for the quarantined archive. Check the installed files and use the matching local build for the walkthroughs. Keep a direct launch of the quarantined app and the walkthroughs on a clean distribution Mac open for the [owner's release checks](../mac.md#future-distribution-by-the-owner).

## Verification

1. Run the [app checks](../verification.md#approved-workflows) in the packaged app, not only in Chrome.
2. Block outbound connections and repeat the walkthroughs.
3. Record the size, startup time and memory of the installed app.

## Evidence

The [M11 follow-up review](11-interface.md#follow-up-review) passed. M12.1 cleared the system web view. M12.2 runs the local Mac app with a private server.

### System web view

M12.1, 2026-12-28. Use Tauri 2 and the system WebKit with WebGPU. [WebKit requires macOS Tahoe 26 or later](https://bugs.webkit.org/show_bug.cgi?id=299237#c3) for `navigator.gpu`. A Safari update on an older OS is insufficient. Set the Mac app minimum to 26.0 and check for a working adapter at runtime. The oldest system tested here was 27.3 on an M1 Max with 32 GiB. Testing the exact minimum still needs a Mac on 26.

The isolated Tauri 2.13.1 window loaded the optimized client over IPv4 loopback. WebKit reported a secure context, an Apple adapter and a BGRA8 surface without experimental flags. Three fresh processes and empty data folders per scene. JAR import first, then the [performance protocol](../verification.md#performance-protocol) with the same in-page GPU and frame probes, orbit gestures and layer sequences as Chrome. The window had 1280 × 840 CSS pixels at 2×. Background builds paused. The operating system could retain file and shader caches.

| Scene | Page ms, button / map / first 3D frame | Orbit ms, median / p95 / max | Mean FPS | Layer changes ms, median / p95 / max |
| --- | --- | --- | ---: | --- |
| [Chrome 159, academy in 1.0](archive/08-performance.md#measurements-after-review) | 57 / 198 / 298 | 16.6 / 18.6 / 22.5 | 60.029 | 33.3 / 35.0 / 35.6 |
| WebKit, academy | 45 / 181 / 338 | 17 / 18 / 21 | 60.000 | 33 / 35 / 36 |
| WebKit, solid fixture | 42 / 75 / 189 | 17 / 18 / 19 | 60.048 | 33 / 35 / 36 |

- The academy had 1,711,461 non-air blocks and 960,792 exposed faces, including two worn skulls added since 1.0. The solid fixture had 3,276,800 blocks and 133,120 faces. Median JAR setup took 166 ms in each case.
- First 3D frame times for the academy were 338, 481 and 333 ms. The median was 40 ms slower than Chrome in 1.0. The map took 17 ms less. Check startup again after installation. WebKit reported whole milliseconds. The six runs ranged from 59.973 to 60.137 FPS. Three fell slightly below 60. Each scene had 525 orbit intervals, 180 steps, 120 jumps and 120 reversals. All 840 cuts showed the requested layer in under 100 ms without allocating another vertex buffer.
- Peak sampled resident memory in MiB, rounded up, was 93 server, 174 web content, 55 GPU, 39 network and 92 window for the academy. The highest simultaneous total was 444 MiB. The solid scene peaked at 331 MiB. Chrome recorded 91 server, 418 renderers and 115 GPU on the academy. Process boundaries and shared pages differ across engines.
- Native snapshots measured 2560 × 1680. The 1280 × 788 scene had a 2560 × 1576 drawing buffer. Text, the pick outline, hatching and stair edges stayed sharp at native scale. With detection on, the [stair check](../../tests/browser/walkthrough.cjs) hit both upper quarters and the lower east foot. The empty lower west quarter cleared the label.

WebKit meets the navigation and layer targets on this Mac. Keep the existing renderer and repeat these checks in the installed app.

#### Academy runs

The first three rows reproduce the individual [M08 measurements](archive/08-performance.md#measurements-after-review) for the released version. M08 kept category peaks only. The next nine runs use the same in-page script in Chrome and Tauri, including in-page input dispatch and polling. Chrome ran headless. “M11” means the client and server at the end of M11. Each row has 175 orbit intervals and 140 cuts. The frame and cut columns show median, p95 and maximum.

Process peaks in MiB are server / web content / GPU / other browser processes. Tauri splits the last category into window / network. For the new runs, sampled process RSS together roughly every 220 ms. Grouped Chrome children by their most frequent process role and counted the new WebKit processes for each isolated window. The final column is the highest **simultaneous** sum, rounded up. RSS can include shared pages.

| Engine and run | JAR ms | Button / map / 3D ms | Orbit ms | FPS | Cut ms | Process peaks MiB | Together MiB |
| --- | ---: | --- | --- | ---: | --- | --- | ---: |
| M08 Chrome 1 | 150 | 60 / 198 / 363 | 16.6 / 18.6 / 21.5 | 60.020 | 33.3 / 35 / 35.6 | 90 / 418 / 115 / 277 | Unknown |
| M08 Chrome 2 | 173 | 55 / 197 / 298 | 16.6 / 18.7 / 22.5 | 60.040 | 33.3 / 35 / 35.5 | 91 / 417 / 114 / 277 | Unknown |
| M08 Chrome 3 | 173 | 57 / 199 / 297 | 16.6 / 18.4 / 21.9 | 60.026 | 33.3 / 35 / 35.6 | 90 / 417 / 114 / 280 | Unknown |
| Chrome 1.0 1 | 186 | 62 / 148 / 382 | 16.7 / 16.8 / 18.3 | 60.005 | 33.3 / 33.4 / 34.1 | 92 / 417 / 115 / 276 | 895 |
| Chrome 1.0 2 | 164 | 46 / 142 / 348 | 16.7 / 16.9 / 18.4 | 60.005 | 33.3 / 33.4 / 33.6 | 90 / 417 / 115 / 290 | 894 |
| Chrome 1.0 3 | 162 | 40 / 148 / 349 | 16.7 / 18.1 / 19.4 | 60.016 | 33.3 / 34.9 / 35.2 | 90 / 419 / 115 / 276 | 897 |
| Chrome M11 1 | 163 | 51 / 146 / 350 | 16.7 / 18.4 / 18.8 | 60.045 | 33.3 / 35.2 / 35.4 | 90 / 429 / 114 / 276 | 907 |
| Chrome M11 2 | 160 | 50 / 147 / 351 | 16.6 / 18.5 / 19 | 60.018 | 33.3 / 34.8 / 35.2 | 91 / 430 / 116 / 289 | 910 |
| Chrome M11 3 | 160 | 51 / 164 / 348 | 16.7 / 16.8 / 19.2 | 60.010 | 33.3 / 33.4 / 33.5 | 92 / 426 / 122 / 298 | 907 |
| Tauri M11 1 | 166 | 59 / 181 / 338 | 17 / 18 / 19 | 60.034 | 33.0 / 35 / 36 | 93 / 174 / 55 / 91 / 39 | 444 |
| Tauri M11 2 | 165 | 45 / 201 / 481 | 17 / 19 / 19 | 59.993 | 33.0 / 35 / 36 | 91 / 172 / 55 / 92 / 33 | 441 |
| Tauri M11 3 | 190 | 45 / 163 / 333 | 17 / 18 / 21 | 59.973 | 33.0 / 35 / 35 | 91 / 173 / 54 / 91 / 33 | 440 |

The same sampling method put the 1.0 Chrome peak at 897 MiB and the current Chrome peak at 910 MiB. The new in-page runs put median first 3D frames at 349, 350 and 338 ms for Chrome 1.0, Chrome M11 and Tauri M11 respectively. Keep the 481 ms observation in the comparison. Three trials give limited evidence about slow starts.

#### System requirements

[WebKit shipped WebGPU in 26.0](https://webkit.org/blog/17333/webkit-features-in-safari-26-0/#webgpu). The [device request](../../crates/renderer/src/gpu.rs) asks for default limits and no optional features. The [scene](../../crates/renderer/src/scene.rs) uses two color outputs, a depth attachment, integer picking and read-only storage. Its [model limits](../../crates/blueprint/src/models.rs) cap the atlas at 1024 × 4096 and the face table at 500,000 × 96 bytes. These fit the [WebGPU core limits](https://www.w3.org/TR/webgpu/#limits) of 8192 per texture dimension, 128 MiB per storage binding and eight color attachments. The [formats](https://www.w3.org/TR/webgpu/#texture-format-caps) need no extension. This inspection found no required feature missing from the baseline. A working adapter and shader execution on WebKit 26 still need direct testing.

Use the same 26.0 floor for the bundle, Homebrew and Nix. On an older Mac keep the local server with Chrome through `./run.sh`. With no WebGPU adapter, explain the issue and keep the library accessible.

### Private server

M12.2, 2026-12-28. Extracted the [server library](../../apps/server/src/lib.rs) for the Mac process. Kept the development launcher on port 4317. The desktop listener gets a free port on 127.0.0.1. Only a window with the [startup credential](../architecture.md#mac-server) can load the page or use the API. Moved the inline bootstrap to a local script so the desktop content policy can block inline scripts and remote connections.

- The [socket and access tests](../../apps/server/src/access/tests.rs) covered the live listener, a rejected second instance, shutdown, restart, a new credential, both host forms in development, the exact port, wrong or absent credentials, missing and foreign origins, cross-site requests and the native chooser callback.
- All 24 server tests passed. The six measured components covered 94.0% of 9,357 production lines, including 92.4% of 1,571 server lines. The optimized development build passed import, library, focus, keyboard and the full academy walkthrough in Chrome.

### Copy an existing library

M12.2, 2026-12-28. Choose **File → Import Library…** in the Mac library. An empty library also has an [Import library](../architecture.md#library-import) button. Cancel keeps the current search. A successful import lists the counts and clears the search. Repeating the operation keeps the current builds, even if they have changed. The development launcher has no import route. The server now distinguishes a busy lock from a permissions error. Missing app files lead to app-specific recovery instructions.

- In an isolated test, the released 1.0 server saved the generated Harbor Gate guide. Its WAL held 140,112 bytes. The new server refused the active source with HTTP 409, including when the old server had no application lock. After killing the old process, the importer recovered the committed guide, thumbnail and game cache. The build opened in 3D without another file. Repeat import added zero cards. Every source file kept the same SHA-256 digest.
- The [nine import tests](../../apps/server/src/library/import/tests.rs) covered live and interrupted writers, a short copy, full storage during file and SQLite writes, interrupted publication, links, damaged files, missing caches, a bad thumbnail, renames, repeated imports and cancellation. The cache and blueprint checks use generated inputs. Both Clippy targets and 301 Rust tests passed. Coverage reached 94.1% of 9,732 production lines and 93.0% on the server.
- Inspected seven states at 820 × 610, 1280 × 840, 1440 × 900 and 1920 × 1080 in Chrome with the desktop server and a controlled file chooser. Changed an empty progress bar to a plain explanation of the copy. Rechecked the 28 captures, keyboard cancellation, focus, bounds, thumbnail and 3D view. No request left the local origin. The [Mac window checks](#mac-window) cover the native dialog and system web view.

### Mac window

M12.2, 2026-12-28. [Build the app](../../scripts/build-mac.sh) on macOS with the same Rust and Wasm tools as the browser version, plus Python 3. Run `./scripts/build-mac.sh --check` to build `target/release/bundle/macos/Bluecrafting.app`, run Clippy and the [window tests](../../apps/mac/src/window.rs), and [check the bundle](../../tests/test_bundle.py). The workspace supplies version 1.1.0. No tag or release was created.

- On macOS 27.3 the arm64 bundle used 26,772 KiB on disk, linked only system libraries and declared 26.0 in both the executable and the property list. The [build](../../scripts/bundle_mac.py) rejected local paths planted separately in the executable, Wasm, JavaScript and notices. Each rejection left the previous bundle intact.
- The lockfile added 203 crate versions across all targets. Checked their license declarations. Tauri and its build helper offer MIT or Apache 2.0. The Mac and Wasm graphs contain five unmodified MPL 2.0 crates. The bundle includes [license texts and source links](../../scripts/notices.py), the existing Barlow and Deepslate notices, and an [original app icon](../../apps/mac/icons/icon.svg).
- Launched from outside the checkout with a temporary home. The library used `~/Library/Application Support/Bluecrafting`. Three launches with outbound IP traffic blocked except loopback each opened a single IPv4 listener on a different port. All 15 unauthenticated requests returned 403. Killing the process released the lock and closed every listener. The original blueprint and cache digests matched and the database passed its consistency check.
- Used the native sheets to cancel, retry and open a Harbor Gate ZIP, then choose the Java 1.21 client. Reopened the same world as a folder on the next launch without choosing the client again. Both keyboard outlines produced X 0 to 6, Z 0 to 5 and automatic Y 0 to 5. The red close button, Command-W, Command-Q and Quit Bluecrafting all asked before dropping work. Keep Editing and Escape retained the draft. Save cleared the prompt. Initially Quit bypassed the window event. The [AppKit delegate](../../apps/mac/src/dialogs.m) now sends it through the same check. Could not operate the Dock menu directly.
- File → Import Library opened the [folder chooser](../guide.md#bring-your-previous-builds-to-the-mac-app). The imported 1.0 build drew in 3D. A repeat added zero cards. The source database, WAL, shared memory, blueprint and cache all retained their SHA-256 values. A new [startup recovery test](../../apps/server/src/library/import/tests.rs) preserved a committed revision, a different file under the same name, a symlink and an unrelated directory while removing a matching orphan.
- The automation tool could not reach a sandboxed window. Repeated the offline checks in a separate test build with controlled choices, in-page assertions and the packaged JavaScript and Wasm unchanged. After restart with both inputs unavailable, 43 block and resource rows with pictures matched in 17 checks across all six layers, both tabs, both scopes, a camera move and hidden lower layers. Edited a 148-block build to 147. Undo, redo, cancelling discard and saving kept the expected counts. With WebGPU disabled at 820 × 610, the map and saved guide both explained how to recover and returned focus to the library action. Inspected the native snapshots.
- All 310 Rust tests, formatting, Clippy, both package checks and 15 distinct Chrome workflows passed. Coverage was 94.1% of 9,800 lines across six components and 92.9% of 2,008 server lines. The [Mac job](../../.github/workflows/checks.yml) builds and checks the app separately. The Linux build graph excludes Tauri, GTK and WebKit.

### Quitting and reopening

M12.2 follow-up, 2026-12-28. The [delegate](../../apps/mac/src/dialogs.m) had cancelled every request to quit before checking the page. That could interrupt logout or restart even for a clean library. It now defers the request and answers macOS after checking. If the page process stops, a native dialog offers Reopen or Quit.

- Sent the test app its own quit Apple event and exercised application termination and window close separately. All nine cases returned one answer on the modal run loop. A clean window accepted the Apple event in 1 ms. Keep Editing retained an edit from 148 blocks to 147 and the subsequent save succeeded. Discard and Quit exited. With the WebKit reply withheld, both choices appeared after four seconds. No logout or restart was performed.
- Blocked outbound connections except loopback. Stopped the test window’s WebKit content process six times after opening a saved 3D guide and outlining a new world. Each of five reopenings returned to the library on the same origin. Each could open the 3D guide and outline the world again. Quit ended the sixth trial. The [world tests](../../apps/server/src/worlds/tests.rs) check cancellation and reuse of all four slots. The [server test](../../apps/server/src/access/tests.rs) checks that another window’s handles stay valid.
- The dark strip in the WebKit snapshots came from the snapshot including the title bar inset. The frame was 1,071 points high. Both the AppKit content height and the page’s `innerHeight` measured 1,039. The canvas occupied the last visible row.
- Formatting, Clippy, both bundle checks and 312 Rust tests passed. Coverage reached 94.1% of 9,810 production lines and 93.0% of 2,018 server lines.

### Nix package

M12.3, 2026-12-28. Tested the [flake](../../flake.nix) with Nix 2.35.6+1 on an M1 Max running macOS 27.3. Target Apple silicon. [Nixpkgs retired Intel Mac support after 26.05](https://nixos.org/blog/announcements/2026/nixos-2605/). The [lockfile](../../flake.lock) pins Nixpkgs and the Rust overlay, both MIT. The package and shell use Rust 1.99.0 and wasm-bindgen 0.2.131. The CLI in Nixpkgs was one patch behind the library. Built the matching CLI from the upstream crate with fixed hashes for its archive and dependencies.

- The [Nix checks](../verification.md#nix-on-apple-silicon) passed offline with cached inputs. `nix flake check --all-systems` built the optimized Wasm and Mac app, ran Clippy, the window test and two bundle tests. The compiler wrapper warned that the Darwin and macOS target names differed. The resulting executable was arm64, linked against the system libraries with SDK 27.0 and minimum 26.0.
- The recursive size was 25.9 MiB in one store path. Remapping source paths in Rust diagnostics kept the vendored sources out of that total. The executable needs its actual location inside the bundle to find Resources. The launcher now calls that path even when a profile links to the launcher.
- With outbound traffic blocked except loopback, `nix run`, the installed launcher and the bundle executable each opened the library in a temporary home. Three further launches retained the saved guide and cache, refused 15 unauthorized requests and released the port and lock on exit.
- In the development shell, formatting, locked offline dependency resolution and `./run.sh --build-only` passed. Chrome 159 passed the import, heights, inspect, materials, library, draft and manage scripts against that build.

An independent offline build of `e44844a` confirmed the size, version and minimum system. A second `nix build --rebuild` took 189 seconds and reported no differences. Restricting the flake to the four scripts it needs kept the same output path when adding Homebrew support.

### Homebrew package

M12.4, 2026-12-28. Tested the [local cask](../../packaging/homebrew/bluecrafting.rb.in) with Homebrew 7.0.22 on macOS 27.3 arm64. Used a separate copy of the Homebrew files, a fresh prefix, a temporary home and a private Applications folder. Homebrew warned that the test prefix was outside its standard location. No tap repository, signing request or release.

- [Packaging](../mac.md#build-and-check-the-archive) passed Clippy, one window test, two bundle tests and five archive and cask tests. The local ZIP of 1.1.0 was 7,226,339 bytes. Its nine files totaled 27,379,646 bytes. The adjacent SHA-256 verified. Repacking the same bundle gave the same digest. Relinking with the local toolchain changed the executable, so use the digest of the final archive.
- A prebuilt cask took 4.78 seconds to install with a cached Homebrew index. All nine files matched the local build and the binary remained executable. A source build with Nix took several minutes with the tools already cached. It produced a working app without quarantine. Choose the [cask](../mac.md#choose-a-build) for future distribution so players can skip compilation.
- Homebrew rejected a loose cask path. The [helper](../../scripts/brew_local.py) provides a qualified cask name through a temporary link. It handled spaces and a number sign in the path. Changing the ZIP before the helper ran failed its checksum. Changing it after the first check failed Homebrew's independent verification. An existing app stayed intact. The helper now restores the original trust setting after success or failure because Homebrew retained a new trust entry after a failed install.
- An initial upgrade with the package API disabled replaced the app, then tried to fetch the full Homebrew catalog. Stopped the fetch. With normal index access, installing a test build numbered 1.0.99, upgrading to 1.1.0 and uninstalling all succeeded. The temporary link and trust entry were gone after each operation.
- Quarantine remained set before and after the checks. The linker had supplied an ad hoc executable signature. `syspolicy_check distribution` returned 70 because the signature did not cover the bundle's resources and property list. `spctl --assess --type execute` returned 1. A quarantined Finder launch still needs the [owner's signing and notarization steps](../mac.md#future-distribution-by-the-owner). Keep that distribution check separate from local installation and offline app tests.

### Installation and upgrades

M12.5, 2026-12-28. Ran the [installation commands](../../README.md#set-up-once) on Apple silicon, macOS 27.3. Gave each package a fresh home and a copy of the same 1.0 library. Used a temporary 1.0.99 build of this checkout for upgrade testing only. No tag or release.

- **Nix** installed 1.0.99 in a separate profile. Updated the local source and ran `nix profile upgrade` to 1.1.0. Both versions opened offline. In a second profile the public GitHub source updated from `9f0c968` to `58fe09d`. Both resolved to the same 25.9 MiB package. Launch Services opened the Finder link in the temporary Applications folder. `nix run --offline github:firilisinof/bluecrafting` also started from cached inputs.
- **Homebrew** installed 1.0.99 in 5.25 seconds in a clean test prefix. Upgraded to 1.1.0 in 2.90 seconds. Checked the receipt, all nine file digests and executable permissions at each version. The installed files matched their respective local builds. Quarantine stayed in place. Started the original local builds, with the same test home, under the offline network restriction.
- Each launch used one IPv4 loopback listener. Unauthenticated status requests returned 403. The port and library lock were free after exit. The saved row including its thumbnail, blueprint and game cache matched before and after each change. SQLite reported no errors. Both [uninstall procedures](../mac.md) removed the active installation and kept the library intact.

### Installed app walkthroughs

For each package, ran the [four workflows](../verification.md#approved-workflows) first with normal networking and again with outbound traffic blocked except loopback. Used a separate test build of the Tauri window and server with the exact JavaScript and Wasm from each installation. The driver supplied file choices and read in-page assertions. AppKit sent slider clicks, drags and 3D picks directly to the test window. The unmodified Mac build had already passed the [native picker checks](#mac-window).

- Cancelled the first world choice. Opened the synthetic cliff house, entered coordinates, drew two footprints, edited both heights and returned from the first preview to revise the crop. Of 2,010 blocks, the detector excluded 1,776 and marked 36 uncertain. Cleared suggestions, removed 12 cliff blocks, removed and restored a footing, revealed Terrain, undid and redid three groups and ran detection again. All 4,096 decisions matched the proposal plus those 13 explicit overrides. All four checksums agreed. An empty selection disabled Save and Preview. Undo returned to 234 blocks. Save opened the viewer. The card measured 6 × 6 × 10.
- Opened a Harbor Gate ZIP and the matching Java 1.21 client. After saving, restarted without either file. The 7 × 6 × 6 guide reopened by thumbnail and name. Cancelled a rename and committed a second one. An edit from 148 blocks to 147 survived a cancelled discard and save. Cancelling deletion kept the guide. Confirming deletion restored focus to Open a world.
- Clicked layer 6 and dragged the slider through 5 to 4. Selected Stone Brick Stairs, cut below it and stepped back. The label disappeared and returned. It tracked the stair through a change of view and an orbit. Measured spans of seven and three blocks, with five and one between. Clipping and restoring the shorter span restored the measurement.
- Matched 43 block and resource rows with pictures across 17 checks, including all six layers, both scopes, a camera move and hidden lower layers. Both upgraded libraries also passed after losing the source inputs.
- Ten further offline launches covered recovery on both packages. Chose a healthy ZIP after an invalid chunk length, selected a missing client, inspected the fallback block by name and checked its count and unknown recipe. A damaged card stayed disabled. Cancelled its removal, then deleted it. With WebGPU unavailable, the world and library explained recovery at 820 × 610. After device loss and one failed retry, the draft survived. A second retry restored the scene. Undo, redo and save preserved the right counts.

The private academy was unavailable for this final repeat. The [earlier measurements](#academy-runs) used the actual world. The synthetic checks above cover the installed resources.

### Startup and memory

Five fresh processes per column group and package, alternating order with builds paused. The 1.0 Harbor Gate guide and game cache were already present. Blocked outbound connections except loopback. Timings are medians in milliseconds with minimum and maximum in parentheses.

| Build | First page connection | Library with thumbnail | Click to first 3D frame | Launch to 3D | Peak RSS in MiB, library / 3D |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nix | 528 (481 to 810) | 632 (526 to 670) | 84 (84 to 100) | 716 (613 to 770) | 260 / 281 |
| Local build matching the cask | 440 (410 to 516) | 615 (541 to 635) | 86 (84 to 101) | 699 (628 to 735) | 259 / 284 |

The first column measures an established page connection seen by `lsof` on the unmodified app. The remaining timings use the test window at 1280 × 840 CSS pixels and 2× scale. Started the clock before the process, waited for the populated library and clicked its thumbnail immediately. Waited for the GPU queue and the next frame. The RSS columns give the highest simultaneous sample across the five launches, first for the unmodified library view and then through 3D in the test window. Sampled the app and the new WebKit content, GPU and network processes roughly every 220 ms. RSS can include shared pages. The OS may keep file and shader caches.

### Regression checks

M12.5, 2026-12-28. All 312 Rust tests, formatting and Clippy on the native and Wasm targets passed. The [development build](../../run.sh) and 52 Chrome 159 scripts passed. The [Java world test](../../tests/browser/java-world.cjs) then passed on all 19 stable releases. Used Harbor Gate for 1.21 and the 18 newer real saves from M09. Folder and ZIP imports matched. Found no missing models in 3,145 sampled states and 805 decorations. Reopened each guide offline and compared volumes, selection, items, raw resources and notices. This repeat omitted the 12 scripts that require the private academy.

### Review follow-up

M12.2, 2026-12-28. The independent review of `3109a12..9d211f2` approved the local packaging scope. It found two cases to check during recovery and quit, eight older screenshots of the library, and a gap in the bundled Rust notices.

- Changing drawing modes could hide work from the Mac quit check. The [polygon test](../../tests/browser/polygon.cjs) failed with zero draft markers after placing a single point and switching back to rectangle mode. The check now covers both outlines. The test passed in both directions and confirmed that removing the last point or clearing the rectangle removes the warning. The keyboard walkthrough passed too.
- In the native test window, **Keep Editing** retained the hidden polygon point on the first quit attempt and the hidden rectangle on the second. Clearing each outline removed the warning.

M12.2, 2026-12-28. [Reopening during a copy](../architecture.md#library-import) previously returned a stale list when the request disconnected. The [server test](../../apps/server/src/library/import/tests.rs) reproduced this while holding the destination writer. The worker now refreshes the game cache before releasing the import. The [client test](../../tests/browser/library.cjs) checks the copying message and the return to a populated library.

- In a native test build with loopback only, paused a 256-build import after staging the first row. Stopped the test window’s WebKit content process, chose Reopen and waited for the copying message before releasing the worker. All 256 cards appeared without reloading. The game cache went from Missing to Ready, a repeat added zero cards and a copied build opened in 3D.
- Repeated with a damaged last file and an existing Harbor Gate card. Only the original build remained. The next import reported the bad folder and the original opened in 3D. Both source trees kept their file digests. Both destinations passed SQLite checks and had one file per card.
- Reviewed 32 new Chrome captures of eight library states at the four desktop sizes. Replaced the outdated success message and populated library captures. The new status text has 6.48 to 1 contrast against the brightest paper. No clipped controls, page errors or off-device requests. Focus, cancellation, repeat import, search and reopening passed. All 328 Rust tests, formatting and both Clippy checks passed. Coverage reached 94.1% of 9,817 production lines and 93.1% of 2,025 server lines.

M12.4, 2026-12-28. The [package notices](../mac.md#build-and-check-the-archive) now cover the Rust standard library linked into the native and Wasm builds. Bundled the compiler’s unmodified copyright report and the Apache 2.0, MIT, Unicode 3.0 and BSD 2-Clause texts for the licenses it lists on in-tree files. The [bundle test](../../tests/test_bundle.py) compared each with the active toolchain. A local path inserted into the report stopped the build without replacing the prior app.

- The window test, both bundle tests and all five package tests passed. The archive had ten files and occupied 7,269,161 bytes. The SHA-256 sidecar matched. Nix and the local package produced identical third-party notices and standard library reports. Offline `nix flake check` passed. The new Nix package occupies 27.3 MiB in one store path.
- Upgraded both isolated installations from the previous nine-file test package to the ten-file build. The Applications link still opened the updated Nix package. The Homebrew cask retained quarantine. The distribution and execution checks still rejected it with codes 70 and 1 respectively. The [owner’s release checks](../mac.md#future-distribution-by-the-owner) remain open.

M12.5, 2026-12-28. Repeated the [walkthroughs](#installed-app-walkthroughs) with both sets of installed web files. All 20 launches and ten offline recovery checks passed. Both uninstalls kept the saved row, thumbnail, blueprint and game cache unchanged. SQLite reported no errors.

Repeated the [startup and memory checks](#startup-and-memory) on the upgraded packages with the same method. Times are medians in milliseconds with minimum and maximum in parentheses.

| Build | First page connection | Library with thumbnail | Click to first 3D frame | Launch to 3D | Peak RSS in MiB, library / 3D |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nix | 485 (478 to 568) | 612 (553 to 641) | 84 (83 to 104) | 697 (637 to 725) | 260 / 282 |
| Local build matching the cask | 483 (420 to 515) | 578 (548 to 647) | 86 (83 to 101) | 678 (632 to 730) | 254 / 283 |

The third Nix 3D run used a larger window at 1716 × 1039. It reached the library in 855 ms and the first frame in 991 ms, including 136 ms after the click. Peak RSS was 281 MiB. Repeated just that run at 1280 × 840 and 2× scale. The table uses the five runs at the requested size for each package. The separate connection measurements are unchanged.

The [regression checks](#regression-checks) passed again after the recovery changes. All 52 Chrome scripts and 19 Java comparisons passed with the same inputs and counts. Harbor Gate supplied the 1.21 case.

### Technical review

M12.5, 2026-12-28. The second independent review covered `9d211f2..856a8b4`. It confirmed all four fixes and approved the Mac code for final verification. The reviewer inspected all 32 updated library screenshots and four of the original WebKit views. The [push checks](https://github.com/firilisinof/bluecrafting/actions/runs/52378293954) passed on this revision. The public Nix source resolved to the same 27.3 MiB package as the upgrade test. With network access limited to loopback, `nix run --offline`, the package launcher and the bundle executable each opened the isolated library.

The original import page can cancel a copy. After WebKit loses the page, the replacement window shows a copying message and waits for the worker. It cannot cancel that copy. If the worker fails after the request disconnects, the previous library survives but the request handler can miss the failure log. Retrying from the library shows the error.

The private academy was unavailable for this repeat. The reviewer left two checks open on that save.

### Final review

M12.5, 2026-12-29. The independent review of `856a8b4` required two final checks on the original academy. Both passed on the first attempt. The ZIP matched its recorded SHA-256. The project reviewer ran Chrome 159 on Apple silicon and macOS 27.3 using the [approved build](#technical-review).

- All 12 remaining [browser scripts](../verification.md#browser-regression-checks) passed. This brings the total to 64. The automatic crops retained 885 blocks in the lodge, 690 in the round tower and 302,045 in the academy. The wand matched all 11 labeled picks on the smaller buildings. On the [ruined causeway](10-selection.md#m103--2026-12-28--second-reserved-evaluation) the detector still missed seven blocks and retained 114 extras.
- On the academy sections, six terrain corrections in three groups preserved every labeled building block. The corrected guide reopened offline with all 9,527,516 decisions and 251 material totals intact. The walkthrough checked the 251 item and 93 resource rows, both scopes, a layer cut, measuring, renaming and deletion. Repeated use covered 36 visits from the map and 96 cycles with the saved guide.
- The [Java 1.21 comparison](../../tests/browser/java-world.cjs) returned identical crop bytes from the folder and ZIP. All 279 sampled states had models. With both inputs disconnected, the volume, selection, 98 item rows, 52 raw resource rows and one notice matched. Across the 19 original saves the total was 3,414 sampled states and 805 decorations with no missing models.
- The reviewer then ran all 64 scripts and the academy Java 1.21 check 20 times on the same build. All 1,300 passed without a retry. Four scripts ran at once. Across those 20 academy runs the median preview took 375.5 ms in Chrome and 433 ms including automation and polling.

#### Comparison with 1.0

Repeated the [1.0 protocol](archive/08-performance.md#measurements-after-review) on the quiet Mac. Checked layer picks first. Used the same optimized build as the browser checks, Chrome 159.0.8154.113, Metal 3 and an M1 Max with 32 GiB. Three fresh starts per row. Preview times run from Continue to the frame after GPU completion. Each row pools 525 orbit intervals and 420 loaded layer changes.

| Scene | Median preview ms, 1.0 / current | Current orbit FPS | Longest layer change | Peak MiB, server / renderers / GPU |
| --- | ---: | ---: | ---: | ---: |
| Academy 1280 × 840 at 1× | 299 / 299 | 60.003 | 35.3 ms | 92 / 425 / 118 |
| Solid 1280 × 840 at 1× | 215 / 231 | 60.008 | 35.3 ms | 37 / 396 / 122 |
| Academy 1280 × 840 at 2× | 298 / 314 | 59.993 | 35.7 ms | 92 / 426 / 116 |
| Academy 1920 × 1200 at 2× | 297 / 314 | 59.976 | 36.0 ms | 92 / 432 / 121 |

- The first academy preview during the private checks took 446 ms with four scripts running at once. Alone at 1× it took 313, 298 and 299 ms. The two Retina medians rose by about one frame since [M10](10-selection.md#speed-and-memory).
- At 1× the academy map went from 198 to 213 ms and the solid preview from 215 to 231 ms. Both changes were already present in M10. Since 1.0, the client grew from 7.03 to 7.97 MB of Wasm. On the standard academy crop the time between receiving the crop and requesting models rose from 36 to 43 ms. Three starts cannot isolate the cause.
- All 1,680 layer changes showed the correct layer within 36 ms without allocating another vertex buffer. Five of 12 orbits averaged below the strict 60 FPS target, the same count as in 1.0. They ranged from 59.971 to 60.012 FPS across all 12. The longest of 2,100 frame intervals took 22.9 ms.

The independent reviewer checked the results against the scripts and the [1.0 measurements](archive/08-performance.md#measurements-after-review), confirmed both conditions and approved closing M12.

The [local packaging scope](#release-scope) is complete. The [owner’s release checks](../mac.md#future-distribution-by-the-owner) still include testing on macOS 26.0, signing with Developer ID, notarizing and opening a quarantined copy on a clean Mac.
