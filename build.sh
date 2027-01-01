#!/bin/bash
# Build build/app.bin (rv32im, the firmware's interpreter) and run its tests. Debian on WSL:
#   DESSEN  a dessen checkout at the firmware's commit, with build/dessen built
#   RISCV   the riscv32-esp-elf- tool prefix
#   and what preview/runner.sh needs
set -euo pipefail
cd "$(dirname "$0")"
: "${DESSEN:?}" "${RISCV:?}"
T=riscv32im-unknown-none-elf
LIB=$DESSEN/build/rust-lib/$T/release/libdessen.rlib
[ -f "$LIB" ] || make -C "$DESSEN" --no-print-directory RISCV="$RISCV" build/readstats.bin
mkdir -p build
rustc --target $T --crate-type staticlib --extern dessen="$LIB" -C panic=abort -C opt-level=s -o build/libx3home.a src/x3home.rs
"${RISCV}gcc" -march=rv32im -mabi=ilp32 -nostdlib -mno-relax -I"$DESSEN/sdk" -ffunction-sections -T "$DESSEN/sdk/app.ld" \
  "$DESSEN/sdk/crt0.S" build/libx3home.a -o build/x3home.elf -Wl,--gc-sections,--no-warn-rwx-segments
"${RISCV}objcopy" -O binary build/x3home.elf build/app.bin
cp manifest.json build/manifest.json
ls -l build/app.bin
[ build/runner -nt preview/x3_fonts.h ] || bash preview/runner.sh
bash test/run.sh
