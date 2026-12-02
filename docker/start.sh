#!/bin/sh
set -eu

if [ "${1:-}" != develop ]; then
    exec "$@"
fi

: "${APP_KEY:?Generate APP_KEY first; see README.md}"
mkdir -p /data storage/app/public storage/logs
npm ci
cargo build --locked
target/debug/wedding-rust migrate --force
exec npm run dev
