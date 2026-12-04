#!/usr/bin/env bash
# Build wattlark as one FrankenPHP static binary with the Laravel app embedded.
#
#   build/static.sh [target] [app_dir]
#
# target:  mac-arm64     native build on macOS arm64 (needs Xcode CLT, Go, autoconf,
#                        automake, libtool, cmake, re2c, bison >= 3, pkg-config;
#                        `build/static.sh tools` builds the missing ones into WORK_DIR)
#          linux-arm64   Docker, official static-builder-musl image, musl, fully static
#          linux-x86_64  same, linux/amd64 (emulated on an arm64 host)
#          tools         build automake, bison, re2c and cmake into WORK_DIR/tools
#          (default: host)
# app_dir: Laravel app to embed (default: repo root)
#
# Env:
#   FRANKENPHP_VERSION  FrankenPHP release to build (default 1.14.1)
#   PHP_EXTENSIONS      extension list passed to static-php-cli (default below)
#   WORK_DIR            sources, caches and the staged app (default build/dist/.work)
#   OUT_DIR             where binaries land (default build/dist)
#
# Output: $OUT_DIR/wattlark-<target>
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "${here}/.." && pwd)"

: "${FRANKENPHP_VERSION:=1.14.1}"
: "${OUT_DIR:=${here}/dist}"
: "${WORK_DIR:=${OUT_DIR}/.work}"
# R2: sodium, sockets, openssl, pdo_sqlite, pcntl, mbstring, argon2 + what Laravel needs.
: "${PHP_EXTENSIONS:=bcmath,ctype,dom,fileinfo,filter,iconv,mbregex,mbstring,opcache,openssl,password-argon2,pcntl,pdo,pdo_sqlite,phar,posix,session,simplexml,sockets,sodium,sqlite3,tokenizer,xml,xmlreader,xmlwriter,zlib}"
# Libraries not pulled in by an extension; brotli is required by caddy-cbrotli.
: "${PHP_EXTENSION_LIBS:=brotli,watcher}"
export FRANKENPHP_VERSION PHP_EXTENSIONS PHP_EXTENSION_LIBS

host_target() {
	case "$(uname -s)-$(uname -m)" in
	Darwin-arm64) echo mac-arm64 ;;
	Linux-aarch64) echo linux-arm64 ;;
	Linux-x86_64) echo linux-x86_64 ;;
	*) echo "unsupported host $(uname -s)-$(uname -m)" >&2; exit 1 ;;
	esac
}

target="${1:-$(host_target)}"
app="$(cd "${2:-${root}}" && pwd)"
mkdir -p "${OUT_DIR}" "${WORK_DIR}"
[ -d "${WORK_DIR}/tools/bin" ] && export PATH="${WORK_DIR}/tools/bin:${PATH}"

log() { printf '\n==> %s\n' "$*" >&2; }

# --- build tools into WORK_DIR/tools (macOS without Homebrew packages) -----------
build_tools() {
	local t="${WORK_DIR}/tools" src="${WORK_DIR}/tools-src" j
	j="$(sysctl -n hw.ncpu 2>/dev/null || nproc)"
	mkdir -p "${t}/bin" "${src}"
	export PATH="${t}/bin:${PATH}"
	fetch() { [ -f "${src}/$2" ] || curl -fsSL --retry 3 -o "${src}/$2" "$1"; }
	if ! command -v automake >/dev/null; then
		fetch https://ftp.gnu.org/gnu/automake/automake-1.17.tar.xz automake.tar.xz
		(cd "${src}" && tar xf automake.tar.xz && cd automake-1.17 && ./configure -q --prefix="${t}" && make -s -j"${j}" && make -s install)
	fi
	if ! bison --version 2>/dev/null | grep -qE ' 3\.'; then
		fetch https://ftp.gnu.org/gnu/bison/bison-3.8.2.tar.xz bison.tar.xz
		(cd "${src}" && tar xf bison.tar.xz && cd bison-3.8.2 && ./configure -q --prefix="${t}" && make -s -j"${j}" && make -s install)
	fi
	if ! command -v re2c >/dev/null; then
		fetch https://github.com/skvadrik/re2c/releases/download/4.3/re2c-4.3.tar.xz re2c.tar.xz
		(cd "${src}" && tar xf re2c.tar.xz && cd re2c-4.3 && ./configure -q --prefix="${t}" --disable-docs --disable-golang --disable-rust \
			&& make -s -j"${j}" && make -s install)
	fi
	if ! command -v cmake >/dev/null; then
		fetch https://github.com/Kitware/CMake/releases/download/v3.31.10/cmake-3.31.10-macos-universal.tar.gz cmake.tar.gz
		(cd "${src}" && tar xf cmake.tar.gz && rm -rf "${t}/cmake" && mv cmake-3.31.10-macos-universal/CMake.app "${t}/cmake.app" \
			&& for b in "${t}"/cmake.app/Contents/bin/*; do ln -sf "${b}" "${t}/bin/"; done)
	fi
}

# --- stage the app: production deps only, no dev files ----------------------------
stage_app() {
	local dst="${WORK_DIR}/app-$1"
	log "staging ${app} -> ${dst}"
	rm -rf "${dst}" && mkdir -p "${dst}"
	rsync -a \
		--include /build/ --include /build/Caddyfile.tpl --exclude '/build/*' \
		--exclude .git --exclude node_modules --exclude vendor --exclude tests \
		--exclude target --exclude crates --exclude specs --exclude labs \
		--exclude data --exclude .claude --exclude .specify --exclude '.venv' \
		--exclude 'database/*.sqlite' --exclude 'storage/logs/*' \
		--exclude 'storage/framework/cache/data/*' --exclude 'storage/framework/sessions/*' \
		--exclude 'storage/framework/views/*' \
		"${app}/" "${dst}/"
	[ -f "${dst}/.env" ] || cp "${dst}/.env.example" "${dst}/.env"
	sed -i.bak -e 's/^APP_ENV=.*/APP_ENV=production/' -e 's/^APP_DEBUG=.*/APP_DEBUG=false/' "${dst}/.env" && rm -f "${dst}/.env.bak"
	(cd "${dst}" && composer install --no-dev --optimize-autoloader --no-interaction --no-progress --quiet --ignore-platform-reqs)
	grep -q '^APP_KEY=base64' "${dst}/.env" || (cd "${dst}" && php artisan key:generate --force --quiet)
	echo "${dst}"
}

fetch_frankenphp() {
	local d="${WORK_DIR}/frankenphp-${FRANKENPHP_VERSION}"
	if [ ! -d "${d}" ]; then
		git clone -q --depth 1 -b "v${FRANKENPHP_VERSION}" https://github.com/php/frankenphp.git "${d}" 2>/dev/null
	fi
	echo "${d}"
}

build_mac() {
	local staged src t0
	staged="$(stage_app mac-arm64)"
	src="$(fetch_frankenphp)"
	log "FrankenPHP ${FRANKENPHP_VERSION} static build (native macOS arm64)"
	t0=$(date +%s)
	(cd "${src}" && EMBED="${staged}" OUTPUT_DIR="${WORK_DIR}/out-mac" ./build-static.sh)
	cp "${WORK_DIR}/out-mac/frankenphp-mac-arm64" "${OUT_DIR}/wattlark-mac-arm64"
	log "done in $(($(date +%s) - t0)) s: ${OUT_DIR}/wattlark-mac-arm64"
}

build_linux() {
	local arch="$1" platform staged ctx t0
	case "${arch}" in
	arm64) platform=linux/arm64 ;;
	x86_64) platform=linux/amd64 ;;
	esac
	staged="$(stage_app "linux-${arch}")"
	ctx="${WORK_DIR}/docker-linux-${arch}"
	rm -rf "${ctx}" && mkdir -p "${ctx}"
	mv "${staged}" "${ctx}/app"
	cat >"${ctx}/Dockerfile" <<EOF
# syntax=docker/dockerfile:1
FROM --platform=${platform} dunglas/frankenphp:static-builder-musl-${FRANKENPHP_VERSION} AS build
COPY app /embed/app
WORKDIR /go/src/app
RUN --mount=type=cache,id=wattlark-spc-${arch},target=/go/src/app/dist \\
    EMBED=/embed/app OUTPUT_DIR=/out \\
    PHP_EXTENSIONS='${PHP_EXTENSIONS}' PHP_EXTENSION_LIBS='${PHP_EXTENSION_LIBS}' \\
    FRANKENPHP_VERSION='${FRANKENPHP_VERSION}' ./build-static.sh

FROM scratch
COPY --from=build /out/ /
EOF
	log "FrankenPHP ${FRANKENPHP_VERSION} static build (${platform}, musl, Docker)"
	t0=$(date +%s)
	# Export only the binary to the host: no image to store, export or unpack.
	docker build --platform "${platform}" --progress plain --output "type=local,dest=${ctx}/out" "${ctx}"
	cp "${ctx}/out/frankenphp-linux-$([ "${arch}" = arm64 ] && echo aarch64 || echo x86_64)" "${OUT_DIR}/wattlark-linux-${arch}"
	log "done in $(($(date +%s) - t0)) s: ${OUT_DIR}/wattlark-linux-${arch}"
}

case "${target}" in
tools) build_tools ;;
mac-arm64) build_mac ;;
linux-arm64) build_linux arm64 ;;
linux-x86_64) build_linux x86_64 ;;
*) echo "unknown target ${target}" >&2; exit 2 ;;
esac
