# Architecture

One local application serves a desktop browser. The accepted stack is recorded in [D01 through D05](decisions/README.md). This document describes the intended architecture. Check the [roadmap](roadmap.md) for what exists.

## Runtime boundaries

| Component | Owns | Receives or returns |
| --- | --- | --- |
| Leptos client, compiled to WebAssembly | Navigation, tools, camera, visible layer, preview, undo and redo | User intent, view state and bounded requests |
| wgpu and WGSL | Map drawing, 2D grid, 3D surfaces, highlights and picking | Visible sections, textures and selection state |
| Axum, native Rust | Local assets, API, source handles, jobs and library writes | Validated inputs, progress, diagnostics and results |
| Native workers | Region decoding, terrain estimates, material totals and crafting | Cancelable work on a particular selection revision |
| SQLx and SQLite | Searchable library metadata and references to saved revisions | Short local reads, writes and migrations |
| Local files | Compressed blueprint data and disposable caches | A recoverable crop plus extraction decisions |

The browser handles immediate selection feedback. The server validates committed edits and computes totals against the same revision. The browser never infers the selection from visible triangles. The source save stays read-only.

## Proposed workspace boundaries

Use one Cargo workspace. Start with the smallest useful crates and split further when their interfaces stabilize. This is a suggested layout for M00.

| Path | Responsibility |
| --- | --- |
| `apps/web/` | [Leptos client-side app](https://book.leptos.dev/deployment/csr.html) and browser input |
| `apps/server/` | [Axum](https://docs.rs/axum/latest/axum/), background jobs, [SQLx](https://github.com/transact-rs/sqlx), migrations and local storage |
| `crates/blueprint/` | Coordinates, block identities, volume bounds, selection sets, transforms and shared messages |
| `crates/minecraft/` | Version-specific world decoding, JAR resource resolution and normalized game data |
| `crates/extraction/` | Membership rules, editing operations, connectivity and terrain heuristics |
| `crates/materials/` | Item mapping, alternatives, batching, fuel and leftovers |
| `crates/renderer/` | [wgpu](https://wgpu.rs/) resources, geometry, 2D passes, picking and WGSL shaders |
| `docs/` | Agent instructions, specifications, decisions and progress |

Keep shared data and math independent of the browser, filesystem, graphics device and database. Keep SQLx, native file access and archive decoding out of the browser build. Share selection semantics across the preview and saved result. Use the same coordinate transforms in inspection and rendering.

## Single-command startup

Build the client and serve its assets and the API from the same Axum origin. Provide one documented local launch command during M00. Bind explicitly to loopback, including development listeners. Reject unexpected origins for state-changing requests. Restrict filesystem access to chosen inputs and application storage. No arbitrary path API, externally hosted fonts, analytics or runtime network dependencies.

[WebGPU requires a secure context](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API). Browsers treat [localhost and loopback addresses](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Secure_Contexts) as potentially trustworthy. Detect actual adapter and device availability at startup. Show a useful diagnostic if initialization fails. Verify operation offline after importing local assets. A Figma prototype is a development artifact and never a runtime dependency.

## Data flow

1. **Setup and discovery.** Read a local client JAR as data. Cache the relevant vanilla resources by version. Open a folder or ZIP and return world metadata plus a handle. Stream [map tiles](specifications/world-import.md) around the requested location.
2. **Crop and edit.** Decode intersecting sections, retain full block states and return bounded data for the viewport. Compute [suggestions](specifications/extraction.md) separately. Edits update membership without rewriting the source. Keep undoable changes distinct from transient visibility.
3. **Save and reopen.** Store the [versioned blueprint](specifications/blueprint-format.md) and library record. A project must reopen without the input world. Keep game resources in a separate local cache.
4. **Inspect and count.** The [renderer](specifications/rendering.md) uses only the necessary working set. The [material engine](specifications/materials.md) uses the full requested selection. Clipping, zoom and camera movement do not change quantities. Choosing a layer as the counting scope does.
5. **Reposition.** Apply a single anchor and rotation to the parent and active parts. Transform coordinates and directions together. Do not overwrite the saved source blocks.

## Candidate processing contract

- Give expensive work an ID, input revision, progress, cancellation and explicit terminal result. Keep CPU-heavy jobs off the async request loop. Bound concurrency and memory. Cancel obsolete work or ignore results for superseded inputs.
- Index and decode incrementally. Send compact world sections or tiles on demand. Avoid allocating an object or issuing a draw call for every block in the world.
- Identify a count request by selection revision, active parts, layer scope, recipe configuration and game data version. A stale result cannot replace a newer selection's counts.
- Atomically publish complete saves. Rebuild derived caches when their inputs or format change. Missing data must be distinguishable from air.

The exact crate split, transfer encoding, chunk cache budget and job protocol are implementation choices. Record measured trade-offs during the [milestones](roadmap.md).
