#!/usr/bin/env bash
# Regenerates packaging/icons/* from packaging/icons/segue.svg.
# Needs rsvg-convert, ImageMagick (magick) and python3.
set -euo pipefail
cd "$(dirname "$0")/icons"
for size in 16 32 48 64 128 256 512 1024; do
  rsvg-convert -w "$size" -h "$size" segue.svg -o "${size}x${size}.png"
done
magick 16x16.png 32x32.png 48x48.png 64x64.png 128x128.png 256x256.png segue.ico
python3 - <<'PY'
import struct
from pathlib import Path
# icns with embedded PNGs: ic07=128, ic08=256, ic09=512, ic10=1024
parts = b"".join(
    kind + struct.pack(">I", 8 + len(data)) + data
    for kind, size in [(b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024)]
    for data in [Path(f"{size}x{size}.png").read_bytes()]
)
Path("segue.icns").write_bytes(b"icns" + struct.pack(">I", 8 + len(parts)) + parts)
PY
