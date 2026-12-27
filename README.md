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

The script builds the Leptos client, generates the browser bindings and starts Axum. Open [http://127.0.0.1:4317](http://127.0.0.1:4317) and stop the process with Ctrl+C. The listener binds to IPv4 loopback only.

Local files live in `data/` by default. To use a fresh database and require offline builds, run the following from the repository root after setup.

```sh
BLUEPRINTS_DATA_DIR="$(mktemp -d)" CARGO_NET_OFFLINE=true ./run.sh
```

## Open a Java 1.21 world

Click **Open a world**. Choose a folder or ZIP containing `level.dat` beside `region/`. Enclosing folders work. If several saves match, choose one. The app reads the Overworld in place. It never runs archive contents. Java 1.21 means data version 3953, not 1.21.1 or later.

- Shift-drag or right-drag to pan. Scroll to zoom at the cursor. Enter signed coordinates such as `-17, -65` in the X, Z field and press Return. Spawn takes you back.
- Drag a rectangle to select blocks, or click for one column. Both corner blocks and both heights count. Edit Bottom and Top between -64 and 319. The dimensions show width × depth × height. Select at most 64 million positions across 4,096 chunks.
- Continue opens the 3D preview. Drag to orbit, Shift-drag to pan and scroll to zoom. Click a block to inspect it. Fit resets the camera. Back restores the map and your outline.
- **Preview** opens the viewer on the same canvas. Switch between **Complete model** and **Layers**. Drag or click the slider, use the arrow keys or step with Previous and Next. Layer 1 is the bottom of the crop. View options can dim or hide lower layers, reset the camera or simplify the original texture colors. Back returns to editing.
- **Inspect** shows the name beside the selected block. **Measure** takes two clicks. On a straight line the first number includes both endpoints and the second counts blocks between them. Diagonals use center distance. Click empty space or press Escape to clear.
- Open **Materials** for the selected layer or the whole build. It starts with the scope matching your current view. Scope stays independent once you choose it. Only included positions count, even when hidden behind other blocks.
- **Incomplete totals** flags unknown items, survival limits and split objects. Click **Find** to see a block on its layer, then **Next** for another match. Expand **Placement notes** for water sources, flowing cells and objects placed on a lower layer.
- Unexplored areas show the blue paper. Hatching and a warning indicate unreadable chunks. The lower left reports the surface height or missing terrain. Return to the library to open a different save.
- For repeatable local tests, set `BLUEPRINTS_WORLD` to an existing folder or ZIP before starting the server. This replaces the picker for Open a world until the server restarts without it.

### Choose the game files

The map works without installed game files. On the first 3D preview, click **Choose its file** and select the Java 1.21 client JAR. A standard macOS launcher location is `~/Library/Application Support/minecraft/versions/1.21/1.21.jar`. Use Command-Shift-G in the picker to enter a path.

The app reads the version from the archive and stores the game data it needs under `data/cache/`. It never launches the JAR. After setup you can reopen previews offline without the original JAR. Set `BLUEPRINTS_JAR` before launch to provide the file for local tests. Click **Choose its file** as usual.

## Run the terrain experiment

```sh
cargo run --locked -p minecraft --bin terrain_probe
```

This command writes a synthetic Java 1.21 region to memory, reads it back and compares a tentative terrain rule with hand-labeled blocks. It reports missed construction and retained terrain separately. It needs no game files. The original probe is independent of the map reader.

## Verify

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p blueprints-web -p renderer -- -D warnings
```

With the app running, `curl --fail http://127.0.0.1:4317/api/status` should return a version number. Check the browser network panel for local requests only. See [verification](docs/verification.md) for the full plan.
