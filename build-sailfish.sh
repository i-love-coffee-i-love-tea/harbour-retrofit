#!/bin/bash
# Build harbour-retrofit for Sailfish OS (aarch64)
#
# WHY THIS EXISTS: `sfdk build` doesn't work for Rust on VirtualBox because
# the FUSE-mounted workspace doesn't support cargo's mmap operations.
# This script builds from the engine's internal btrfs filesystem instead.
# See: https://github.com/Whisperfish/whisperfish/blob/main/doc/building-from-source.md
#
# Prerequisites (run once):
#   sfdk engine exec sudo zypper install -y cross-aarch64-gcc cross-aarch64-binutils cross-aarch64-sysroot rust-std-static-aarch64-unknown-linux-gnu
#   sfdk engine exec sudo bash -c 'mkdir -p /opt/cross/aarch64-meego-linux-gnu/bin && for tool in as ld ar nm objdump strip; do ln -sf /opt/cross/bin/aarch64-meego-linux-gnu-$tool /opt/cross/aarch64-meego-linux-gnu/bin/$tool; done'

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ENGINE_DIR="/home/mersdk/retrofit-build"
SYSROOT="/srv/mer/targets/SailfishOS-5.1.0.11-aarch64"

echo "=== Syncing source to build engine ==="
# Clean old build in engine
sfdk engine exec rm -rf "$ENGINE_DIR" 2>/dev/null || true
# Copy source to engine's internal filesystem (avoids FUSE mmap issue)
sfdk engine exec cp -a /home/gobuki/SailfishWorkspace "$ENGINE_DIR"

echo "=== Building for aarch64 ==="
sfdk engine exec bash -c "
cd $ENGINE_DIR &&
export PATH=\"/opt/cross/bin:\$PATH\" &&
export SYSROOT=$SYSROOT &&
export SB2_RUST_TARGET_TRIPLE=aarch64-unknown-linux-gnu &&
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-meego-linux-gnu-gcc &&
export CC_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-gcc &&
export CXX_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-g++ &&
export AR_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-ar &&
export CFLAGS_aarch64_unknown_linux_gnu=\"--sysroot=\$SYSROOT\" &&
export CXXFLAGS_aarch64_unknown_linux_gnu=\"--sysroot=\$SYSROOT\" &&
export RUSTFLAGS=\"-L \$SYSROOT/usr/lib64 -L \$SYSROOT/lib64 -C link-arg=-B\$SYSROOT/usr/lib64 -C link-arg=--sysroot=\$SYSROOT -C link-arg=-Wl,-rpath-link=\$SYSROOT/usr/lib64 -C link-arg=-Wl,-rpath-link=\$SYSROOT/lib64\" &&
export PKG_CONFIG_ALLOW_CROSS_aarch64_unknown_linux_gnu=1 &&
export PKG_CONFIG_PATH=\"\$SYSROOT/usr/lib64/pkgconfig\" &&
export PKG_CONFIG_SYSROOT_DIR=\"\$SYSROOT\" &&
export QT_INCLUDE_PATH=\"\$SYSROOT/usr/include/qt5\" &&
export QT_LIBRARY_PATH=\"\$SYSROOT/usr/lib64\" &&
export QMAKE=\"\$SYSROOT/usr/bin/qmake\" &&
cargo build --release -p harbour-retrofit
"

echo "=== Copying binary to host ==="
mkdir -p "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release"
sfdk engine exec cat "$ENGINE_DIR/target/aarch64-unknown-linux-gnu/release/harbour-retrofit" > "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release/harbour-retrofit"

echo "=== Done ==="
file "$SCRIPT_DIR/target/aarch64-unknown-linux-gnu/release/harbour-retrofit"
