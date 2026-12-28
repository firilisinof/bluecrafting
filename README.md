# Minecraft Blueprints

A local desktop browser app for turning Minecraft Java worlds into building guides. Development is in progress. See the [milestone plan](docs/roadmap.md) and [agent guide](docs/README.md).

## Set up once

Use macOS, Rust stable with Cargo, the Xcode command line tools (`xcode-select --install`) and a browser with WebGPU support. The build compiles SQLite and a small native AppKit picker. Install the WebAssembly target and the CLI version that matches `wasm-bindgen` in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version '=0.2.131' --bin wasm-bindgen --locked
cargo fetch --locked
```

## Run locally

```sh
./run.sh
```

The script builds the optimized client and server offline, generates the browser bindings and starts Axum. Open [http://127.0.0.1:4317](http://127.0.0.1:4317) and stop the process with Ctrl+C. The listener binds to IPv4 loopback only.

Local files live in `data/` by default. To use a temporary library, run the following from the repository root after setup.

```sh
BLUEPRINTS_DATA_DIR="$(mktemp -d)" ./run.sh
```

## Open a Java 1.21 world

Click **Open a world**. Choose a folder or ZIP containing `level.dat` beside `region/`. Enclosing folders work. If several saves match, choose one. The app reads the Overworld in place. It never runs archive contents. Java 1.21 means data version 3953, not 1.21.1 or later.

- Shift-drag or right-drag to pan. Scroll to zoom at the cursor. Enter signed coordinates such as `-17, -65` in the X, Z field and press Return. Spawn takes you back.
- Drag a rectangle to select blocks, or click for one column. Both corner blocks and both heights count. Edit Bottom and Top between -64 and 319. The dimensions show width × depth × height. Select at most 64 million positions across 4,096 chunks.
- For a nonrectangular outline, click **Polygon** and choose at least three corners. **Undo point** removes the last one. Continue closes the shape. Blocks with centers on an edge count. Zoom in to see which cells are shaded. The crop keeps the surrounding rectangle for later additions.
- **Detect terrain** suggests a build inside the crop. Uncheck it or choose **Skip** to start with the full selection. Use **Terrain options** in the editor to run it again or clear its suggestions. You can orbit, pan and zoom during detection. Cancel keeps the previous result. Manual changes survive either choice.
- Continue opens the 3D preview. Drag to orbit, Shift-drag to pan and scroll to zoom. Click a block to inspect it. Zoom in and drag to turn around that block. Fit resets the camera. Back restores the map and your outline.
- **Preview** opens the viewer on the same canvas. Switch between **Complete model** and **Layers**. Drag or click the slider, use the arrow keys or step with Previous and Next. Layer 1 is the bottom of the crop. View options can dim or hide lower layers, reset the camera or simplify the original texture colors. Back returns to editing.
- **Inspect** shows the name beside the selected block. **Measure** takes two clicks. On a straight line the first number includes both endpoints and the second counts blocks between them. Diagonals use center distance. Click empty space or press Escape to clear.
- Open **Materials** for the selected layer or the whole build. It starts with the scope matching your current view. Scope stays independent once you choose it. Only included positions count, even when hidden behind other blocks.
- **Blocks** lists what to place. **Raw resources** estimates what to gather from scratch using the [default recipes](docs/specifications/materials.md#choosing-a-conversion). A `?` means there is no known conversion for that item. The whole build can use fewer resources than the layers counted separately because a batch can supply several layers.
- Switch tabs with a click or use Left and Right when a tab has focus. Tab moves into the list for scrolling. Escape closes Materials.
- **Incomplete totals** flags unknown items, survival limits and split objects. Click **Find** to see a block on its layer, then **Next** for another match. On the Blocks tab, expand **Placement notes** for water sources, flowing cells and objects placed on a lower layer.
- Unexplored areas show the blue paper. Hatching and a warning indicate unreadable chunks. The lower left reports the surface height or missing terrain. Return to the library to open a different save.
- For repeatable local tests, set `BLUEPRINTS_WORLD` to an existing folder or ZIP before starting the server. This replaces the picker for Open a world until the server restarts without it.

### Choose the game files

The map works without installed game files. On the first 3D preview, click **Choose its file** and select the Java 1.21 client JAR. A standard macOS launcher location is `~/Library/Application Support/minecraft/versions/1.21/1.21.jar`. Use Command-Shift-G in the picker to enter a path.

The app reads the version from the archive and stores the game data it needs under `data/cache/`. It never launches the JAR. After setup you can reopen previews offline without the original JAR. Set `BLUEPRINTS_JAR` before launch to provide the file for local tests. Click **Choose its file** as usual.

## Save and reopen a build

Zoom in to see short gold strokes along the edges of uncertain blocks. They still count toward the build. Click one to inspect it. Under **View options**, choose a **Cross section** along X, Y or Z. Enter a coordinate or move the slider. **Show below** keeps lower blocks in view under a Y section. Close the section with ×.

Choose **Remove** to exclude blocks, or **Add** to bring them back. **Terrain** shows excluded blocks with red pencil marks. Add turns Terrain on. While a tool is active, right-drag to orbit and Shift-drag to pan.

- **Wand** previews connected blocks. In **Wand options** choose which properties must match, the directions and the block limit. If more blocks match, increase the limit or keep the smaller selection.
- **Brush** edits the visible blocks or decorations along a click or drag. Release to finish a stroke. Escape cancels it.
- **Box** takes two corner clicks or a drag. In **Box options** you can enter the two X, Y, Z positions or use the full range. The selection includes blocks between the corners, even behind the surface.
- Use the active tool's **Material filter** to limit changes to one block type. **Clear override** returns a block to its suggestion. With Wand or Box check the outline and count, then choose **Apply** or **Cancel**.

**Undo** reverses one stroke or operation. **Redo** restores it. Use Command-Z and Command-Shift-Z, or Control in place of Command. Press Escape to cancel a selection, then again to return to inspection. If you remove everything, add something back before saving.

**Preview** lets you check the guide and totals, then go back to editing. **Save** opens the saved viewer. Use the pencil beside the name to rename a build. Press Return or click **Save** in the name field to accept the change. Escape or **Cancel** keeps the old name. Renaming a saved build takes effect immediately. If the graphics device fails while you are working, **Retry preview** rebuilds the drawing from memory. You can also choose **Save without thumbnail** to keep edits if the device stays unavailable. Open the saved name to view the build once WebGPU works again. If you leave with unsaved edits, choose **Cancel** to keep working or **Discard** to leave.

Select **Library** to search by name. Each card shows the width × depth × height of the included build. Click its picture or name to view the guide. The card menu offers **Edit**, **Rename** and **Delete**. Edit brings back the entire crop, including excluded blocks, even when the original world is unavailable. Deletion requires confirmation and leaves the world alone. If another tab changed or deleted the build, **Save a copy** keeps your draft as a separate build.

Save changes before closing the tab or stopping the local server. A server restart ends the editing session. Reopen the last saved version from the library.

Stop the server before backing up the whole `data/` directory, or the directory you set with `BLUEPRINTS_DATA_DIR`. Keep the SQLite database, blueprint files and game cache together. A damaged or missing file leaves a warning on its card. Other cards still work. To recover a backup, stop the server and point `BLUEPRINTS_DATA_DIR` at a separate copy of the complete backup.

## Check terrain detection

```sh
cargo run --locked -p minecraft --bin terrain_probe
cargo test --locked -p minecraft --bin terrain_probe same_floor -- --nocapture
```

The first command writes a synthetic Java 1.21 region to memory, reads it back and compares a tentative terrain rule with hand-labeled blocks. It reports missed construction and retained terrain separately. It needs no game files. The second command checks the current detector on the same labels at three different origins, including across chunk and section boundaries.

## Verify

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p blueprints-web -p renderer -- -D warnings
```

With the app running, `curl --fail http://127.0.0.1:4317/api/status` should return a version number. Check the browser network panel for local requests only. See [verification](docs/verification.md) for the full plan.
