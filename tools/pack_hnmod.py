#!/usr/bin/env python3
"""Package horizon-native.json and mixins/ into a POSIX-safe .hnmod archive."""

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "punchymoves.hnmod"

entries: list[tuple[Path, str]] = []
manifest = ROOT / "horizon-native.json"
entries.append((manifest, "horizon-native.json"))

mixins_dir = ROOT / "mixins"
for path in sorted(mixins_dir.rglob("*")):
    if path.is_file():
        rel = path.relative_to(ROOT).as_posix()
        entries.append((path, rel))

with zipfile.ZipFile(OUT, "w", compression=zipfile.ZIP_DEFLATED) as zf:
    seen = set()
    for src, arcname in entries:
        if arcname in seen:
            continue
        seen.add(arcname)
        zf.write(src, arcname=arcname)

print(f"Packaged {len(seen)} files into {OUT}")
