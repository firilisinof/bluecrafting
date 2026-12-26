# Minecraft Blueprints

A local desktop browser app for turning Minecraft Java worlds into building guides. Development is in progress. See the [milestone plan](docs/roadmap.md) and [agent guide](docs/README.md).

## Set up once

Use Rust stable with Cargo, a C compiler and a browser with WebGPU support. The SQLite library builds from source. Install the WebAssembly target and the CLI version that matches `wasm-bindgen` in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version '=0.2.131' --bin wasm-bindgen --locked
cargo fetch --locked
```

## Run locally

```sh
./run.sh
```

The script builds the Leptos client, generates the browser bindings and starts Axum. Open [http://127.0.0.1:4317](http://127.0.0.1:4317) and stop the process with Ctrl+C. The header should display the SQLite version returned by the local API. The listener binds to IPv4 loopback only.

Local files live in `data/` by default. To use a fresh database and require offline builds, run the following from the repository root after setup.

```sh
BLUEPRINTS_DATA_DIR="$(mktemp -d)" CARGO_NET_OFFLINE=true ./run.sh
```

## Try the graphics experiment

The current app shows the M00 watchtower experiment. Its fixed camera, grid and coordinates help check the renderer. The [approved viewer](docs/specifications/user-interface.md#viewer-layout) uses one 3D canvas for the complete model and layers.

- Pick a stone on the tower or in the grid. The same block should light up in both views. The grid's bottom-right occupied cell on Y 9 is stone at (10, 9, 9).
- Lower the cut to Y 7. The center of the newly exposed roof and the center grid cell both select copper at (6, 7, 5).
- Pick an exposed block below the cut. The slider follows its height. An empty cell clears the selection.
- If WebGPU is unavailable, the page displays the problem and disables the slider. The local database status remains available.

## Run the terrain experiment

```sh
cargo run --locked -p minecraft --bin terrain_probe
```

This command writes a synthetic Java 1.21 region to memory, reads it back and compares a tentative terrain rule with hand-labeled blocks. It reports missed construction and retained terrain separately. It needs no game files. World import is planned for [M01](docs/milestones/01-world-import.md).

## Verify

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p blueprints-web -p renderer -- -D warnings
```

With the app running, `curl --fail http://127.0.0.1:4317/api/status` should return a version number. Check the browser network panel for local requests only. See [verification](docs/verification.md) for the full plan.
