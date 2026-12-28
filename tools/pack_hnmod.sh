#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/punchymoves.hnmod}"

rm -f "$OUT"
(
  cd "$ROOT"
  zip -r "$OUT" horizon-native.json mixins/
)

echo "Packaged: $OUT"
