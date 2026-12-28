#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
HORIZON_DIR="${1:-$ROOT/../Horizon-Android}"
DEST="$HORIZON_DIR/native-mods/punchymoves"

if [[ ! -d "$HORIZON_DIR" ]]; then
  echo "Horizon-Android checkout not found at: $HORIZON_DIR"
  echo "Usage: ./tools/dev_build.sh /path/to/Horizon-Android"
  exit 1
fi

echo "==> Syncing Punchy! Moves into $DEST"
rm -rf "$DEST"
mkdir -p "$DEST"
cp "$ROOT/horizon-native.json" "$DEST/"
cp -r "$ROOT/mixins" "$DEST/"

echo "==> Copied files:"
find "$DEST" -maxdepth 3 -type f | sort

if command -v horizon-mixins >/dev/null 2>&1; then
  echo "==> horizon-mixins found! Applying bundle..."
  echo "    (If your checkout uses a different flag set, adjust per horizon-mixins --help)"
  echo "    Example:"
  echo "      cd \"$HORIZON_DIR\""
  echo "      horizon-mixins apply --workspace . --mods native-mods/punchymoves/mixins --out target/mixin-stage"
  echo "      cargo check -p horizon-client"
else
  echo ""
  echo "==> horizon-mixins is not on PATH yet."
  echo "    Install the pinned commit from horizon-native.json:"
  echo "      cargo install --git https://github.com/horizon-rust/horizon-mixins --rev 0d6b103c70633d8fd9443d8d0acd3aadaacedb06"
fi

echo ""
echo "==> Next steps:"
echo "  1. cd \"$HORIZON_DIR\""
echo "  2. Apply the mixin bundle with horizon-mixins and run: cargo check -p horizon-client"
echo "  3. Paste any compiler errors here if you want me to fix field/type mismatches."
echo "  4. When clean, run: \"$ROOT/tools/pack_hnmod.sh\""
