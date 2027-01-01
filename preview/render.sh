#!/bin/bash
# Draw build/app.bin's screens to build/preview/*.png at the X3's size (see runner.sh).
set -euo pipefail
cd "$(dirname "$0")/.."
B=$(mktemp -d); trap 'rm -rf "$B"' EXIT
export X3_COVER=build/cover
mkdir -p build/preview
export DESSEN_NOW=1798839600 DESSEN_SCREEN=528x792 DESSEN_BOARD=buttons DESSEN_HINTS=1 TZ=UTC
shot() { # name case keys [cover]
  python3 test/fixture.py "$2" "$B/$1"
  printf "$3" | env ${4:+DESSEN_COVERS=1} DESSEN_FS_ROOT="$B/$1" DESSEN_SNAPSHOT="build/preview/$1.png" build/runner build/app.bin >/dev/null 2>"$B/err" || cat "$B/err"
}
shot 1-home normal '' c & shot 2-transfer-focused normal nnnn c & shot 3-charts normal nnnnnn c & shot 4-more-charts normal nnnnnnn c &
shot 5-no-cover nocover '' & shot 6-long-title long '' c & shot 7-no-books empty '' & shot 8-no-history nohistory '' c & shot 9-long-no-cover long '' &
wait
export DESSEN_LOCALE=VI
shot vi-1-home normal nn c & shot vi-2-charts normal nnnnnn c & shot vi-3-more-charts normal nnnnnnn c & shot vi-4-no-books empty '' & shot vi-5-title vititle '' &
wait
"$PY" - <<'P'
import glob
from PIL import Image
vi = [Image.open(f).convert("L") for f in sorted(glob.glob("build/preview/vi-*.png"))]
row = Image.new("L", (sum(i.width + 24 for i in vi) + 24, 792 + 48), 150)
for i, im in enumerate(vi): row.paste(im, (24 + i * (im.width + 24), 24))
row.resize((row.width * 2 // 3, row.height * 2 // 3), Image.LANCZOS).save("build/preview/sheet-vi.png")
fs = sorted(glob.glob("build/preview/[0-9]*.png")); ims = [Image.open(f).convert("L") for f in fs]
w, h, m = 528, 792, 24
sheet = Image.new("L", (5 * (w + m) + m, 2 * (h + m) + m), 150)
for i, im in enumerate(ims): sheet.paste(im, (m + i % 5 * (w + m), m + i // 5 * (h + m)))
sheet.resize((sheet.width * 2 // 3, sheet.height * 2 // 3), Image.LANCZOS).save("build/preview/sheet.png"); print(len(ims), "screens")
P
