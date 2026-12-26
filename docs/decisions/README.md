# Decision record

These are accepted product and engineering decisions. Each ID is stable. When a decision changes, add the replacement, link the old ID and mark it superseded. Keep implementation status in the [roadmap](../roadmap.md).

## D01. Run entirely on the player's Mac

Serve the app on loopback only. Support offline use after setup. The player explicitly withdrew mobile access and hosting. Earlier plans for the Pi, network sharing and phone performance are superseded. Neither a network-facing development server nor a remote asset service belongs in the default workflow.

## D02. Use a Rust Cargo workspace

Compile Leptos to WebAssembly for the browser. Use Axum for local file access, processing and the API. Use SQLx with SQLite for the library. Share Rust domain types between native and browser builds. This replaces the early TypeScript stack and keeps world processing outside the browser's interaction loop.

## D03. Use wgpu directly

Render the map and 3D geometry with wgpu and WGSL. [D10](#d10-inspect-layers-in-3d-only) supersedes the original 2D layer grid. The views can share textures, selection state and coordinates. The team takes responsibility for camera controls, picking, mesh generation and invalidation. No Bevy, Vello or separate WebGL fallback is planned. Confirm device support and performance during development.

## D04. Start with vanilla Java 1.21

Open the academy's original world directly. Adapt the relevant Deepslate concepts in Rust, with fastanvil and fastnbt for the lower layers. Read a local client JAR for assets and recipes. Keep game data separate from source code. Detect unsupported versions explicitly. Revisit 26.1 and later only if needed. The installed game version does not change the supported import format.

## D05. Preserve the selected volume

Use a compressed, versioned blueprint file alongside SQLite metadata. Preserve original data inside the selected volume, including excluded terrain. Store suggestions, manual corrections and named selections separately. This costs disk space but allows corrections after the original world is gone. Render meshes and computed counts are replaceable.

## D06. Give the player final control

Propose the main structure using heuristics. Include ambiguous areas by default and highlight them for review. Only the player creates substructures. Permit overlaps and count shared blocks once when combined. A player may reposition a guide without changing its source coordinates.

## D07. Count supplies for survival

Show placed items and configurable raw gathering requirements. Respect recipe yields, batch rounding, intermediate leftovers and fuel. Do not track player progress or simulate gameplay. Keep the recipe assumptions inspectable.

## D08. Prototype the interface in Figma during development

The library, extractor and viewer are agreed responsibilities. Use the Figma MCP for their prototypes in M00. The earlier wireframes, theme suggestions and control layouts are exploratory. The [interaction brief](../specifications/user-interface.md) leaves visual decisions open.

## D09. Track work in the repository

Use the [agent guide](../README.md), roadmap, specifications and individual milestone records. Keep tasks, acceptance criteria and verification evidence together so the next agent can resume from the working tree. Treat the academy as a private benchmark throughout development.

## D10. Inspect layers in 3D only

Drop the 2D layer grid from the viewer. After comparing prototypes, the product owner found that it adds little to the 3D cutaway. The viewer keeps two views, the complete model and 3D layers. This supersedes the grid in D03 and withdraws M03.4. The top-down map for finding a build is unaffected. Orientation and coordinates now depend on the 3D view and the inspected block's details.

## D11. Use one large canvas for the viewer

The build fills the window. Block details appear beside the inspected block. Parts and materials open on demand. The product owner chose this over fixed side panels and a split 3D and grid view. See the [viewer layout](../specifications/user-interface.md#viewer-layout).
