// X3 Home: a home launcher for the Xteink X3 (528x792, keys, no PSRAM).
// Page 1 is the current book with a large cover, its progress, reading time and the
// launcher icons; the later pages are charts. Made from dessen's apps/readstats.rs:
// the session-log reader and the chart widgets are its code.
//
// NEXT/PREV step a focus through the book, each icon, then the chart pages. CONFIRM opens
// the focus. BACK resumes the book from page 1 and returns there from a chart page.
// Build + check: build.sh
#![no_std]
#![allow(dead_code)]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    dsn_exit(99);
    loop {}
}

// The dessen crate without its runtime: crt0.S and the panic handler above stand in.
extern crate dessen;
use dessen::*;
include!("icons.rs"); // TILES, TILE

// sdk/dessen_abi.h
const BLACK: i32 = 1;
const LIGHT: i32 = 2;
const DARK: i32 = 3;
const SMALL: i32 = 0;
const BODY: i32 = 1;
const TITLE: i32 = 2;
const LEFT: i32 = 0;
const CENTER: i32 = 1;
const RIGHT: i32 = 2;
const BOLD: i32 = 1;
const ERR_UNAVAILABLE: i32 = -4;

const LOG: &[u8] = b"/.crosspoint/reading_sessions.jsonl";
const DAYS: usize = 53 * 7; // heatmap history, newest last
const NBOOKS: usize = 64;
const G: i32 = 28; // side gutter
const PAD: i32 = 12; // card padding
const GAP: i32 = 12; // between cards
const FIRST_CHART: usize = 1; // widget 0's tiles are on page 1 already
const WIDGETS: usize = 6;
const STATUS_Y: i32 = 10; // top of the clock / battery line
// The height the firmware keeps ready without PSRAM: CrosspointServices::HOME_COVER_HEIGHT.
const COVER_H: i32 = 360;
// Launcher icons, in TILES order: English and Vietnamese label, open_home destination (DSN_HOME_*).
const APPS: [(&str, &str, i32); 5] = [
    ("Library", "Thư viện", 1),
    ("Files", "Tệp", 0),
    ("Plugins", "Plugin", 2),
    ("Transfer", "Truyền", 4),
    ("Settings", "Cài đặt", 5),
];
const NAPPS: i32 = APPS.len() as i32;

// The firmware's menu language, read once at start: leaving Settings starts the app again.
static VIETNAMESE: AtomicBool = AtomicBool::new(false);

// The text in the menu language; English for any language but Vietnamese.
fn tr(en: &'static str, vi: &'static str) -> &'static [u8] {
    if VIETNAMESE.load(Relaxed) { vi.as_bytes() } else { en.as_bytes() }
}

// The book to continue: the first row of the recents shelf.
struct Home {
    rec: [u8; 1100],        // "path\ttitle\tauthor\t..." (DSN_SHELF_RECORD_MAX)
    f: [(usize, usize); 3], // path, title, author as ranges of rec
    percent: i32,           // 0..=100, or -1 if unknown
    cover: [u8; 16384],     // {u16 w, u16 h} + 1-bit rows, from dsn_book_cover; 360 tall fits up to 360 wide
    cover_n: usize,
    ring: bool,             // draw the focus ring (boards with buttons)
}

impl Home {
    fn field(&self, i: usize) -> &[u8] {
        &self.rec[self.f[i].0..self.f[i].1]
    }
    fn has_book(&self) -> bool {
        self.field(0).first() == Some(&b'/')
    }
    fn load(&mut self) {
        let n = dsn_recent_shelf(0, 1, &mut self.rec);
        let n = if n > 0 { (n as usize).min(self.rec.len()) } else { 0 };
        let (mut start, mut k) = (0, 0);
        for i in 0..n {
            let c = self.rec[i];
            if c == b'\t' || c == b'\n' {
                if k < 3 {
                    self.f[k] = (start, i);
                    k += 1;
                }
                start = i + 1;
                if c == b'\n' {
                    break;
                }
            }
        }
        if k < 2 {
            self.f[0] = (0, 0); // not a whole record
        }
        if self.has_book() {
            let p = dsn_book_progress(self.field(0));
            self.percent = if (0..=100).contains(&p) { p } else { -1 };
            let n = dsn_book_cover(&self.rec[self.f[0].0..self.f[0].1], COVER_H, &mut self.cover);
            self.cover_n = if n > 4 { (n as usize).min(self.cover.len()) } else { 0 };
        }
    }
}

#[derive(Clone, Copy)]
struct Book {
    key: u32,
    secs: u32,
    title: [u8; 80],
    tlen: usize,
}

struct Stats {
    end: u32,         // local day number (days since 1970) of day[DAYS - 1]: today
    day: [u32; DAYS], // seconds read per local day
    hour: [u32; 24],  // seconds by local hour the session started in
    books: [Book; NBOOKS],
    nbooks: usize,
    total: u32,
    sessions: u32,
    progress_bp: u32, // forward book progress, summed, in basis points
    err: i32,
}

// The value after `"key":`. A plain substring search is sound here: a quote
// inside a title or path is escaped (\"), so the pattern can't match in a string.
fn field<'a>(line: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    line.windows(key.len()).position(|w| w == key).map(|p| &line[p + key.len()..])
}

fn num(line: &[u8], key: &[u8]) -> i64 {
    let Some(v) = field(line, key) else { return 0 };
    let neg = v.first() == Some(&b'-');
    let mut n: i64 = 0;
    for &c in v[neg as usize..].iter().take(12) {
        if !c.is_ascii_digit() {
            break;
        }
        n = n * 10 + (c - b'0') as i64;
    }
    if neg { -n } else { n }
}

impl Stats {
    fn shift(&mut self, n: u32) {
        let n = (n as usize).min(DAYS);
        self.day.copy_within(n.., 0);
        self.day[DAYS - n..].fill(0);
    }

    fn add(&mut self, line: &[u8], have_clock: bool) {
        let start = num(line, b"\"start\":");
        let secs = num(line, b"\"secs\":");
        // Same sanity limits the firmware applies before uploading a session.
        if start < 946_684_800 || start > 0xf000_0000 || secs <= 0 || secs > 7 * 86400 {
            return;
        }
        let secs = secs as u32;
        let local = (start + num(line, b"\"tz\":").clamp(-720, 840) * 60) as u32;
        let d = local / 86400;
        if d > self.end {
            if have_clock {
                return; // dated in the future: measured with a wrong clock
            }
            // No clock: "today" is the newest session seen so far.
            self.shift(d - self.end);
            self.end = d;
        }
        // ponytail: a session counts wholly toward the day and hour it started in;
        // split at midnight/hour boundaries if late-night sessions look wrong.
        let ago = (self.end - d) as usize;
        if ago < DAYS {
            self.day[DAYS - 1 - ago] += secs;
        }
        self.hour[(local % 86400 / 3600) as usize] += secs;
        self.total += secs;
        self.sessions += 1;
        let from = num(line, b"\"from\":").clamp(0, 10000);
        let to = num(line, b"\"to\":").clamp(0, 10000);
        if to > from {
            self.progress_bp += (to - from) as u32;
        }

        let Some(doc) = field(line, b"\"doc\":\"") else { return };
        let mut key: u32 = 0x811c_9dc5; // FNV-1a of the document id
        for &c in doc.iter().take_while(|&&c| c != b'"') {
            key = (key ^ c as u32).wrapping_mul(0x0100_0193);
        }
        let i = match self.books[..self.nbooks].iter().position(|b| b.key == key) {
            Some(i) => i,
            None => {
                // ponytail: past NBOOKS distinct books the least-read one is dropped,
                // so its earlier time is lost from "Most read" (totals are unaffected).
                let i = if self.nbooks < NBOOKS {
                    self.nbooks += 1;
                    self.nbooks - 1
                } else {
                    let mut min = 0;
                    for j in 1..NBOOKS {
                        if self.books[j].secs < self.books[min].secs {
                            min = j;
                        }
                    }
                    min
                };
                let mut b = Book { key, secs: 0, title: [0; 80], tlen: 0 };
                let mut t = field(line, b"\"title\":\"").unwrap_or(b"").iter();
                while let Some(&c) = t.next() {
                    // JSON string: stop at the closing quote, take an escaped byte literally.
                    let c = match c {
                        b'"' => break,
                        b'\\' => *t.next().unwrap_or(&b'?'),
                        c => c,
                    };
                    if b.tlen == b.title.len() {
                        break;
                    }
                    b.title[b.tlen] = c;
                    b.tlen += 1;
                }
                // A cut inside a letter: drop the part of it that fitted.
                if let Err(e) = core::str::from_utf8(&b.title[..b.tlen]) {
                    if e.error_len().is_none() {
                        b.tlen = e.valid_up_to();
                    }
                }
                self.books[i] = b;
                i
            }
        };
        self.books[i].secs += secs;
    }

    fn load(&mut self, have_clock: bool) {
        let mut buf = [0u8; 2048];
        let (mut len, mut off, mut skip) = (0usize, 0u32, false);
        loop {
            let n = dsn_fs_read_at(LOG, off, &mut buf[len..]);
            if n <= 0 {
                // A missing log (IO error) just means nothing has been read yet.
                if n == ERR_UNAVAILABLE {
                    self.err = n;
                }
                return; // an unfinished last line is left out, as the firmware does
            }
            let n = (n as usize).min(buf.len() - len);
            off += n as u32;
            len += n;
            let mut s = 0;
            while let Some(p) = buf[s..len].iter().position(|&c| c == b'\n') {
                if !skip {
                    self.add(&buf[s..s + p], have_clock);
                }
                skip = false;
                s += p + 1;
            }
            buf.copy_within(s..len, 0);
            len -= s;
            if len == buf.len() {
                // A line longer than the buffer: drop it through its newline.
                len = 0;
                skip = true;
            }
        }
    }

    // (current, best) runs of consecutive days with reading. Today not having
    // been read yet doesn't break the current streak.
    fn streaks(&self) -> (u32, u32) {
        let (mut best, mut run) = (0, 0);
        for &d in self.day.iter() {
            run = if d > 0 { run + 1 } else { 0 };
            best = best.max(run);
        }
        let mut cur = 0;
        let skip = (self.day[DAYS - 1] == 0) as usize;
        for &d in self.day.iter().rev().skip(skip) {
            if d == 0 {
                break;
            }
            cur += 1;
        }
        (cur, best) // ponytail: "best" only sees the last 53 weeks
    }
}

// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm), y >= 1970.
fn days_from_civil(y: u32, m: u32, d: u32) -> u32 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y / 400, y % 400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

// A tiny string builder for labels.
struct S {
    b: [u8; 24],
    n: usize,
}

impl S {
    fn new() -> S {
        S { b: [0; 24], n: 0 }
    }
    fn s(mut self, t: &[u8]) -> S {
        for &c in t {
            if self.n < self.b.len() {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        self
    }
    fn n(self, v: u32) -> S {
        let mut d = [0u8; 10];
        let (mut i, mut v) = (d.len(), v);
        loop {
            i -= 1;
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.s(&d[i..])
    }
    fn get(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

// "45m", "5h 45m", "123h"; "45 phút", "5h 45p", "123h"
fn dur(secs: u32) -> S {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    match h {
        0 => S::new().n(m).s(tr("m", " phút")),
        1..=99 => S::new().n(h).s(b"h ").n(m).s(tr("m", "p")),
        _ => S::new().n(h).s(b"h"),
    }
}

fn days(n: u32) -> S {
    S::new().n(n).s(if n == 1 { tr(" day", " ngày") } else { tr(" days", " ngày") })
}

fn text(x: i32, y: i32, w: i32, h: i32, s: &[u8], font: i32, align: i32, flags: i32) {
    dsn_text_box(x, y, w, h, s, font, align, 1, flags);
}

fn text_w(s: &[u8], font: i32, flags: i32) -> i32 {
    (dsn_measure_text(s, font, flags) >> 16) as i32
}

struct Ui {
    w: i32,
    h: i32,
    ls: i32, // line heights: small, body, title. Everything is sized from these,
    lb: i32, // so the layout scales with the board's fonts.
    lt: i32,
}

impl Ui {
    // Height of a card's label row; content starts this far below the card top.
    fn head(&self) -> i32 {
        PAD / 2 + self.ls + 6
    }

    fn card(&self, x: i32, y: i32, w: i32, h: i32, label: &[u8]) {
        dsn_stroke(x, y, w, h, BLACK, 1, 8, 15);
        text(x + PAD, y + PAD / 2, w - 2 * PAD, self.ls, label, SMALL, LEFT, 0);
    }

    // Four label/value tiles: one row on a wide screen, 2x2 otherwise.
    fn tiles(&self, y: i32, draw: bool, t: [(&[u8], S); 4]) -> i32 {
        let w = self.w - 2 * G;
        let cols = if w >= 640 { 4 } else { 2 };
        let th = self.head() + self.lt + PAD;
        let rows = 4 / cols;
        if draw {
            let tw = (w - (cols - 1) * GAP) / cols;
            for (i, (label, value)) in t.iter().enumerate() {
                let (c, r) = (i as i32 % cols, i as i32 / cols);
                let (x, y) = (G + c * (tw + GAP), y + r * (th + GAP));
                self.card(x, y, tw, th, label);
                let v = value.get();
                let font = if text_w(v, TITLE, BOLD) > tw - 2 * PAD { BODY } else { TITLE };
                text(x + PAD, y + self.head(), tw - 2 * PAD, self.lt, v, font, LEFT, BOLD);
            }
        }
        rows * th + (rows - 1) * GAP
    }

    // Draws widget `i` at `y` when `draw`; returns its height (0 = nothing to show).
    fn widget(&self, st: &Stats, i: usize, y: i32, draw: bool) -> i32 {
        let (x, w) = (G, self.w - 2 * G);
        let inner = w - 2 * PAD;
        let (ls, lb) = (self.ls, self.lb);
        let top = y + self.head();
        let week = &st.day[DAYS - 7..];
        let wd = (st.end + 4) % 7; // weekday of today, 0 = Sunday
        match i {
            0 => {
                let (cur, _) = st.streaks();
                let t: [(&[u8], S); 4] = [
                    (tr("Today", "Hôm nay"), dur(st.day[DAYS - 1])),
                    (tr("Last 7 days", "7 ngày qua"), dur(week.iter().sum())),
                    (tr("Streak", "Liên tiếp"), days(cur)),
                    (tr("Total time", "Tổng thời gian"), dur(st.total)),
                ];
                self.tiles(y, draw, t)
            }
            1 => {
                // Contribution grid: a column per week (newest right), Sunday on top.
                let cell = ls * 3 / 4;
                let pitch = cell + (cell / 4).max(2);
                let cols = ((inner + pitch - cell) / pitch).min(53);
                let h = self.head() + 7 * pitch - (pitch - cell) + PAD;
                if !draw {
                    return h;
                }
                self.card(x, y, w, h, S::new().s(tr("Last ", "")).n(cols as u32).s(tr(" weeks", " tuần qua")).get());
                let shade = |cx: i32, cy: i32, level: i32| match level {
                    0 => dsn_stroke(cx, cy, cell, cell, LIGHT, 1, 0, 0),
                    l => dsn_fill(cx, cy, cell, cell, [LIGHT, DARK, BLACK][l as usize - 1]),
                };
                for l in 0..4 {
                    shade(x + w - PAD - (4 - l) * pitch + (pitch - cell), y + PAD / 2 + (ls - cell) / 2, l);
                }
                let left = x + (w - cols * pitch + (pitch - cell)) / 2;
                for c in 0..cols {
                    for r in 0..7 {
                        let ago = (cols - 1 - c) * 7 + wd as i32 - r;
                        if ago < 0 {
                            continue; // later this week
                        }
                        let level = match st.day[DAYS - 1 - ago as usize] / 60 {
                            0 => 0,
                            1..=14 => 1,
                            15..=44 => 2,
                            _ => 3,
                        };
                        shade(left + c * pitch, top + r * pitch, level);
                    }
                }
                h
            }
            2 => {
                // Bars for the last seven days, minutes on top, weekday below.
                let ah = 4 * ls;
                let h = self.head() + ls + ah + 4 + ls + PAD;
                if !draw {
                    return h;
                }
                self.card(x, y, w, h, tr("Last 7 days (minutes)", "7 ngày qua (phút)"));
                let max = week.iter().copied().max().unwrap_or(0).max(1);
                let cw = inner / 7;
                let base = top + ls + ah;
                for (k, &secs) in week.iter().enumerate() {
                    let cx = x + PAD + k as i32 * cw;
                    let bh = if secs > 0 { ((secs / 60 * ah as u32 / (max / 60).max(1)) as i32).clamp(2, ah) } else { 0 };
                    dsn_fill(cx + cw / 5, base - bh, cw * 3 / 5, bh, BLACK);
                    if secs > 0 {
                        text(cx, base - bh - ls, cw, ls, S::new().n(secs / 60).get(), SMALL, CENTER, 0);
                    }
                    let name = (wd as usize + 1 + k) % 7 * 2;
                    text(cx, base + 4, cw, ls, &tr("SuMoTuWeThFrSa", "CNT2T3T4T5T6T7")[name..name + 2], SMALL, CENTER, 0);
                }
                dsn_line(x + PAD, base, x + w - PAD, base, 1, DARK);
                h
            }
            3 => {
                // When in the day reading happens: 24 bars, one per hour.
                let ah = 3 * ls;
                let h = self.head() + ah + 4 + ls + PAD;
                if !draw {
                    return h;
                }
                self.card(x, y, w, h, tr("Time of day", "Giờ đọc trong ngày"));
                let max = st.hour.iter().copied().max().unwrap_or(0).max(1);
                let cw = inner / 24;
                let left = x + (w - 24 * cw) / 2;
                let base = top + ah;
                for (k, &secs) in st.hour.iter().enumerate() {
                    let cx = left + k as i32 * cw;
                    let bh = if secs > 0 { ((secs / 60 * ah as u32 / (max / 60).max(1)) as i32).clamp(2, ah) } else { 0 };
                    dsn_fill(cx + 1, base - bh, (cw - 2).max(1), bh, BLACK);
                    if k % 6 == 0 {
                        text(cx, base + 4, 6 * cw, ls, S::new().n(k as u32).s(b":00").get(), SMALL, LEFT, 0);
                    }
                }
                dsn_line(left, base, left + 24 * cw, base, 1, DARK);
                h
            }
            4 => {
                let n = st.nbooks.min(3);
                let row = lb + 4 + 6 + 10;
                let h = self.head() + n as i32 * row + PAD - 10;
                if n == 0 || !draw {
                    return if n == 0 { 0 } else { h };
                }
                self.card(x, y, w, h, tr("Most read", "Đọc nhiều nhất"));
                let mut picked = [usize::MAX; 3];
                for k in 0..n {
                    let mut best = usize::MAX;
                    for j in 0..st.nbooks {
                        if !picked[..k].contains(&j) && (best == usize::MAX || st.books[j].secs > st.books[best].secs) {
                            best = j;
                        }
                    }
                    picked[k] = best;
                    let b = &st.books[best];
                    let ry = top + k as i32 * row;
                    let time = dur(b.secs);
                    let tw = text_w(time.get(), SMALL, 0) + 8;
                    let title: &[u8] = if b.tlen > 0 { &b.title[..b.tlen] } else { tr("Untitled", "Không có tiêu đề") };
                    text(x + PAD, ry, inner - tw, lb, title, BODY, LEFT, 0);
                    text(x + w - PAD - tw, ry, tw, lb, time.get(), SMALL, RIGHT, 0);
                    let top_secs = st.books[picked[0]].secs;
                    let bw = ((b.secs / 60) * inner as u32 / (top_secs / 60).max(1)) as i32;
                    dsn_fill(x + PAD, ry + lb + 4, inner, 6, LIGHT);
                    dsn_fill(x + PAD, ry + lb + 4, bw.clamp(2, inner), 6, BLACK);
                }
                h
            }
            _ => {
                let (_, best) = st.streaks();
                let tenths = st.progress_bp / 1000; // 10000 bp = one whole book
                let t: [(&[u8], S); 4] = [
                    (tr("Sessions", "Số phiên đọc"), S::new().n(st.sessions)),
                    (tr("Average session", "Trung bình mỗi phiên"), dur(st.total / st.sessions.max(1))),
                    (tr("Best streak", "Chuỗi ngày dài nhất"), days(best)),
                    (tr("Books' worth read", "Quy đổi ra số sách"), S::new().n(tenths / 10).s(tr(".", ",")).n(tenths % 10)),
                ];
                self.tiles(y, draw, t)
            }
        }
    }

    fn top(&self) -> i32 {
        STATUS_Y + self.ls + 11 // just the status line above the content
    }

    // Lays the charts out over the pages after the first; draws those on `page` when `draw`.
    // Returns the page count, page 1 included.
    fn charts(&self, st: &Stats, page: i32, draw: bool) -> i32 {
        if st.sessions == 0 {
            return 1;
        }
        let top = self.top();
        let (mut p, mut y) = (1, top);
        for i in FIRST_CHART..WIDGETS {
            let h = self.widget(st, i, 0, false);
            if h == 0 {
                continue;
            }
            if y > top && y + h > self.h - PAD {
                p += 1;
                y = top;
            }
            if draw && p == page {
                self.widget(st, i, y, true);
            }
            y += h + GAP;
        }
        p + 1
    }

    // Tops of page 1's stat row and icon row, which are pinned to the bottom.
    fn rows(&self) -> (i32, i32) {
        let icons = self.h - PAD - self.ls - 6 - TILE;
        (icons - 16 - self.ls - self.lt - 2, icons)
    }

    // Page 1's book: cover, title, author, progress, in the room above the stat row.
    fn book(&self, home: &Home, focus: bool) {
        let (x, w) = (G, self.w - 2 * G);
        let (top, bottom) = (self.top(), self.rows().0 - 12);
        let (ls, lt) = (self.ls, self.lt);
        let title = home.field(1);
        let bar = if home.percent >= 0 { ls + 8 } else { 0 };
        let author = if home.field(2).is_empty() { 0 } else { ls + 2 };
        let (mut cw, mut ch) = (0, 0);
        if home.cover_n > 4 {
            let c = &home.cover;
            (cw, ch) = (c[0] as i32 | (c[1] as i32) << 8, c[2] as i32 | (c[3] as i32) << 8);
        }
        // As many title lines as its width needs (a tenth more for uneven wrapping) and there is room for.
        let free = bottom - top - ch - 14 - author - bar;
        let most = if ch > 0 { 2 } else { 5 };
        let need = match text_w(title, TITLE, BOLD) {
            tw if tw <= w - 2 * PAD => 1,
            tw => tw * 11 / 10 / (w - 2 * PAD) + 1,
        };
        let lines = need.min(free / lt).clamp(1, most);
        let used = ch + 14 + lines * lt + author + bar;
        let mut y = top + ((bottom - top - used) / 2).max(0);
        if ch > 0 {
            let cx = (self.w - cw) / 2;
            dsn_bitmap(cx, y, cw, ch, &home.cover[4..home.cover_n], cw, ch, 1, 0, BLACK, 0); // BW, centered
            dsn_stroke(cx, y, cw, ch, BLACK, 1, 0, 0);
            if focus {
                dsn_stroke(cx - 7, y - 7, cw + 14, ch + 14, BLACK, 3, 8, 15);
            }
            y += ch + 14;
        } else {
            y += 14;
            if focus {
                dsn_stroke(x, y - 20, w, used - 14 + 40, BLACK, 3, 8, 15);
            }
        }
        dsn_text_box(x + PAD, y, w - 2 * PAD, lines * lt, title, TITLE, CENTER, lines, BOLD);
        y += lines * lt;
        if author > 0 {
            text(x + PAD, y + 2, w - 2 * PAD, ls, home.field(2), SMALL, CENTER, 0);
            y += author;
        }
        if home.percent >= 0 {
            let label = S::new().n(home.percent as u32).s(b"%");
            let pw = text_w(b"100%", SMALL, 0) + 10;
            let bw = w * 2 / 3 - pw;
            let (bx, by) = ((self.w - bw - pw) / 2, y + 8 + ls / 2 - 5);
            dsn_fill_round(bx, by, bw, 10, LIGHT, 5, 15);
            if home.percent > 0 {
                dsn_fill_round(bx, by, (bw * home.percent / 100).max(10), 10, BLACK, 5, 15);
            }
            text(bx + bw, y + 8, pw, ls, label.get(), SMALL, RIGHT, 0);
        }
    }

    // Today, the last seven days and the streak, in one row.
    fn stats(&self, st: &Stats) {
        let (cur, _) = st.streaks();
        let t: [(&[u8], S); 3] = [
            (tr("Today", "Hôm nay"), dur(st.day[DAYS - 1])),
            (tr("7 days", "7 ngày"), dur(st.day[DAYS - 7..].iter().sum())),
            (tr("Streak", "Liên tiếp"), days(cur)),
        ];
        let (y, _) = self.rows();
        let cw = (self.w - 2 * G) / 3;
        dsn_line(G, y - 8, self.w - G, y - 8, 1, DARK);
        for (i, (label, value)) in t.iter().enumerate() {
            let x = G + i as i32 * cw;
            text(x, y, cw, self.ls, label, SMALL, CENTER, 0);
            text(x, y + self.ls + 2, cw, self.lt, value.get(), TITLE, CENTER, BOLD);
        }
    }

    fn icon_at(&self, x: i32, y: i32) -> Option<i32> {
        let i = (x - G) / ((self.w - 2 * G) / NAPPS);
        if x >= G && y >= self.rows().1 && i < NAPPS { Some(i) } else { None }
    }

    fn icons(&self, sel: i32) {
        let (_, y) = self.rows();
        let cw = (self.w - 2 * G) / NAPPS;
        for (i, &(en, vi, _)) in APPS.iter().enumerate() {
            let cx = G + i as i32 * cw;
            let x = cx + (cw - TILE) / 2;
            let on = sel == i as i32;
            dsn_bitmap(x, y, TILE, TILE, &TILES[i], TILE, TILE, 1, 0, BLACK, 0); // BW, centered
            if on {
                dsn_stroke(x - 6, y - 6, TILE + 12, TILE + 12, BLACK, 3, 20, 15);
            }
            text(cx, y + TILE + 6, cw, self.ls, tr(en, vi), SMALL, CENTER, if on { BOLD } else { 0 });
        }
    }

    // Draws focus stop `stop`'s page; returns the page count.
    fn render(&self, st: &Stats, home: &Home, stop: i32) -> i32 {
        dsn_clear();
        let page = page_of(stop);
        let pages = self.charts(st, page, true);
        let (x, w, ls) = (G, self.w - 2 * G, self.ls);
        if page == 0 {
            if home.has_book() {
                self.book(home, home.ring && stop == 0);
            } else {
                let y = (self.top() + self.rows().0) / 2 - self.lb;
                let none = tr(
                    "No books yet. Send one with Transfer, or pick one in Files.",
                    "Chưa có sách. Gửi sách ở mục Truyền hoặc chọn trong mục Tệp.",
                );
                dsn_text_box(x, y, w, 2 * self.lb, none, BODY, CENTER, 2, 0);
            }
            if st.err == ERR_UNAVAILABLE {
                text(x, self.rows().0, w, ls, tr("Reading stats need newer firmware.", "Cần firmware mới hơn để xem thống kê đọc."), SMALL, CENTER, 0);
            } else {
                self.stats(st);
            }
            self.icons(if home.ring { stop - 1 } else { -1 });
        }
        // Status line (a home screen draws its own): clock, page, battery.
        let mut c = [0u8; 8]; // dsn_clock_t: hour and minute are bytes 4 and 5
        if dsn_clock(&mut c) >= 0 && c[0] | c[1] != 0 {
            let t = S::new().n(c[4] as u32 / 10).n(c[4] as u32 % 10).s(b":").n(c[5] as u32 / 10).n(c[5] as u32 % 10);
            text(x, STATUS_Y, w / 3, ls, t.get(), SMALL, LEFT, 0);
        }
        if pages > 1 {
            text(x + w / 3, STATUS_Y, w / 3, ls, S::new().n(page as u32 + 1).s(b"/").n(pages as u32).get(), SMALL, CENTER, 0);
        }
        let b = dsn_battery(); // percent in the low byte, power state above it
        if b >= 0 {
            text(x + w - w / 3, STATUS_Y, w / 3, ls, S::new().n(b as u32 & 0xff).s(b"%").get(), SMALL, RIGHT, 0);
        }
        // Back, confirm, previous, next.
        dsn_button_hints(match (page, home.has_book()) {
            (0, true) => tr("Resume\nOpen\nPrev\nNext", "Đọc tiếp\nMở\nTrước\nSau"),
            (0, false) => tr("\nOpen\nPrev\nNext", "\nMở\nTrước\nSau"),
            _ => tr("Home\n\nPrev\nNext", "Trang chủ\n\nTrước\nSau"),
        });
        pages
    }
}

// The focus NEXT/PREV step through: stop 0 is the book, stops 1..=NAPPS the icons, and one
// stop per chart page after that.
fn page_of(stop: i32) -> i32 {
    (stop - NAPPS).max(0)
}

// Opens what focus stop `stop` stands for; open_* end the app when they succeed.
fn open(home: &Home, stop: i32) {
    match stop {
        0 if home.has_book() => dsn_open_book(home.field(0)),
        s if (1..=NAPPS).contains(&s) => dsn_open_home(APPS[s as usize - 1].2),
        _ => 0,
    };
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    let mut code = [0u8; 8]; // "VI" from the firmware, BCP 47 elsewhere
    VIETNAMESE.store(dsn_locale(&mut code) >= 2 && code[..2].eq_ignore_ascii_case(b"vi"), Relaxed);
    // dsn_clock_t: u16 year, month, day, ... in local time.
    let mut c = [0u8; 8];
    let year = if dsn_clock(&mut c) >= 0 { c[0] as u32 | (c[1] as u32) << 8 } else { 0 };
    let have_clock = year >= 2000 && (1..=12).contains(&c[2]) && (1..=31).contains(&c[3]);
    let today = if have_clock { days_from_civil(year, c[2] as u32, c[3] as u32) } else { 0 };
    let mut st = Stats {
        end: today,
        day: [0; DAYS],
        hour: [0; 24],
        books: [Book { key: 0, secs: 0, title: [0; 80], tlen: 0 }; NBOOKS],
        nbooks: 0,
        total: 0,
        sessions: 0,
        progress_bp: 0,
        err: 0,
    };
    st.load(have_clock);

    let scr = dsn_screen();
    let mut info = [0u8; 24]; // dsn_device_info: has_buttons is byte 19, hint_height bytes 22-23
    dsn_device(&mut info);
    let ui = Ui {
        w: (scr >> 16) as i32,
        h: (scr & 0xffff) as i32 - (info[22] as i32 | (info[23] as i32) << 8),
        ls: dsn_line_height(SMALL),
        lb: dsn_line_height(BODY),
        lt: dsn_line_height(TITLE),
    };
    let mut home = Home { rec: [0; 1100], f: [(0, 0); 3], percent: -1, cover: [0; 16384], cover_n: 0, ring: info[19] != 0 };
    home.load();
    let mut stop = if home.has_book() { 0 } else { 1 };
    let first = stop;
    loop {
        let pages = ui.render(&st, &home, stop);
        dsn_refresh();
        let last = NAPPS + pages - 1;
        stop = loop {
            let e = dsn_wait_event();
            let (x, y) = ((e >> 8 & 0xfff) as i32, (e >> 20 & 0xfff) as i32);
            let page = page_of(stop);
            let to_page = |p: i32| if p <= 0 { first } else { (NAPPS + p).min(last) };
            let next = match e & 0xff {
                1 => {
                    open(&home, stop); // CONFIRM
                    stop
                }
                2 if page > 0 => first, // BACK on a chart page: page 1
                2 => {
                    if !home.has_book() {
                        return 0; // nothing to resume: the built-in home
                    }
                    open(&home, 0);
                    stop
                }
                3 => (stop - 1).max(first),      // PREV
                4 => (stop + 1).min(last),       // NEXT
                7 | 9 => to_page(page + 1),      // swipe up / left
                8 | 10 => to_page(page - 1),     // swipe down / right
                5 if page == 0 => {
                    match ui.icon_at(x, y) {
                        Some(i) => open(&home, i + 1),
                        None => open(&home, 0),
                    }
                    stop
                }
                _ => stop,
            };
            if next != stop {
                break next;
            }
        };
    }
}
