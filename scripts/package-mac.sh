#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

./scripts/build-mac.sh --check
python3 scripts/package_mac.py
python3 tests/test_package.py
