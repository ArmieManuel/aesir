#!/usr/bin/env python3
"""Renders the Aesir placeholder icon set from the geometry in aesir.svg.

Writes <size>x<size>.png and icon.ico into the given output directory using only the
standard library, so it runs unchanged on the Linux and Windows CI runners.
"""
import math
import os
import struct
import sys
import zlib

BG = (0x14, 0x16, 0x1C)
FG = (0xE8, 0xE6, 0xDF)
STROKE_HALF_WIDTH = 28.0
# Must match the paths in app/channels/aesir/icon/aesir.svg (512-unit canvas).
SEGMENTS = [
    ((110, 420), (256, 100)),
    ((256, 100), (402, 420)),
    ((170, 330), (342, 330)),
]
PNG_SIZES = [16, 32, 48, 64, 128, 256, 512]
ICO_SIZES = [16, 32, 48, 64, 256]
BASE = 512
SUPERSAMPLE = 2


def dist_to_segment(px, py, a, b):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    t = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)
    t = max(0.0, min(1.0, t))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def render_base():
    """Returns BASE*BASE rows of (r, g, b) tuples with antialiased edges."""
    rows = []
    n = SUPERSAMPLE
    for y in range(BASE):
        row = []
        for x in range(BASE):
            hits = 0
            for sy in range(n):
                for sx in range(n):
                    px = x + (sx + 0.5) / n
                    py = y + (sy + 0.5) / n
                    if any(dist_to_segment(px, py, a, b) <= STROKE_HALF_WIDTH for a, b in SEGMENTS):
                        hits += 1
            cov = hits / (n * n)
            row.append(tuple(round(BG[i] + (FG[i] - BG[i]) * cov) for i in range(3)))
        rows.append(row)
    return rows


def downscale(rows, size):
    if size == BASE:
        return rows
    k = BASE // size
    out = []
    for y in range(size):
        row = []
        for x in range(size):
            acc = [0, 0, 0]
            for dy in range(k):
                src = rows[y * k + dy]
                for dx in range(k):
                    p = src[x * k + dx]
                    acc[0] += p[0]
                    acc[1] += p[1]
                    acc[2] += p[2]
            div = k * k
            row.append((acc[0] // div, acc[1] // div, acc[2] // div))
        out.append(row)
    return out


def chunk(tag, data):
    body = tag + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def encode_png(rows):
    size = len(rows)
    raw = b"".join(b"\x00" + bytes(c for px in row for c in px) for row in rows)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def encode_dib(rows):
    """32-bit BGRA DIB (bottom-up) plus an all-opaque AND mask, as ICO entries expect."""
    size = len(rows)
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = b"".join(
        bytes(c for r, g, b in row for c in (b, g, r, 255)) for row in reversed(rows)
    )
    mask_row = b"\x00" * (((size + 31) // 32) * 4)
    return header + pixels + mask_row * size


def encode_ico(images):
    """images: list of (size, rows). Sizes under 256 use DIB entries, 256 uses PNG."""
    entries = []
    for size, rows in images:
        data = encode_png(rows) if size >= 256 else encode_dib(rows)
        entries.append((size, data))
    out = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    blobs = b""
    for size, data in entries:
        dim = 0 if size >= 256 else size
        out += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
        blobs += data
    return out + blobs


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: gen_icons.py <output-dir>")
    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)
    base = render_base()
    scaled = {size: downscale(base, size) for size in PNG_SIZES}
    for size, rows in scaled.items():
        with open(os.path.join(out_dir, f"{size}x{size}.png"), "wb") as f:
            f.write(encode_png(rows))
    with open(os.path.join(out_dir, "icon.ico"), "wb") as f:
        f.write(encode_ico([(s, scaled[s]) for s in ICO_SIZES]))
    print(f"Wrote Aesir icon set to {out_dir}")


if __name__ == "__main__":
    main()
