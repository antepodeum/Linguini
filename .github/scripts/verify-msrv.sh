#!/usr/bin/env bash
set -euo pipefail

# cargo-msrv fetches the Rust release index even with an explicit minimum.
log=$(mktemp)
trap 'rm -f "$log"' EXIT

for attempt in 1 2 3; do
  if cargo +stable msrv verify "$@" 2>&1 | tee "$log"; then
    exit 0
  else
    status=$?
  fi
  if (( attempt == 3 )) || ! grep -Eq 'HTTP error: http status: (429|500|502|503|504)([^0-9]|$)' "$log"; then
    exit "$status"
  fi
  echo "Temporary Rust release index error. Retrying cargo-msrv." >&2
  sleep "$((attempt * 10))"
done
