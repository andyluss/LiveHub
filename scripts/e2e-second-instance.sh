#!/usr/bin/env bash
set -euo pipefail

# Two real daemons: A creates an item, B pulls it with sync.pull.
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="$ROOT/target/debug/livehubd"
A="$ROOT/.tmp/e2e-instance-a"
B="$ROOT/.tmp/e2e-instance-b"
PORT_A=18871
PORT_B=18872

rm -rf "$A" "$B"
mkdir -p "$A" "$B"
cleanup() {
  kill "${PA:-}" "${PB:-}" 2>/dev/null || true
  wait "${PA:-}" "${PB:-}" 2>/dev/null || true
  rm -rf "$A" "$B"
}
trap cleanup EXIT

LIVEHUB_VAULT="$A" LIVEHUB_ADDR="127.0.0.1:$PORT_A" RUST_LOG=warn "$BIN" >/dev/null 2>&1 & PA=$!
LIVEHUB_VAULT="$B" LIVEHUB_ADDR="127.0.0.1:$PORT_B" RUST_LOG=warn "$BIN" >/dev/null 2>&1 & PB=$!

for _ in $(seq 1 100); do
  curl -sf "http://127.0.0.1:$PORT_A/health" >/dev/null && \
  curl -sf "http://127.0.0.1:$PORT_B/health" >/dev/null && break
  sleep 0.1
done

TA=$(tr -d '\n' < "$A/session-token")
TB=$(tr -d '\n' < "$B/session-token")
curl -sS "http://127.0.0.1:$PORT_A/rpc" \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TA" \
  -d '{"jsonrpc":"2.0","id":"c","method":"items.create","params":{"title":"Second instance","body":"sync"}}' >/dev/null

curl -sS "http://127.0.0.1:$PORT_B/rpc" \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TB" \
  -d "{\"jsonrpc\":\"2.0\",\"id\":\"p\",\"method\":\"sync.pull\",\"params\":{\"peer_url\":\"http://127.0.0.1:$PORT_A\",\"token\":\"$TA\",\"conflict_policy\":\"fields\"}}" >/dev/null

COUNT=$(curl -sS "http://127.0.0.1:$PORT_B/rpc" \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TB" \
  -d '{"jsonrpc":"2.0","id":"l","method":"items.list","params":{"lifecycle":"all"}}' \
  | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["result"]))')

if [ "$COUNT" != "1" ]; then
  echo "second instance import failed: got $COUNT items" >&2
  exit 1
fi
echo "second instance import OK ($COUNT item)"
