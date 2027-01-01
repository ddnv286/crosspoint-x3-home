#!/bin/bash
# Build build/runner: dessen's desktop runner with the X3's UI fonts and a cover read from $X3_COVER.
#   DESSEN, FREEINK_SDK, CROSSPOINT: checkouts (CROSSPOINT for lib/EpdFont); PY: a Python with Pillow
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p build
B=$(mktemp -d); trap 'rm -rf "$B"' EXIT
cp -r "$DESSEN/host" "$B/host"; cp preview/x3_fonts.h "$B/host/"
sed -i 's/#include "Png.h"/#include "Png.h"\n#include "x3_fonts.h"/; s/freeink::ui::kNotoSansSmallFont/x3Small.font/; s/freeink::ui::kNotoSansFont/x3Body.font/; s/freeink::ui::kKeyboardGalleryFont/x3Title.font/' "$B/host/Snapshot.h"
"$PY" - "$B/host/DesktopServices.cpp" <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = "  for (uint32_t i = 4; i < n; ++i) out[i] = static_cast<uint8_t>(i * 37);\n"
assert s.count(a) == 1
s = s.replace(a, '  if (FILE* f = fopen(getenv("X3_COVER"), "rb")) { const size_t got = fread(out, 1, cap, f); fclose(f); return static_cast<int>(got); }\n' + a)
open(p, "w").write(s)
P
"$PY" preview/cover.py build/cover
S=$FREEINK_SDK/libs/ui/FreeInkUI
g++ -std=c++17 -O1 -w -DDESSEN_DESKTOP -I"$DESSEN/vm" -I"$DESSEN/sdk" -I"$DESSEN/freeink" -I"$B/host" -I"$S/include" -I"$S/tools" -I"$CROSSPOINT/lib/EpdFont" \
  "$B"/host/{main,Session,Png,DesktopServices}.cpp "$DESSEN/freeink/DessenFreeInk.cpp" "$S/src/FreeInkUI.cpp" \
  "$DESSEN/build/dessen_vm.o" "$DESSEN/build/image.o" -lcrypto -lz -o build/runner
