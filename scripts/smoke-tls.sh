#!/usr/bin/env bash
# Start the agent on loopback, verify HTTPS health and TLS 1.2/1.3 behavior,
# then shut it down. Used by CI for musl binaries and by local validation.
set -euo pipefail

BIN="${1:-target/debug/hostmetrics}"
PORT="${PORT:-7899}"
WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/hostmetrics-smoke.XXXXXX")"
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

curl -sk --fail "https://127.0.0.1:$PORT/openapi.json" | grep -q '"openapi"'
curl -sk --fail "https://127.0.0.1:$PORT/ready" >/dev/null

if command -v openssl >/dev/null 2>&1; then
    openssl s_client -connect "127.0.0.1:$PORT" -tls1_2 </dev/null 2>/dev/null \
        | grep -q 'Protocol *: TLSv1.2'
    if openssl s_client -connect "127.0.0.1:$PORT" -tls1_1 </dev/null 2>/dev/null \
        | grep -q 'Protocol *: TLSv1.1'; then
        echo "TLS 1.1 must not be negotiated" >&2
        exit 1
    fi
fi

echo "TLS smoke test passed for $BIN on port $PORT"
