#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# assets/src/app_icons.sh - the icons bound into Warpine's own applications
# (their ICON resources, so a program object of the program shows it):
# Breeze icons (LGPL-3.0-or-later, ADR-0147) from the pinned breeze-icons
# archive breeze.sh keeps in assets/src, each size from Breeze's own
# drawing of that size, rendered by Inkscape and written as an OS/2 colour
# icon of 16, 32 and 64 pels by os2_icon.py.
# Run it from the repository's root; the outputs are committed. Needs tar,
# sha256sum, inkscape and python3.
set -eu

LIBRARY=assets/src/breeze-icons.tar.gz
ICONS=af0eb77aee33c6a1b0f9ab18133e8085bc018868         # breeze.sh's breeze-icons commit
echo "$(sed -n 's/^library-tarball  //p' assets/src/breeze.sha256)  $LIBRARY" | sha256sum -c --quiet -
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# app_icon OUT.ico CATEGORY NAME: Breeze's CATEGORY/<n>/NAME.svg at 16, 32
# and 64 pels into OUT.ico.
app_icon() {
    pngs=""
    for n in 16 32 64; do
        member="breeze-icons-$ICONS/icons/$2/$n/$3.svg"
        tar xzf "$LIBRARY" -C "$work" "$member"
        inkscape -w "$n" -h "$n" "$work/$member" -o "$work/$3-$n.png" 2>/dev/null
        pngs="$pngs $work/$3-$n.png"
    done
    # shellcheck disable=SC2086
    python3 -I assets/src/os2_icon.py "$1" $pngs
}

app_icon apps/textedit/textedit.ico apps accessories-text-editor
