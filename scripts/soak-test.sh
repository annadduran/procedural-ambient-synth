#!/usr/bin/env bash
# Runs the engine for N seconds (default 600) and records its memory (RSS) and
# CPU every 30 seconds, plus the underrun counter printed by the engine.
#
# Usage: scripts/soak-test.sh [seconds]
set -euo pipefail

SECONDS_TO_RUN="${1:-600}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/audio_engine"
cargo build --release --example soak_test >/dev/null 2>&1

BIN="target/release/examples/soak_test"
OUT="$(mktemp)"
"$BIN" "$SECONDS_TO_RUN" > "$OUT" &
PID=$!

echo "time_s,rss_mb,cpu_percent"
START=$(date +%s)
while kill -0 "$PID" 2>/dev/null; do
  NOW=$(( $(date +%s) - START ))
  # RSS is reported in KB by `ps`.
  read -r RSS CPU < <(ps -o rss=,%cpu= -p "$PID" 2>/dev/null || echo "0 0")
  echo "$NOW,$(( ${RSS:-0} / 1024 )),${CPU:-0}"
  sleep 30
done
wait "$PID" || true
echo "--- engine output ---"
cat "$OUT"
rm -f "$OUT"
