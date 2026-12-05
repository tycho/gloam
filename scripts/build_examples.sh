#!/usr/bin/env bash
# build_examples.sh — compile every example against its checked-in loader.
#
# The examples consume gloam output the way downstream projects do, so they
# catch generated-API breakage that the golden snapshots only record: a spec
# update that drops an extension (e.g. VK_KHR_portability_subset leaving
# vk.xml in Vulkan 1.4.370) changes the goldens without failing anything, but
# an example that calls the vanished presence flag stops compiling.
#
# Builds only; nothing is run (CI runners have no GPU).
#
#   Rust: each examples/rust/*/ is a standalone Cargo workspace; all of them
#         share one target directory so common dependencies build once.
#   C:    examples/c via CMake.  SDL3 comes from the system if a CMake
#         package is installed, otherwise it is fetched and built from source.
#
# Usage:
#   ./scripts/build_examples.sh            # Rust and C
#   ./scripts/build_examples.sh rust      # Rust only
#   ./scripts/build_examples.sh c         # C only
#
# Output goes under target/examples/ (override with EXAMPLES_BUILD_DIR).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

BUILD_DIR="${EXAMPLES_BUILD_DIR:-$ROOT/target/examples}"
WHICH="${1:-all}"

case "$WHICH" in
    all | rust | c) ;;
    *)
        echo "usage: $0 [all|rust|c]" >&2
        exit 2
        ;;
esac

if [[ "$WHICH" == all || "$WHICH" == rust ]]; then
    for manifest in examples/rust/*/Cargo.toml; do
        echo "==> cargo build ${manifest%/Cargo.toml}"
        CARGO_TARGET_DIR="$BUILD_DIR/rust" cargo build --manifest-path "$manifest"
    done
fi

if [[ "$WHICH" == all || "$WHICH" == c ]]; then
    echo "==> cmake build examples/c"
    cmake -B "$BUILD_DIR/c" -S examples/c -DCMAKE_BUILD_TYPE=Release
    cmake --build "$BUILD_DIR/c" --parallel
fi
