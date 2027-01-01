#!/usr/bin/env python3
"""Draw a made-up book cover as the firmware's 1-bit {u16 w, u16 h} + rows: cover.py <out>."""
import struct, sys
from PIL import Image, ImageDraw

W, H = 240, 360
im = Image.new("L", (W, H), 225)
d = ImageDraw.Draw(im)
for y in range(H):
    d.line((0, y, W, y), fill=int(235 - 120 * y / H))
d.ellipse((130, 40, 200, 110), fill=255)
for k, (shade, base) in enumerate(((150, 210), (95, 250), (30, 300))):
    pts = [(0, H)] + [(x, base - int(38 * abs(((x + 47 * k) % 120) / 60 - 1))) for x in range(0, W + 1, 4)] + [(W, H)]
    d.polygon(pts, fill=shade)
for i in range(7):
    d.rectangle((28 + i * 9, 150 - i * 6, 33 + i * 9, 235), fill=40)
d.rectangle((0, 0, W, 26), fill=20)
d.rectangle((18, 318, W - 18, 324), fill=235)
d.rectangle((60, 332, W - 60, 336), fill=235)
bits = im.convert("1")  # Floyd-Steinberg, as the firmware's thumbnails are dithered
px = bits.load()
rows = bytearray()
for y in range(H):
    row = bytearray((W + 7) // 8)
    for x in range(W):
        if px[x, y] == 0:
            row[x >> 3] |= 0x80 >> (x & 7)
    rows += row
open(sys.argv[1], "wb").write(struct.pack("<HH", W, H) + rows)
