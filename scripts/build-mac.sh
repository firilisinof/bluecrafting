#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

if [ "$(uname -s)" != Darwin ]; then
    echo "Build the Mac app on macOS." >&2
    exit 1
fi
if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != "--check" ]; }; then
    echo "Usage: ./scripts/build-mac.sh [--check]" >&2
    exit 2
fi

# keep developer paths out of panic messages in both the executable and the Wasm
separator=$(printf '\037')
flags=${CARGO_ENCODED_RUSTFLAGS:-$(printf '%s' "${RUSTFLAGS:-}" | tr ' ' '\037')}
for path in "$PWD" "${CARGO_HOME:-$HOME/.cargo}" "$HOME"; do
    flags="${flags}${flags:+$separator}--remap-path-prefix=$path=."
done
export CARGO_ENCODED_RUSTFLAGS="$flags"

./scripts/build-web.sh target/mac
check=${1:-}
set -- --locked --offline --release --target-dir target/mac -p bluecrafting-mac
cargo build "$@"
python3 scripts/bundle_mac.py target/mac/release/bluecrafting target/mac/web target/release/bundle/macos
if [ "$check" = "--check" ]; then
    cargo clippy "$@" --all-targets -- -D warnings
    cargo test "$@"
    python3 tests/test_bundle.py
fi
