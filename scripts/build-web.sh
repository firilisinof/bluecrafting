#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "Install the wasm-bindgen CLI listed in README.md before starting." >&2
    exit 1
fi

output=${1:-target}
cargo build --locked --offline --release --target-dir "$output" --target wasm32-unknown-unknown -p bluecrafting-web
wasm-bindgen --target web --no-typescript --out-dir "$output/web" \
    "$output/wasm32-unknown-unknown/release/bluecrafting_web.wasm"
