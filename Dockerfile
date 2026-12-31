# syntax=docker/dockerfile:1.7

ARG RUST_VERSION=1.100
ARG NODE_VERSION=26
ARG ALPINE_VERSION=3.23

FROM node:${NODE_VERSION}-alpine AS assets
WORKDIR /src
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci --no-audit --no-fund
COPY vite.config.ts tsconfig.json components.json ./
COPY build/check-offline.mjs build/
COPY resources resources
COPY public public
RUN npm run build && npm run check:offline

FROM rust:${RUST_VERSION}-alpine${ALPINE_VERSION} AS chef
# nasm: the AVIF reader has assembly for x86-64.
RUN apk add --no-cache musl-dev nasm && cargo install cargo-chef --locked
WORKDIR /src
# .cargo/config.toml points build-dir at the host's cargo home; keep it in the image.
ENV CARGO_BUILD_BUILD_DIR=/src/target

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /src/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo .cargo
COPY src src
COPY database database
RUN cargo build --release --locked && cp target/release/wattlark /wattlark

FROM alpine:${ALPINE_VERSION}
ARG WATTLARK_VERSION=dev
LABEL org.opencontainers.image.title="wattlark" \
      org.opencontainers.image.description="Wattlark meter recorder and web server" \
      org.opencontainers.image.source="https://github.com/joowdx/wattlark" \
      org.opencontainers.image.version="${WATTLARK_VERSION}"

RUN apk add --no-cache ca-certificates tini tzdata \
 && addgroup -S wattlark && adduser -S -G wattlark -h /app -s /bin/sh wattlark

WORKDIR /app
COPY --from=builder /wattlark /usr/local/bin/wattlark
COPY --from=assets /src/public/build public/build
COPY public/favicon.* public/robots.txt public/
COPY resources/views resources/views
# Empty but for its marker when the image is built without an app.
COPY build/app app
COPY build/docker-entrypoint.sh /usr/local/bin/docker-entrypoint
RUN mkdir -p data storage/app storage/framework storage/logs \
 && chown -R wattlark:wattlark data storage \
 && chmod 0700 data

ENV WATTLARK_VERSION=${WATTLARK_VERSION} \
    APP_NAME=Wattlark \
    APP_ENV=production \
    APP_DEBUG=false \
    APP_URL=http://localhost:8720 \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8720 \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://data/wattlark.db?mode=rwc&journal_mode=wal&synchronous=normal" \
    SESSION_DRIVER=database \
    SESSION_LIFETIME=720 \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    BROADCAST_CONNECTION=log \
    INERTIA_SSR=false \
    WATTLARK_DATA=data \
    WATTLARK_APP=app \
    WATTLARK_KEY=data/master.key \
    WATTLARK_LOCK=data/wattlark.lock \
    WATTLARK_TRANSPORTS=tpap,klap \
    WATTLARK_TLS_PORT=8721

USER wattlark
VOLUME ["/app/data"]
EXPOSE 8720 8721
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD wget -q -O /dev/null "http://127.0.0.1:${SERVER_PORT}/up" || exit 1

ENTRYPOINT ["/sbin/tini", "--", "docker-entrypoint"]
