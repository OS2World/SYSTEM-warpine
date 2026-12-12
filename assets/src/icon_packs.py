#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Named icon packs from freedesktop icon themes' 16- and 32-pel PNGs
(ADR-0194): Tango and Oxygen, next to Breeze's library (ADR-0164).

    icon_packs.py subset ARCHIVE.tar.gz SUBSET.tar.gz LICENCE-FILE...
    icon_packs.py pack SUBSET.tar.gz OUT.pack

`subset` keeps of the theme's pinned archive its `16x16/` and `32x32/`
PNGs (links kept as links) and the named top-level licence files, paths
without the archive's top folder, every member's time, owner and mode
fixed and the gzip header's time 0, so the same archive gives the same
bytes; assets/src/icon_packs.sh runs it, and the subset is kept in the
repository as the packs' source. `pack` writes the pack. Each name's PNG at a size is taken as
the theme draws it, alias links followed (also into another category); a
name in two categories is the first category's in CATEGORIES' order. Only
names drawn at both sizes are kept, each image exactly its size (a PNG's
header read): an animation strip or a misfiled picture is left out, as
Warpine's reader refuses an image of another size. The pack is
breeze_library.py's format (WRPICON1), which src/gui/icon_library.rs reads:
    b"WRPICON1", u32 names, u32 images
    names  x (u32 name offset, u32 name length, u32 16-pel image, u32 32-pel image), sorted by name
    images x (u32 PNG offset, u32 PNG length)
    the names' bytes, then the PNGs; offsets from the start of the pack.
The same input gives the same bytes.
"""
import gzip
import io
import posixpath
import struct
import sys
import tarfile

SIZES = ("16x16", "32x32")
CATEGORIES = ("places", "mimetypes", "devices", "apps", "status", "actions", "categories",
              "emblems", "emotes", "animations", "intl", "misc")
MAX_LINKS = 8


def png_size(png):
    """A PNG's width and height from its IHDR, or None."""
    if len(png) < 24 or png[:8] != b"\x89PNG\r\n\x1a\n" or png[12:16] != b"IHDR":
        return None
    return struct.unpack(">II", png[16:24])


def subset(archive, out, licences):
    src = tarfile.open(archive)
    raw = io.BytesIO()
    dst = tarfile.open(fileobj=raw, mode="w", format=tarfile.PAX_FORMAT)
    kept = []
    for m in src.getmembers():
        parts = m.name.split("/")
        rel = "/".join(parts[1:])
        icon = len(parts) == 4 and parts[1] in SIZES and rel.endswith(".png") and (m.isfile() or m.issym())
        licence = len(parts) == 2 and parts[1] in licences and m.isfile()
        if icon or licence:
            kept.append((rel, m))
    for rel, m in sorted(kept, key=lambda k: k[0]):
        info = tarfile.TarInfo(rel)
        info.mode, info.mtime, info.uid, info.gid, info.uname, info.gname = 0o644, 0, 0, 0, "", ""
        if m.issym():
            info.type, info.linkname = tarfile.SYMTYPE, m.linkname
            dst.addfile(info)
        else:
            data = src.extractfile(m).read()
            info.size = len(data)
            dst.addfile(info, io.BytesIO(data))
    dst.close()
    with open(out, "wb") as fh, gzip.GzipFile(fileobj=fh, mode="wb", mtime=0, filename="") as gz:
        gz.write(raw.getvalue())
    print(f"{out}: {len(kept)} members")


def pack(src, out):
    tar = tarfile.open(src)
    members = {m.name: m for m in tar.getmembers()}

    def data(name, depth=0):
        m = members.get(name)
        if m is None or depth > MAX_LINKS:
            return None
        if m.issym():
            return data(posixpath.normpath(posixpath.join(posixpath.dirname(name), m.linkname)), depth + 1)
        return tar.extractfile(m).read() if m.isfile() else None

    order = {c: i for i, c in enumerate(CATEGORIES)}
    best = {}  # (name, size) -> (category rank, member path)
    for path in members:
        parts = path.split("/")
        if len(parts) != 3 or parts[0] not in SIZES or not parts[2].endswith(".png"):
            continue
        size, cat, file = parts
        key = (file[:-4], size)
        rank = order.get(cat, len(order))
        if key not in best or rank < best[key][0]:
            best[key] = (rank, path)
    names = sorted({n for (n, _) in best})
    pngs, index, table = [], {}, []
    for n in names:
        ids = []
        for size in SIZES:
            got = best.get((n, size))
            png = data(got[1]) if got else None
            if png is None or png_size(png) != (int(size.split("x")[0]),) * 2:
                break
            if png not in index:
                index[png] = len(pngs)
                pngs.append(png)
            ids.append(index[png])
        if len(ids) == len(SIZES):
            table.append((n, ids))
    header = 16 + 16 * len(table) + 8 * len(pngs)
    strings = b"".join(n.encode() for n, _ in table)
    blob = bytearray(b"WRPICON1" + struct.pack("<II", len(table), len(pngs)))
    at = header
    for n, ids in table:
        blob += struct.pack("<IIII", at, len(n.encode()), ids[0], ids[-1])
        at += len(n.encode())
    at = header + len(strings)
    for p in pngs:
        blob += struct.pack("<II", at, len(p))
        at += len(p)
    blob += strings + b"".join(pngs)
    with open(out, "wb") as fh:
        fh.write(blob)
    print(f"{out}: {len(table)} names, {len(pngs)} images, {len(blob)} bytes")


def main():
    if len(sys.argv) >= 4 and sys.argv[1] == "subset":
        subset(sys.argv[2], sys.argv[3], set(sys.argv[4:]))
    elif len(sys.argv) == 4 and sys.argv[1] == "pack":
        pack(sys.argv[2], sys.argv[3])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
