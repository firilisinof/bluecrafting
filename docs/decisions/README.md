# Decision record

These are accepted product and engineering decisions. Each ID is stable. When a decision changes, add the replacement, link the old ID and mark it superseded. Keep implementation status in the [roadmap](../roadmap.md).

## D01. Run entirely on the player's Mac

Serve the app on loopback only. Support offline use after setup. The player explicitly withdrew mobile access and hosting. Earlier plans for the Pi, network sharing and phone performance are superseded. Neither a network-facing development server nor a remote asset service belongs in the default workflow. [D21](#d21-ship-a-mac-app) puts this local app in its own window.

## D02. Use a Rust Cargo workspace

Compile Leptos to WebAssembly for the browser. Use Axum for local file access, processing and the API. Use SQLx with SQLite for the library. Share Rust domain types between native and browser builds. This replaces the early TypeScript stack and keeps world processing outside the browser's interaction loop.

## D03. Use wgpu directly

Render the map and 3D geometry with wgpu and WGSL. [D10](#d10-inspect-layers-in-3d-only) supersedes the original 2D layer grid. The views can share textures, selection state and coordinates. The team takes responsibility for camera controls, picking, mesh generation and invalidation. No Bevy, Vello or separate WebGL fallback is planned. Confirm device support and performance during development.

## D04. Start with vanilla Java 1.21

Open the academy's original world directly. Adapt the relevant Deepslate concepts in Rust, with fastanvil and fastnbt for the lower layers. Read a local client JAR for assets and recipes. Keep game data separate from source code. Detect unsupported versions explicitly. Revisit 26.1 and later only if needed. The installed game version does not change the supported import format. [D18](#d18-support-java-versions-after-121) extends the supported versions.

## D05. Preserve the selected volume

Use a compressed, versioned blueprint file alongside SQLite metadata. Preserve original data inside the selected volume, including excluded terrain. This costs disk space but allows corrections after the original world is gone. Store suggestions and manual corrections separately. [D13](#d13-defer-named-parts) defers the original plan for named selections. Render meshes and computed counts are replaceable.

## D06. Give the player final control

Propose the main structure using heuristics. Include ambiguous areas by default and highlight them for review. [D12](#d12-keep-the-original-position-and-orientation) withdraws repositioning and [D13](#d13-defer-named-parts) defers substructures, both originally part of this decision.

## D07. Count supplies for survival

Show placed items and raw gathering requirements. Respect recipe yields, batch rounding, intermediate leftovers and fuel. Do not track player progress or simulate gameplay. [D15](#d15-show-raw-totals-from-default-recipes) supersedes configurable recipes and inspectable assumptions.

## D08. Prototype the interface in Figma during development

The product owner approved the [library, extractor and viewer layouts](../specifications/user-interface.md) from the M00 Figma MCP work on 2026-12-27. Use the reviewed controls and flows. Earlier layouts were exploratory. Styling, theme, shortcuts and transitions remain open.

## D09. Track work in the repository

Use the [agent guide](../README.md), roadmap, specifications and individual milestone records. Keep tasks, acceptance criteria and verification evidence together so the next agent can resume from the working tree. Treat the academy as a private benchmark throughout development.

## D10. Inspect layers in 3D only

Drop the 2D layer grid from the viewer. After comparing prototypes, the product owner found that it adds little to the 3D cutaway. The viewer keeps two views, the complete model and 3D layers. This supersedes the grid in D03 and withdraws M03.4. The top-down map for finding a build is unaffected. The player reads orientation by rotating the camera, so the model needs no extra direction marks.

## D11. Use one large canvas for the viewer

The build fills the window. The inspected block is labeled in place. Materials open on demand. The product owner chose this over fixed side panels and a split 3D and grid view. See the [viewer layout](../specifications/user-interface.md#viewer-layout).

## D12. Keep the original position and orientation

A saved build keeps the position and orientation it had in the source world. The player cannot choose an anchor, enter destination coordinates or rotate the plan, and the viewer shows no coordinates. The camera still orbits freely. This supersedes repositioning in D06 and withdraws M08.1 and M08.2. Source coordinates remain stored, and the map and crop tools still use them.

## D13. Defer named parts

Leave named substructures out of this release. The product owner did not like how the prototype represented them and may return to the idea with a different design. This defers M05.3 and M05.4 and the substructures in D06. Until then, a smaller build needs its own extraction. Shared walls between parts no longer affect material totals.

## D14. Show only what the player needs in the viewer

- The inspected block shows only its name. The app keeps the Minecraft identifier internally.
- Each material shows a 3D block icon, its name and one total. There are no stack breakdowns or block count summaries.
- A slider with Previous and Next buttons changes the layer, because a build can have too many layers for numbered buttons.
- The current layer and total sit in their own block at the bottom right, as in "Layer 4 of 6", without a Y coordinate.
- There is no compass, view caption or build size. The library shows the build size.
- The build name is editable in the top bar, with a pencil icon as the cue.

## D15. Show raw totals from default recipes

The Raw resources tab lists each resource with an icon, a name and a total. The app calculates with the most commonly used recipe, even when another costs less, and does not show or offer recipes, steps, leftovers or fuel labels. The product owner wants the app to give the answer without explaining it. This supersedes the configurable recipes and inspectable assumptions in D07.

As a working rule, prefer the crafting table over the stonecutter and use the furnace where an item needs smelting. The rule keeps the choice predictable, since the game data does not record which recipe is most used.

## D16. Open, extract and revisit a build

The [approved flow](../specifications/user-interface.md#library-and-extractor-layout) starts with one action, Open a world. Cancel returns to the previous screen. The player chooses a footprint and heights on the map, then reviews the selection in 3D. Hatching marks uncertainty. Terrain reveals excluded blocks without adding them. Saving a nonempty selection opens the viewer.

Keep the viewer focused on building. Put occupied dimensions in the library in X × Z × Y order. Opening a card goes to the viewer. Edit returns to the extractor with the saved crop, even without the source. Delete needs confirmation. Use leading icons on Open a world, the extractor tools, Terrain and the viewer's view and tool buttons.

## D17. Give the app the feel of a physical blueprint

Lucas described the visual direction on 2026-12-27, relayed in review note 11.

> One thing to be in mind that was not discussed. The app should feel like working with blueprints (skeuomorphism, blueprint grids). When feasible, revamp the interface colors, design, background, etc. I would like the pages to have a blue-ish texture with dithered images and grainy gradients. This calls for a very creative effort, use the tools that most professionals would use to create this.

Lucas clarified the grid and review criteria in two follow-up messages, relayed in note 12.

> The background should not have a grid (this confuses the users about editor grid (which you should add to indicate the current layer).

> When designing the interface, UI and user experience check these 20 common signs of bad design

Keep the blue paper free of grids. In Layers, draw one horizontal plane at the base of the active layer, with a square per block and a two-block margin. Move it with the cut. It never takes a pick. This keeps D10 and D11 in effect. There is still just one 3D canvas.

Lucas clarified the treatment of blocks and paper in notes 13 and 15.

> All Minecraft-related should render the original Minecraft block instead of a colored blueprint-ish. This is allowed for the transparent mode to visualize the layers.

> Apply dithering to the background of the app.

Keep the original look of blocks in the map, thumbnails, complete model, extractor, active layer and material icons. Only see-through lower layers may take on a blueprint tint. Put red pencil hatching over the original textures of blocks marked for removal. Use a neutral shade outside the map selection.

Keep local vanilla textures on by default. [M03.2](../milestones/archive/03-rendering.md#tasks) also specifies a simplified view for reading complex shapes. Make it an optional display setting. It averages each original texture in its own colors, with the same geometry and transparent gaps.

Use a fixed dithered blue background behind every screen, including the 3D canvas. First launch shows only the button on that background. Ship fonts and paper locally with permission for redistribution. Review each screen against the [design checks](../specifications/user-interface.md#visual-review) before closing its milestone.

Lucas added a design review requirement in note 16.

> https://www.paralect.com/blog/signs-of-ai-slop-in-design Read these signs and try avoiding them in the prototype. Enforce these rules to the other agents.

The [visual review](../specifications/user-interface.md#visual-review) applies to each screen change. Use flat, filled surfaces. Reserve outlines for fields, focus and selections. Check actual app screenshots at the milestone gate.

## D18. Support Java versions after 1.21

The product owner chose this on 2026-12-28 as the first work after 1.0. Only Java 1.21 worlds opened in 1.0, which shuts out most players. This extends [D04](#d04-start-with-vanilla-java-121). Reading stays local and read-only. A version the app has not been checked against is refused with a message that names it.

## D19. Start the crop at the building

Outlining a footprint must not select everything down to the bottom of the world. The app proposes heights from the terrain and blocks inside the outline, and the player can still type any height. The product owner reported the old default on 2026-12-28 after testing it. See the [baseline](../milestones/10-selection.md#baseline).

## D20. Make terrain detection and the wand precise

The product owner found both too naive in 1.0. They need to be more precise and more useful. Judge them against labeled buildings and against how many corrections a player still has to make. The rules in the [extraction specification](../specifications/extraction.md#terrain-detection) describe 1.0 and can be replaced. [D06](#d06-give-the-player-final-control) still holds, so manual decisions always win.

## D21. Ship a Mac app

Package the app with Tauri and support installing it with Homebrew and with Nix. The product owner chose all three on 2026-12-28. This changes how the player launches the app. [D01](#d01-run-entirely-on-the-players-mac) still applies, so everything runs on the player's Mac and works offline after setup. `./run.sh` stays for development.

For this milestone, prepare and verify both packages locally. Public distribution, signing and notarization are separate release steps.

## D22. License under MIT

The code uses the [MIT license](../../LICENSE) since 2026-12-28. The Barlow font and the code adapted from Deepslate keep their own notices. Check the license of each new dependency, icon, font or data file before adding it.

## D23. Name the app Bluecrafting

The project uses Bluecrafting from 2026-12-28. Describe it as a building guide for Minecraft Java. Keep the product name separate from the game name and retain the unofficial product notice. Use the same name for the executable, packages, launcher, environment variables and local API headers. A blueprint is a saved guide. Existing libraries, `.mcbp` files, game caches and save locations stay compatible with version 1.0.

## D24. Measure the tests and check every push

The product owner approved this on 2026-12-28. Judge the tests by four [targets](../milestones/13-reliable-tests.md#targets), which are coverage, deliberate bugs caught, flaky tests and check time. Run the checks on GitHub for every push. Tests that need a private world or the official game files stay on the player's Mac.

GitHub may build a release and leave it as a draft. Only the product owner publishes it. The app itself stays local under [D01](#d01-run-entirely-on-the-players-mac).
