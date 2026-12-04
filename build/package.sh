#!/usr/bin/env bash
# Builds the shop package for this machine: a folder holding the server binary and the files it
# reads at run time (research R7). Run it on a darwin-arm64 Mac or a linux-arm64 box; each builds
# its own, so no cross toolchain is needed.
#
#   build/package.sh [out_dir]      default: build/dist/wattlark-<os>-<arch>
#
# Install the folder as the service's working directory (see build/launchd, build/systemd), then
# once, from inside it: ./wattlark key:generate
set -euo pipefail
cd "$(dirname "$0")/.."

os=$(uname -s | tr '[:upper:]' '[:lower:]')
arch=$(uname -m)
[ "$arch" = aarch64 ] && arch=arm64
out=${1:-build/dist/wattlark-$os-$arch}

npm ci
npm run build
npm run check:offline
cargo build --release --locked

rm -rf "$out"
mkdir -p "$out/resources" "$out/storage/framework" "$out/data"
cp target/release/wattlark "$out/"
cp -R public "$out/public"
cp -R resources/views "$out/resources/views"
cp .env.example "$out/.env"
chmod 0700 "$out/data"
chmod 0600 "$out/.env"
echo "$out"
