#!/usr/bin/env bash
# Puts a signed app beside the server, as the release does (031 contracts/release.md): checks it, then
# writes build/app/wattlark.apk and build/app/app.json. Stops at the first thing that is wrong.
#
#   build/app-package.sh app-release.apk [last-version]
#
# last-version: the release before, such as 0.4.0; this app has to be newer.
# WATTLARK_APP_OUT: another folder than build/app.
set -euo pipefail
[ -f "${1:-}" ] || { echo "app-package: there is no file ${1:-}" >&2; exit 1; }
apk=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
last=${2:-}
cd "$(dirname "$0")/.."

out=${WATTLARK_APP_OUT:-build/app}
sdk=${ANDROID_HOME:-$HOME/Library/Android/sdk}
tools=${ANDROID_BUILD_TOOLS:-$(printf '%s\n' "$sdk"/build-tools/*/ | grep -v -- -rc | sort -V | tail -1)}

stop() {
    echo "app-package: $1" >&2
    exit 1
}

code_of() {
    echo "$1" | awk -F. '{ print $1 * 10000 + $2 * 100 + $3 }'
}

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
code=$(code_of "$version")
words=android/whats-new/$version.txt

[ -f "$words" ] || stop "$words is missing: say what is new"
badging=$("$tools/aapt2" dump badging "$apk") || stop "$apk is no app"
field() {
    sed -n "s/^package: .*[ ]$1='\([^']*\)'.*/\1/p" <<<"$badging"
}
name=$(sed -n "s/^package: name='\([^']*\)'.*/\1/p" <<<"$badging")
[ "$name" = app.wattlark.attendant ] || stop "this is $name, not the attendant app"
[ "$(field versionName)" = "$version" ] || stop "the app is $(field versionName), Cargo.toml says $version"
[ "$(field versionCode)" = "$code" ] || stop "the code is $(field versionCode), $version is $code"
[ -z "$last" ] || [ "$code" -gt "$(code_of "$last")" ] || stop "$version is not newer than $last"
! grep -q '^application-debuggable' <<<"$badging" || stop "this is a debug build"

size=$(wc -c <"$apk" | tr -d ' ')
[ "$size" -le $((200 * 1024 * 1024)) ] || stop "the app is over 200 MB"

parts=$(unzip -Z1 "$apk")
! grep -q '^lib/x86' <<<"$parts" || stop "the app has x86 parts"

signers=$("$tools/apksigner" verify --print-certs "$apk") || stop "the app is not signed"
certificate=$(sed -n 's/^.*certificate SHA-256 digest: //p' <<<"$signers" | sort -u)
[ "$certificate" = "$(tr -d '[:space:]' <android/signing-certificate.sha256)" ] ||
    stop "the app is signed with another key than the shop's devices have"

mkdir -p "$out"
python3 - "$apk" "$words" "$out" "$version" "$certificate" <<'PY' || exit 1
import hashlib, json, pathlib, sys

apk, words, out, version, certificate = sys.argv[1:]
lines = [line.strip() for line in pathlib.Path(words).read_text("utf-8").splitlines() if line.strip()]
if not 1 <= len(lines) <= 5 or any(len(line) > 120 for line in lines):
    sys.exit(f"app-package: {words} needs 1 to 5 lines of at most 120 characters")
file = pathlib.Path(apk).read_bytes()
pathlib.Path(out, "wattlark.apk").write_bytes(file)
pathlib.Path(out, "app.json").write_text(json.dumps({
    "version": version,
    "size": len(file),
    "sha256": hashlib.sha256(file).hexdigest(),
    "certificate": certificate,
    "whats_new": lines,
}, ensure_ascii=False, indent=4) + "\n", "utf-8")
PY
echo "$version ($code), $size bytes, in $out"
