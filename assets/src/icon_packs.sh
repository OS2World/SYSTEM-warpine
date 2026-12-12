#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Warpine's named icon packs (ADR-0194), next to Breeze's library
# (ADR-0164): the Tango Icon Theme (CC0-1.0; its PDF icons LGPL-2.1) as
# assets/icons/tango.pack and KDE's Oxygen Icons (LGPL-3.0-or-later) as
# assets/icons/oxygen.pack, each theme's own 16- and 32-pel PNGs.
# The pinned archives are fetched and checked by SHA-256 (Oxygen's is
# 463 MB), cut to their 16- and 32-pel PNGs and licence files
# (assets/src/<theme>-icons-16-32.tar.gz, kept in the repository as the
# packs' source; checked too, as the cut is reproducible), and packed by
# icon_packs.py. Run it from the repository root; it needs curl, sha256sum
# and python3.
set -eu
TANGO_TAG=0.9.0      # git.golem.linux.it/matteobin/tango-icon-theme, commit 3e4490bc2d50c589157e67e8f4ebca77887d8f40
TANGO_URL="https://git.golem.linux.it/matteobin/tango-icon-theme/archive/$TANGO_TAG.tar.gz"
TANGO_SHA=d6dfb94c921579e5429a9ed42976672e421ec01e02fc6cc247096c7a37361ba5
OXYGEN=830b5ae5619e2a989a230944774030e72d2032f3      # github.com/KDE/oxygen-icons, tag v6.33.0
OXYGEN_URL="https://github.com/KDE/oxygen-icons/archive/$OXYGEN.tar.gz"
OXYGEN_SHA=58dbaf99c79d257cbd1717cf45400da5417dd214eb50440a9cfc721ecf23d3de
TANGO_SUBSET_SHA=291e1386247e26cd30614b908b85b6015f9ebd04bcd31f3325ad386ec8fd86e6
OXYGEN_SUBSET_SHA=97cddb279514d7241b028262d5085535c27e5c84f24e94feb53f4b3b346cb490
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
# fetch URL FILE SHA256: download into FILE and check it.
fetch() {
    curl -sfL "$1" -o "$2"
    echo "$3  $2" | sha256sum -c --quiet -
}
fetch "$TANGO_URL" "$WORK/tango.tar.gz" "$TANGO_SHA"
python3 -I assets/src/icon_packs.py subset "$WORK/tango.tar.gz" assets/src/tango-icons-16-32.tar.gz COPYING CC0-1.0 LGPL-2.1 AUTHORS README
echo "$TANGO_SUBSET_SHA  assets/src/tango-icons-16-32.tar.gz" | sha256sum -c --quiet -
fetch "$OXYGEN_URL" "$WORK/oxygen.tar.gz" "$OXYGEN_SHA"
python3 -I assets/src/icon_packs.py subset "$WORK/oxygen.tar.gz" assets/src/oxygen-icons-16-32.tar.gz COPYING COPYING.LIB AUTHORS README.md
echo "$OXYGEN_SUBSET_SHA  assets/src/oxygen-icons-16-32.tar.gz" | sha256sum -c --quiet -
python3 -I assets/src/icon_packs.py pack assets/src/tango-icons-16-32.tar.gz assets/icons/tango.pack
python3 -I assets/src/icon_packs.py pack assets/src/oxygen-icons-16-32.tar.gz assets/icons/oxygen.pack
