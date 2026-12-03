#!/bin/sh
set -eu

case "${1:-}" in
    develop|deploy) mode=$1 ;;
    *) exec "$@" ;;
esac

: "${APP_KEY:?Generate APP_KEY first; see README.md}"
if [ "$mode" = deploy ]; then
    : "${WEDDING_TRUSTED_PROXIES:?Set the tunnel network CIDR; see README.md}"
    node --input-type=module -e '
        const url = new URL(process.env.APP_URL);
        if (url.protocol !== "https:" || url.username || url.password || url.pathname !== "/" || url.search || url.hash) {
            throw new Error("WEDDING_ORIGIN must be an HTTPS origin without credentials, path, query, or fragment");
        }
    '
fi

mkdir -p /data storage/app/public storage/logs
npm ci
if [ "$mode" = deploy ]; then
    rm -f public/hot
    cargo build --locked --release
    npm run build
    target/release/wedding-rust migrate --force
    target/release/wedding-rust admin:bootstrap
    exec npm run start:release
fi

cargo build --locked
target/debug/wedding-rust migrate --force
target/debug/wedding-rust admin:bootstrap
exec npm run dev
