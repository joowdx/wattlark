#!/usr/bin/env bash
# Builds the shop package for this machine: a folder holding the server binary and the files it
# reads at run time (research R7). Run it on a darwin-arm64 Mac or a linux-arm64 box; each builds
# its own, so no cross toolchain is needed. Run build/app-package.sh first to put the app in it.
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

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [ ! -f build/app/app.json ]; then
    echo "build/app is empty: this server will not offer the devices an app" >&2
elif ! grep -q "\"version\": *\"$version\"" build/app/app.json; then
    echo "the app in build/app is not $version; run build/app-package.sh again" >&2
    exit 1
fi

npm ci
npm run build
npm run check:offline
cargo build --release --locked

rm -rf "$out"
mkdir -p "$out/resources" "$out/storage/framework" "$out/data"
cp target/release/wattlark "$out/"
cp -R public "$out/public"
cp -R resources/views "$out/resources/views"
cp -R build/app "$out/app"
cp .env.example "$out/.env"
chmod 0700 "$out/data"
chmod 0600 "$out/.env"
echo "$out"
