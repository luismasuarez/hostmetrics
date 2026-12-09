#!/usr/bin/env bash
# Run testssl.sh against the local self-signed TLS endpoint.
#
# Usage:
#   TESTSSL=/path/to/testssl.sh scripts/tls-audit.sh [BINARY] [PORT]
#
# The certificate is self-signed by design; testssl.sh is used for protocol
# and cipher coverage, not for public CA validation or HSTS.
set -euo pipefail

BIN="${1:-target/debug/hostmetrics}"
PORT="${PORT:-7898}"
TESTSSL="${TESTSSL:-}"
WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/hostmetrics-testssl.XXXXXX")"
CONFIG="$WORKDIR/config.toml"
DATA="$WORKDIR/data"
LOG="$WORKDIR/daemon.log"
PID=""

cleanup() {
    if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then
        kill -TERM "$PID" 2>/dev/null || true
        wait "$PID" 2>/dev/null || true
    fi
    rm -rf "$WORKDIR"
}
trap cleanup EXIT

if [ -z "$TESTSSL" ]; then
    if command -v testssl.sh >/dev/null 2>&1; then
        TESTSSL="$(command -v testssl.sh)"
    else
        echo "set TESTSSL to the testssl.sh executable" >&2
        exit 1
    fi
fi
if [ ! -x "$TESTSSL" ]; then
    echo "testssl.sh not executable: $TESTSSL" >&2
    exit 1
fi
if [ ! -x "$BIN" ]; then
    echo "binary not found or not executable: $BIN" >&2
    exit 1
fi

"$BIN" --config "$CONFIG" init --data-dir "$DATA" --port "$PORT" >/dev/null
"$BIN" --config "$CONFIG" run >"$LOG" 2>&1 &
PID=$!

healthy=""
for _ in $(seq 1 100); do
    if ! kill -0 "$PID" 2>/dev/null; then
        echo "daemon exited early" >&2
        cat "$LOG" >&2
        exit 1
    fi
    if curl -sk --max-time 2 "https://127.0.0.1:$PORT/health" | grep -q '"status":"ok"'; then
        healthy="yes"
        break
    fi
    sleep 0.1
done
if [ -z "$healthy" ]; then
    echo "health check timed out" >&2
    cat "$LOG" >&2
    exit 1
fi

"$TESTSSL" --quiet --color 0 --protocols --std --server-defaults \
    --headers "https://127.0.0.1:$PORT"
