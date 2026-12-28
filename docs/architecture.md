# Architecture

Bluecrafting serves the same local client in a desktop browser or a Mac window. See [D01 through D05](decisions/README.md) for the stack and the [roadmap](roadmap.md) for verification.

## Runtime boundaries

| Component | Owns | Receives or returns |
| --- | --- | --- |
| Tauri and AppKit | Mac window, menu, close confirmation and file choosers | Local document URL, selected files and quit requests |
| Leptos client, compiled to WebAssembly | Navigation, tools, camera, visible layer, preview, undo and redo | User intent, view state and bounded requests |
| wgpu and WGSL | Map drawing, 3D surfaces, highlights and picking | Visible sections, textures and selection state |
| Axum, native Rust | Local assets, API, source handles, jobs and library writes | Validated inputs, progress, diagnostics and results |
| Native workers | Region decoding, terrain estimates, material totals and crafting | Cancelable work on a particular selection revision |
| SQLx and SQLite | Searchable library metadata and references to saved revisions | Schema initialization and local reads and writes |
| Local files | Compressed blueprint data and disposable caches | A recoverable crop plus extraction decisions |

The browser handles immediate selection feedback. The server validates committed edits and computes totals against the same revision. The browser never infers the selection from visible triangles. The source save stays read-only.

## Workspace boundaries

One Cargo workspace builds the Mac app, web client, development server and five shared libraries. The client and server share the volume and selection formats.

| Path | Responsibility |
| --- | --- |
| `apps/mac/` | [Tauri](https://v2.tauri.app/) window and native Mac dialogs |
| `apps/web/` | [Leptos client-side app](https://book.leptos.dev/deployment/csr.html) and browser input |
| `apps/server/` | [Axum](https://docs.rs/axum/latest/axum/), background jobs, [SQLx](https://github.com/transact-rs/sqlx), library schema and local storage |
| `crates/blueprint/` | Coordinates, block identities, volume bounds, selection sets and shared messages |
| `crates/minecraft/` | Version-specific world decoding, JAR resource resolution and normalized game data |
| `crates/extraction/` | Membership rules, editing operations, connectivity and terrain heuristics |
| `crates/materials/` | Item mapping, default recipes, batching, fuel and leftovers |
| `crates/renderer/` | [wgpu](https://wgpu.rs/) resources, geometry, map drawing, picking and WGSL shaders |
| `docs/` | Agent instructions, specifications, decisions and progress |

Shared data and math are independent of the browser, filesystem, graphics device and database. The native server owns SQLx, file access and archive decoding. Rust in the browser handles camera movement, picking, tool previews and the undo history. Inspection and rendering use the same positions.

## Single-command startup

After [source setup](../README.md#build-from-source), `./run.sh` builds the optimized Wasm client and native server offline, generates the bindings and starts Axum on `127.0.0.1:4317`. The app serves its own fonts, icons, scripts, Wasm and API. It rejects unexpected hosts, cross-site requests and writes without a matching origin. The browser handles opaque IDs. The native macOS picker or an explicit launch-time setting supplies input paths.

[WebGPU requires a secure context](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API). Browsers treat [localhost and loopback addresses](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Secure_Contexts) as potentially trustworthy. The map and 3D views check the adapter and device as they open. The library remains available without WebGPU.

### Mac window

[The local build](../scripts/build-mac.sh) compiles the client and the [Tauri shell](../apps/mac/src/window.rs). The [bundler](../scripts/bundle_mac.py) takes the version from the Cargo workspace and the app identity and minimum system from [Tauri configuration](../apps/mac/tauri.conf.json). The executable reads the two generated web files from its own bundle. Everything else the page needs is in the executable. No build tool runs at launch.

The window accepts one navigation to its own document. It rejects reloads, new windows and downloads. It has no Tauri command permissions. AppKit opens [native sheets](../apps/mac/src/dialogs.m) on the main thread. A server worker waits for the choice or cancellation. The web client never receives the chosen path.

The [application delegate](../apps/mac/src/dialogs.m) defers quitting while WebKit checks for unsaved edits, new selections and renames. Closing the window, quitting the app and ending a login session share this check. A missing reply after four seconds requires explicit confirmation. The delegate answers AppKit once and forwards other delegate messages to Tauri.

If WebKit loses the page process, the [window](../apps/mac/src/window.rs) cancels the page’s open worlds and offers Reopen or Quit. Only Reopen permits one more navigation to the original document. The in-process server, port, credential and library lock stay in place.

### Mac server

The [server library](../apps/server/src/lib.rs) binds an IPv4 loopback socket before the Mac window opens. The operating system chooses the port. The listener lives inside the app, so exiting the process closes it. An exclusive file lock prevents a second server from opening the same library. Both launch modes keep the lock for the lifetime of the server.

The [desktop request checks](../apps/server/src/access.rs) require the numeric host and actual port. Changes require the same origin. A fresh random value in the window’s custom User-Agent covers even the first document and its subresources. This keeps unrelated local programs from using the API just by finding the port. It cannot protect against code that can already read the app’s memory. The page can load scripts and connect only to its own origin. Responses are uncached and no request supplies a filesystem path.

### Library import

Only the desktop router can request a [library import](../apps/server/src/library/import.rs). The player chooses the source in a native folder dialog. The server checks the application lock and, on Unix, asks the system about SQLite locks held by older versions. It refuses an active library. Keep the old app closed until import finishes.

The [snapshot](../apps/server/src/library/import/snapshot.rs) copies the database and [SQLite write-ahead log](https://sqlite.org/howtocorrupt.html#backup_or_restore_while_a_transaction_is_active) into a private temporary directory. SQLite runs recovery and a consistency check there. The importer checks file sizes and modification times again before publishing. It only reads regular files and leaves shared memory, lock files and unrelated data behind.

Existing IDs win, including local renames and edits. The importer validates new crops, regenerates their thumbnails from bounded pixels and stages game caches for supported releases. Each new immutable file reaches disk before one SQLite transaction publishes the cards. A retry skips IDs that already committed. A failed thumbnail leaves a usable card without a picture.

After the player confirms a folder, the worker finishes the copy and refreshes the game cache even if WebKit drops its request. During an import, `GET /api/builds` returns HTTP 202. A [reopened library](../apps/web/src/library.rs) displays a copying message and asks again every 300 ms. It shows the committed cards when the worker finishes. An unsuccessful copy leaves the existing cards available.

The importer retains a second hard link to each new blueprint in its private staging directory until commit. At startup, after locking the destination, [recovery](../apps/server/src/library/import/recovery.rs) recognizes marked staging directories. It removes a published blueprint only if the device and inode match the staging link and the database has no reference to that revision. Committed builds and completed game caches survive a crash.

## Data flow

1. **Discovery.** [Open a world](specifications/user-interface.md#library-and-extractor-layout) reads a folder or ZIP. The server returns world metadata and an ID. The browser requests [tiles](specifications/world-import.md) around the chosen location. The map works without a JAR.
2. **Crop and edit.** The server first [estimates heights](specifications/extraction.md#propose-heights) in tiles up to 128 × 128 columns, reading the full height of one tile at a time. Only the accepted crop retains full block states. The first 3D preview needs a local client JAR or a game cache for the world’s exact Java version. The server reads this archive as data. It computes [terrain suggestions](specifications/extraction.md) separately. Edits change membership. Revealing terrain changes only the view.
3. **Save and reopen.** The server writes the [versioned blueprint](specifications/blueprint-format.md) and library record. Reopening restores the entire crop, including excluded blocks, without the input world. The game cache supplies models, textures and recipes.
4. **Inspect and count.** The [renderer](specifications/rendering.md) draws the current view. The [material engine](specifications/materials.md) counts the full requested selection. Camera movement, clipping and dimming leave the quantities unchanged. Choosing a layer as the counting scope restricts the report to that layer.

## Jobs and revisions

- The [world service](../apps/server/src/worlds.rs) allows four open jobs, including reopened guides. A pending import has a separate ID so Cancel can return to the previous map. Each tab has one five-minute timer that contacts only its active job. Returning to the library releases the job. The browser also requests cleanup on page exit. The server checks once a minute for abandoned jobs and expires ready jobs after an hour of inactivity.
- A new crop supersedes the earlier revision of the same job. Selection edits have a separate increasing sequence number. The server validates the decisions against the retained volume and original footprint. Each terrain pass returns a proposal. A canceled or stale pass cannot replace a newer selection.
- A materials request uses the current volume, selection, game data and requested layer or whole build. A single report contains both sets of quantities. The server checks for a changed selection during counting and the browser discards superseded replies.
- Saving checks the selection sequence and the saved build's edit token. The [file and database publication order](specifications/blueprint-format.md#library-publication) keeps the last committed version readable across an interruption. A restart ends active jobs and their unsaved drafts.

## Resource limits

The server runs decoding and counting on blocking workers. Six shared permits limit concurrent tile, height suggestion, crop, model, selection validation and counting work. Up to two terrain passes can run separately. Each source caches up to 24 recently used region files with a combined byte budget of 96 MiB. Active reads can hold references after eviction.

The map issues up to five tile requests at a time and keeps up to 1,024 uploaded tiles with surface heights. Previewing a crop transfers compact sections and their palette, the selection and the models needed for that volume. The model and icon packets declare the exact length of their texture pixels. The browser checks that length before allocating face data, so a transfer missing even a complete texture row fails. These packets are local to the session. Saved builds contain no texture data. The browser builds [spatial meshes and layer ranges](specifications/rendering.md#rendering-strategy). The [release measurements](milestones/archive/08-performance.md#evidence) include repeated visits, edits and changes of layer.

Each preview detail must match a selection key and anchor from the crop. A sign shares the key of its block. A free item frame at the same position keeps its own key. The server may omit a detail that has no visible faces. The [packet decoder](../crates/blueprint/src/models.rs) checks the pairs once per packet and rejects extra copies.

The local game cache lives beside the library under `cache/`. Each file name includes the numeric data version and cache format, for example `java-3953-v1.pack`. The loader checks the embedded release ID and data version on both import and restart. A missing, unreadable or mismatched cache prompts for the matching client JAR on the next 3D preview.

The server takes the Java version from world discovery or the saved build header. That version determines the data for models and materials. The browser requests game setup and icons by data version. Keep up to four versions loaded, evicting the least recently used idle cache first. Never evict an active import. The server assigns a new ID to each loaded asset set. The browser reuses item pictures within that session and clears them when the ID changes or their encoded size exceeds 8 MiB at the next model load.
