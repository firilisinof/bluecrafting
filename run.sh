#!/bin/sh
set -eu
cd "$(dirname "$0")"

if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != "--build-only" ]; }; then
    echo "Usage: ./run.sh [--build-only]" >&2
    exit 2
fi

./scripts/build-web.sh
cargo build --locked --offline --release --target-dir target -p bluecrafting-server
if [ "$#" = 0 ]; then
    exec ./target/release/bluecrafting-server
fi
