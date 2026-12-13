#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Write the icon of pm_hidpi_test: a bitmap array of one picture at three
sizes, each told apart by its colours (the documented OS/2 bitmap file
format, as samples/pm_pointer_test/make_ptr.py describes it; no other tool):

  16 x 16   blue                       the mini icon (DP_MINI)
  32 x 32   red, a green border        the icon shown
  64 x 64   red, a green border and    its larger entry, drawn at a display
            a white diagonal           scale (HiDPI step 5)

Usage: make_icons.py OUTDIR   (writes sizes.ico)
"""
import struct
import sys

BFT_COLORICON = 0x4943
BFT_BITMAPARRAY = 0x4142
FILE_HEADER_LEN = 26          # BITMAPFILEHEADER incl. the 12-byte info header
ARRAY_HEADER_LEN = 14         # BITMAPARRAYFILEHEADER fields before it

BW_TABLE = bytes([0, 0, 0, 0xFF, 0xFF, 0xFF])          # black, white
# 16 colours (blue, green, red): black, red, green, blue, white, then grey.
COLOR_TABLE = (bytes([0, 0, 0, 0, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0, 0xFF, 0xFF, 0xFF])
               + bytes([0x80] * 33))
RED, GREEN, BLUE, WHITE = 1, 2, 3, 4


def file_header(ty, off_bits, cx, cy, bits):
    return struct.pack('<HIhhIIHHHH', ty, FILE_HEADER_LEN, 0, 0, off_bits, 12, cx, cy, 1, bits)


def padded(bits_per_row):
    return ((bits_per_row + 31) // 32) * 4


def rows_1bpp(n, value):
    """n rows of n pels, all `value` (bottom-up, padded)."""
    row = bytes([0xFF if value else 0] * (n // 8)) + bytes(padded(n) - n // 8)
    return row * n


def rows_4bpp(n, color):
    out = b''
    for y in range(n):
        b = bytearray(padded(n * 4))
        for x in range(n):
            b[x // 2] |= (color(x, y) & 0xF) << (4 if x % 2 == 0 else 0)
        out += bytes(b)
    return out


def icon(n, color, base):
    """An opaque colour icon of n x n pels at file offset `base`: masks of
    zeros (AND 0, XOR 0), then the colour bitmap."""
    mask = rows_1bpp(n, 0) + rows_1bpp(n, 0)
    colors = rows_4bpp(n, color)
    headers_len = 2 * FILE_HEADER_LEN + len(BW_TABLE) + len(COLOR_TABLE)
    mask_off = base + headers_len
    color_off = mask_off + len(mask)
    return (file_header(BFT_COLORICON, mask_off, n, 2 * n, 1) + BW_TABLE
            + file_header(BFT_COLORICON, color_off, n, n, 4) + COLOR_TABLE
            + mask + colors)


def bordered(n, diagonal):
    def color(x, y):
        if x in (0, n - 1) or y in (0, n - 1):
            return GREEN
        if diagonal and x == y:
            return WHITE
        return RED
    return color


def sizes():
    pictures = [(16, lambda x, y: BLUE), (32, bordered(32, False)), (64, bordered(64, True))]
    out = b''
    for i, (n, color) in enumerate(pictures):
        at = len(out)
        body = icon(n, color, at + ARRAY_HEADER_LEN)
        last = i + 1 == len(pictures)
        nxt = 0 if last else at + ARRAY_HEADER_LEN + len(body)
        out += struct.pack('<HIIHH', BFT_BITMAPARRAY, 40, nxt, 0, 0) + body
    return out


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else '.'
    with open(out + '/sizes.ico', 'wb') as f:
        f.write(sizes())


if __name__ == '__main__':
    main()
