#!/bin/sh
# Container entrypoint. The app key lives in the data volume, because `key:generate` would
# write it to /app/.env, which a new container throws away. With no arguments it migrates and
# serves, like build/launchd; any arguments run that wattlark command instead.
set -eu

key_file="${WATTLARK_DATA:-data}/app.key"

if [ -z "${APP_KEY:-}" ]; then
    if [ ! -s "$key_file" ]; then
        (umask 077 && wattlark key:generate --show > "$key_file")
    fi
    APP_KEY=$(cat "$key_file")
    export APP_KEY
fi

if [ "$#" -eq 0 ]; then
    wattlark migrate --force
    exec wattlark serve
fi

exec wattlark "$@"
