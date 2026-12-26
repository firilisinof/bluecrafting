# Minecraft Blueprints

A local desktop browser app for turning Minecraft Java worlds into building guides. Development is in progress. See the [milestone plan](docs/roadmap.md) and [agent guide](docs/README.md).

## Set up once

Use Rust stable with Cargo, a C compiler and a browser with WebGPU support. The SQLite library builds from source. Install the WebAssembly target and the CLI version that matches `wasm-bindgen` in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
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

## Verify

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p blueprints-web -- -D warnings
```

With the app running, `curl --fail http://127.0.0.1:4317/api/status` should return a version number. Check the browser network panel for local requests only. See [verification](docs/verification.md) for the full plan.
