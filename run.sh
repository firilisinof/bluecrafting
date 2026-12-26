#!/bin/sh
set -eu
cd "$(dirname "$0")"

if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "Install the wasm-bindgen CLI listed in README.md before starting." >&2
    exit 1
fi

cargo build --locked --target-dir target --target wasm32-unknown-unknown -p blueprints-web
wasm-bindgen --target web --no-typescript --out-dir target/web \
    target/wasm32-unknown-unknown/debug/blueprints_web.wasm
exec cargo run --locked --target-dir target -p blueprints-server
