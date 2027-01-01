#!/bin/bash
# Drive build/app.bin on dessen's desktop runner and check what it draws and opens.
# Needs build/runner and build/app.bin; see build.sh.
cd "$(dirname "$0")/.." || exit 1
export DESSEN_NOW=1798839600 DESSEN_SCREEN=528x792 DESSEN_BOARD=buttons DESSEN_HINTS=1 TZ=UTC  # 2027-01-01 21:40
export X3_COVER=build/cover DESSEN_SNAPSHOT=/tmp/x3-home-test.png  # a snapshot measures text with the X3's fonts
fail=0
run() { # case keys -> trace in $out, exit code in $rc
  local fs; fs=$(mktemp -d); python3 test/fixture.py "$1" "$fs"
  out=$(printf "$2" | env ${3:+"$3"} DESSEN_TRACE=detail DESSEN_FS_ROOT="$fs" build/runner build/app.bin 2>&1); rc=$?; rm -rf "$fs"
}
has() { if grep -qF -- "$2" <<<"$out"; then echo "ok   $1"; else echo "FAIL $1: no '$2'"; fail=1; fi; }
hasnt() { if grep -qF -- "$2" <<<"$out"; then echo "FAIL $1: has '$2'"; fail=1; else echo "ok   $1"; fi; }
run normal '' DESSEN_COVERS=1
has "today" '32m'; has "seven days" '4h 10m'; has "streak" '6 days'; has "percent" '57%'; has "title" 'Piranesi'
has "author" 'Susanna Clarke'; has "clock" '21:40'; has "cover is 360 tall" '240x360'
run normal c; has "confirm resumes" 'launch reader /Books/piranesi.epub'
run normal b; has "back resumes" 'launch reader /Books/piranesi.epub'
i=0; for dest in 1 0 2 4 5; do i=$((i+1)); run normal "$(printf 'n%.0s' $(seq $i))c"; has "icon $i opens $dest" "launch home $dest"; done
run normal nnnnnn; has "page 2 charts" 'Last 7 days (minutes)'
run normal nnnnnnbc; has "back from charts, then resume" 'launch reader /Books/piranesi.epub'
run nocover ''; has "no cover: title" 'Piranesi'; hasnt "no cover: no bitmap at 360" 'x360'
run long '' DESSEN_COVERS=1; has "long title" 'The Strange and Wonderful'
has "long title: two lines" 'x60 | The Strange'
run long ''; has "long title, no cover: three lines" 'x90 | The Strange'
run empty ''; has "no books" 'No books yet'; run empty c; has "no books: confirm opens the focused icon" 'launch home 1'
run empty c; hasnt "no books: confirm opens nothing" 'launch reader'
run nohistory ''; has "no history: zero" '0m'; has "no history: streak" '0 days'
# The firmware reports its language codes in capitals.
V=DESSEN_LOCALE=VI
run normal '' $V; has "vi: today" '32 phút'; has "vi: seven days" '4h 10p'; has "vi: streak" '6 ngày'
for t in 'Hôm nay' '7 ngày' 'Liên tiếp' 'Thư viện' 'Tệp' 'Plugin' 'Truyền' 'Cài đặt'; do has "vi: $t" "$t"; done
hasnt "vi: no English stats" 'Today'; hasnt "vi: no English icons" 'Library'
run normal nnnnnn $V; has "vi: charts" '7 ngày qua (phút)'; has "vi: weekday" 'CN'; hasnt "vi: no English charts" 'Last 7 days'
run normal nnnnnnn $V; has "vi: more charts" 'Đọc nhiều nhất'; has "vi: totals" 'Số phiên đọc'
run empty '' $V; has "vi: no books" 'Chưa có sách'
run normal '' DESSEN_LOCALE=EN; has "en: today" 'Today'
run normal '' DESSEN_LOCALE=FR; has "other language: English" 'Today'
# A title is cut at 80 bytes, which must not leave half a letter.
run vititle nnnnnnn $V; has "vi title in charts" 'aaĐường'
if iconv -f UTF-8 -t UTF-8 <<<"$out" >/dev/null 2>&1; then echo "ok   vi title: whole letters"; else echo "FAIL vi title: half a letter"; fail=1; fi
exit $fail
