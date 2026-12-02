#!/bin/sh
set -eu

host=${APP_URL#*://}
host=${host%%/*}
exec curl --fail --silent --max-time 2 --output /dev/null \
    --header "Host: $host" http://127.0.0.1:8000/up
