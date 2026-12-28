#!/bin/sh
set -eu
cd "$(dirname "$0")"

if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != "--build-only" ]; }; then
    echo "Usage: ./run.sh [--build-only]" >&2
    exit 2
fi
if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "Install the wasm-bindgen CLI listed in README.md before starting." >&2
    exit 1
fi

cargo build --locked --offline --release --target-dir target --target wasm32-unknown-unknown -p bluecrafting-web
wasm-bindgen --target web --no-typescript --out-dir target/web \
    target/wasm32-unknown-unknown/release/bluecrafting_web.wasm
cargo build --locked --offline --release --target-dir target -p bluecrafting-server
if [ "$#" = 0 ]; then
    exec ./target/release/bluecrafting-server
fi
