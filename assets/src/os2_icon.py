#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Write an OS/2 colour icon from PNG pictures: one bitmap array with an
entry per picture (e.g. 16, 32 and 64 pels: the mini icon, the icon and its
render for a display scale), in the documented OS/2 bitmap file format (the
layout samples/pm_hidpi_test/make_icons.py and src/loader/pointer_codec.rs
use; no other tool).

Each entry is a BFT_COLORICON: its AND / XOR masks (1 bit a pel, the XOR
mask in the lower half of the rows) and its colours (24 bits a pel, no
palette). OS/2 icons have no alpha: a pel at least half opaque is drawn in
its own colour, a fainter one is transparent (AND 1, XOR 0), as Warpine
reads a picture's alpha elsewhere.

Usage: os2_icon.py OUT.ico PICTURE.png...
The PNGs: 8 bits a sample, RGB or RGBA, not interlaced (as Inkscape and
ImageMagick write them), square.
"""
import struct
import sys
import zlib

BFT_BITMAPARRAY = 0x4142
BFT_COLORICON = 0x4943
FILE_HEADER_LEN = 26           # BITMAPFILEHEADER with its 12-byte info header
ARRAY_HEADER_LEN = 14          # BITMAPARRAYFILEHEADER's fields before it
ARRAY_CB_SIZE = 40             # its cbSize, as OS/2's own files give it
BW_TABLE = bytes([0, 0, 0, 0xFF, 0xFF, 0xFF])  # black, white (blue, green, red)
OPAQUE_FROM = 0x80             # alpha at least this: the pel is drawn
MAX_SIZE = 256

PNG_SIGNATURE = b'\x89PNG\r\n\x1a\n'
COLOR_RGB, COLOR_RGBA = 2, 6


def paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def read_png(path):
    """(width, height, rows of (r, g, b, a) tuples, top row first)."""
    data = open(path, 'rb').read()
    if not data.startswith(PNG_SIGNATURE):
        sys.exit(f'{path}: not a PNG')
    at, idat, header = len(PNG_SIGNATURE), b'', None
    while at + 8 <= len(data):
        length, kind = struct.unpack('>I4s', data[at:at + 8])
        body = data[at + 8:at + 8 + length]
        crc = data[at + 8 + length:at + 12 + length]
        if len(body) != length or len(crc) != 4 or struct.unpack('>I', crc)[0] != zlib.crc32(kind + body):
            sys.exit(f'{path}: a {kind!r} chunk cut short or damaged')
        if kind == b'IHDR':
            header = struct.unpack('>IIBBBBB', body)
        elif kind == b'IDAT':
            idat += body
        elif kind == b'IEND':
            break
        at += 12 + length
    if header is None:
        sys.exit(f'{path}: no IHDR')
    w, h, depth, color, _, _, interlace = header
    if depth != 8 or color not in (COLOR_RGB, COLOR_RGBA) or interlace:
        sys.exit(f'{path}: wants 8-bit RGB or RGBA, not interlaced')
    bpp = 4 if color == COLOR_RGBA else 3
    try:
        raw = zlib.decompress(idat)
    except zlib.error as e:
        sys.exit(f'{path}: its picture data does not unpack: {e}')
    stride = w * bpp
    if len(raw) < h * (stride + 1):
        sys.exit(f'{path}: its picture data is cut short')
    rows, prev = [], bytearray(stride)
    for y in range(h):
        start = y * (stride + 1)
        kind, line = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        for i in range(stride):
            left = line[i - bpp] if i >= bpp else 0
            up, corner = prev[i], (prev[i - bpp] if i >= bpp else 0)
            if kind == 1:
                line[i] = (line[i] + left) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + up) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + (left + up) // 2) & 0xFF
            elif kind == 4:
                line[i] = (line[i] + paeth(left, up, corner)) & 0xFF
            elif kind != 0:
                sys.exit(f'{path}: unknown filter {kind}')
        prev = line
        rows.append([tuple(line[x * bpp:x * bpp + 3]) + ((line[x * bpp + 3],) if bpp == 4 else (0xFF,))
                     for x in range(w)])
    return w, h, rows


def padded(n_bytes):
    return (n_bytes + 3) // 4 * 4


def file_header(off_bits, cx, cy, bits):
    """A BITMAPFILEHEADER of a colour icon with its BITMAPINFOHEADER."""
    return struct.pack('<HIhhIIHHHH', BFT_COLORICON, FILE_HEADER_LEN, 0, 0, off_bits, 12, cx, cy, 1, bits)


def mask_rows(n, bit):
    """n rows (bottom-up) of n mask bits, bit(x, y) with y from the top."""
    out = b''
    for y in reversed(range(n)):
        row = bytearray(padded((n + 7) // 8))
        for x in range(n):
            if bit(x, y):
                row[x // 8] |= 0x80 >> (x % 8)
        out += bytes(row)
    return out


def entry(n, rows, base):
    """One icon of n x n pels whose headers start at file offset `base`."""
    opaque = lambda x, y: rows[y][x][3] >= OPAQUE_FROM
    # XOR mask (the lower rows) all 0; AND mask 1 where transparent.
    masks = mask_rows(n, lambda x, y: False) + mask_rows(n, lambda x, y: not opaque(x, y))
    colors = b''
    for y in reversed(range(n)):
        row = bytearray()
        for x in range(n):
            r, g, b, _ = rows[y][x]
            row += bytes([b, g, r]) if opaque(x, y) else bytes(3)
        colors += bytes(row) + bytes(padded(len(row)) - len(row))
    headers_len = 2 * FILE_HEADER_LEN + len(BW_TABLE)
    mask_off = base + headers_len
    color_off = mask_off + len(masks)
    return (file_header(mask_off, n, 2 * n, 1) + BW_TABLE
            + file_header(color_off, n, n, 24) + masks + colors)


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    pictures = []
    for path in sys.argv[2:]:
        w, h, rows = read_png(path)
        if w != h or not 0 < w <= MAX_SIZE:
            sys.exit(f'{path}: wants a square picture of at most {MAX_SIZE} pels')
        pictures.append((w, rows))
    out = b''
    for i, (n, rows) in enumerate(pictures):
        at = len(out)
        body = entry(n, rows, at + ARRAY_HEADER_LEN)
        nxt = 0 if i + 1 == len(pictures) else at + ARRAY_HEADER_LEN + len(body)
        out += struct.pack('<HIIHH', BFT_BITMAPARRAY, ARRAY_CB_SIZE, nxt, 0, 0) + body
    with open(sys.argv[1], 'wb') as f:
        f.write(out)


if __name__ == '__main__':
    main()
