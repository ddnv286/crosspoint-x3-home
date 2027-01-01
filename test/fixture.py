#!/usr/bin/env python3
"""Write sample SD-card contents for the desktop runner: fixture.py <case> <fs-root>.

Hand-worked totals for `normal`, with "now" = 2027-01-01 21:40 UTC:
  today 20m + 12m = 32m; 7 days = 32m + 45m (yesterday) + 60m + 30m + 83m = 250m = 4h 10m;
  streak = 6 days (0..5 ago), then a gap at 6, then 25m at 7 days ago (outside the 7 days).
"""
import json, os, sys

NOW = int(os.environ["DESSEN_NOW"])
DOC = {"Piranesi": "a" * 32, "Dune": "b" * 32, "The Left Hand of Darkness": "c" * 32}
VI = "aa" + "Đường về nhà " * 9  # byte 80 falls inside a letter
DOC[VI] = "d" * 32


def session(title, days_ago, minutes, back=0):
    return json.dumps({"doc": DOC[title], "start": NOW - days_ago * 86400 - back, "secs": minutes * 60, "tz": 0,
                       "from": 1000, "to": 1500, "title": title, "path": "/Books/x.epub"}, separators=(",", ":"), ensure_ascii=False)


case, root = sys.argv[1], sys.argv[2]
shelf = {
    "normal": "/Books/piranesi.epub\tPiranesi\tSusanna Clarke\t57\n",
    "nocover": "/Books/piranesi.epub\tPiranesi\tSusanna Clarke\t57\n",
    "long": "/Books/long.epub\tThe Strange and Wonderful History of an Extraordinarily Long Title That Never Seems to End, Volume II\t"
            "A Writer with a Remarkably Long Name and a Second Author\t3\n",
    "vititle": f"/Books/vi.epub\t{VI}\tNguyễn Nhật Ánh\t57\n",
    "empty": "", "nohistory": "/Books/piranesi.epub\tPiranesi\tSusanna Clarke\t0\n",
}[case]
lines = []
if case not in ("empty", "nohistory"):
    lines = [session("Dune", d, 20 + d * 7 % 50) for d in range(60, 8, -1) if d % 5]
    lines += [session("Dune", 7, 25), session("The Left Hand of Darkness", 5, 15), session("Dune", 4, 45),
              session("Piranesi", 3, 23), session("Piranesi", 2, 90), "not json", "x" * 3000,
              session("Piranesi", 1, 45), session("Piranesi", 0, 20, 7200), session("Piranesi", 0, 12),
              session("Piranesi", -3, 99)]  # the last is dated in the future: ignored
if case == "vititle":
    lines = [session(VI, 0, 30)]
os.makedirs(os.path.join(root, ".dessen"), exist_ok=True)
os.makedirs(os.path.join(root, ".crosspoint"), exist_ok=True)
open(os.path.join(root, ".dessen", "shelf.tsv"), "w", encoding="utf-8").write(shelf)
if lines:
    with open(os.path.join(root, ".crosspoint", "reading_sessions.jsonl"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n" + session("Dune", 0, 166))  # unfinished last line: ignored
