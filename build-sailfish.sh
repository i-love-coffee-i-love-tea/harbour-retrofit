#!/bin/bash
# Build harbour-retrofit for Sailfish OS (aarch64) via sfdk build.
#
# Prerequisites (run once):
#   - Sailfish SDK installed with Docker engine
#   - sfdk in PATH (e.g. ~/SailfishOS/bin/sfdk)
#   - SailfishWorkspace configured at ~/SailfishWorkspace with .sfdk/ directory
#   - Build target set: SailfishOS-5.1.0.11-aarch64
#
# The build runs via `sfdk build` inside the SailfishWorkspace, which handles
# SB2 cross-compilation, Rust toolchain, and Qt/sailfishapp linking automatically.
# See: https://gitlab.com/whisperfish/whisperfish/-/blob/main/doc/building-from-source.md

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
WORKSPACE="${SAILFISH_WORKSPACE:-$HOME/SailfishWorkspace}"
TARGET="SailfishOS-5.1.0.11-aarch64"

if [ ! -d "$WORKSPACE/.sfdk" ]; then
    echo "ERROR: SailfishWorkspace not found at $WORKSPACE"
    echo "Set SAILFISH_WORKSPACE or create the workspace first."
    exit 1
fi

echo "=== Syncing source to SailfishWorkspace ==="
rsync -a --delete \
    --exclude='target/' \
    --exclude='.git/' \
    --exclude='RPMS/' \
    --exclude='Cargo.lock' \
    "$SCRIPT_DIR/" "$WORKSPACE/"

echo "=== Building via sfdk build ==="
cd "$WORKSPACE"
sfdk -c target="$TARGET" build

echo "=== Copying binary back ==="
mkdir -p "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release"
cp "$WORKSPACE/target/aarch64-unknown-linux-gnu/release/harbour-retrofit" \
   "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release/harbour-retrofit"

echo "=== Copying RPM ==="
mkdir -p "$SCRIPT_DIR/rpms"
cp "$WORKSPACE"/RPMS/*.rpm "$SCRIPT_DIR/rpms/" 2>/dev/null || true

echo "=== Done ==="
file "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release/harbour-retrofit"
ls -lh "$SCRIPT_DIR/rpms/"*.rpm 2>/dev/null
