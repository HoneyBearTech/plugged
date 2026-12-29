#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The `plugged` command alone for Linux, as one static file (musl): it runs on
# any distribution, with no desktop, GPU or library to install.
#
#   tools/package_linux_cli.sh 1.2.3
#
# Makes dist/Plugged_<version>_<arch>_cli.tar.gz for the machine it runs on.
# Needs Rust; it adds the musl target through rustup.
set -eu

cd "$(dirname "$0")/.."
VERSION="${1:?usage: tools/package_linux_cli.sh VERSION}"
ARCH=$(uname -m)
TARGET="$ARCH-unknown-linux-musl"

rustup target add "$TARGET"
cargo build --release --locked -p plugged-cli --target "$TARGET"
BIN="${CARGO_TARGET_DIR:-target}/$TARGET/release/plugged-cli"

# A library it needs would be missing on somebody's server.
if readelf -d "$BIN" | grep -q NEEDED; then
    echo "$BIN isn't static:" >&2
    readelf -d "$BIN" | grep NEEDED >&2
    exit 1
fi

name="Plugged_${VERSION}_${ARCH}_cli"
rm -rf "dist/$name"
mkdir -p "dist/$name"
install -m755 "$BIN" "dist/$name/plugged"
cp LICENSE NOTICE "dist/$name/"
tar -C dist -czf "dist/$name.tar.gz" "$name"
rm -rf "dist/$name"
ls -l "dist/$name.tar.gz"
