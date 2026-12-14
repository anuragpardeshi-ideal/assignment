#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
log=$(mktemp)
TEST_API_PORT=18080 python3 scripts/e2e-api.py >"$log" 2>&1 &
api_pid=$!
cleanup() { kill "$api_pid" 2>/dev/null || true; wait "$api_pid" 2>/dev/null || true; rm -f "$log"; }
trap cleanup EXIT
for attempt in $(seq 1 600); do
  if curl -fsS http://127.0.0.1:18080/health >/dev/null 2>&1; then
    python3 scripts/acceptance.py
    exit 0
  fi
  if ! kill -0 "$api_pid" 2>/dev/null; then cat "$log"; exit 1; fi
  sleep 1
done
cat "$log"
echo 'API did not become ready in time.' >&2
exit 1
