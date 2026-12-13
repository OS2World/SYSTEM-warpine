#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# assets/src/brand.sh - cut the Task Bar's Warpine button picture from the
# logo, doc/warpine_logo.png (the maintainer's art, CC-BY-SA-4.0; its GIMP
# source is doc/warpine_logo.xcf). Writes apps/wpshell/brand_mask.bmp
# (white where the button's face shows, black under the logo) and
# apps/wpshell/brand.bmp (the logo, its soft edges blended onto the default
# button face, SYSCLR_BUTTONMIDDLE 0xCCCCCC; black where the face shows),
# for the classic transparent blit: the mask ROP_SRCAND, then the picture
# ROP_SRCPAINT. 24-bit Windows 3.x bitmaps, as os2rc binds them. Needs
# ImageMagick.
# Also writes the mark's icon sizes (assets/brand/), the README's
# wordmarks and the social preview (doc/).
# Run from the repository's root; the outputs are committed.
set -eu
SRC=doc/warpine_logo.png
OUT=apps/wpshell
HEIGHT=20          # the button's inner height (taskbar.c BRAND_CY)
FACE='#cccccc'     # WARP3_FACE, the default SYSCLR_BUTTONMIDDLE
convert "$SRC" -trim +repage -filter Lanczos -resize "x$HEIGHT" \
        -alpha extract -threshold 10% -negate \
        -type truecolor -define bmp:format=bmp3 -compress none "BMP3:$OUT/brand_mask.bmp"
convert "$SRC" -trim +repage -filter Lanczos -resize "x$HEIGHT" \
        -background "$FACE" -alpha remove -alpha off \
        \( "$OUT/brand_mask.bmp" -negate \) -compose multiply -composite \
        -type truecolor -define bmp:format=bmp3 -compress none "BMP3:$OUT/brand.bmp"
identify -format '%f %wx%h\n' "$OUT/brand.bmp" "$OUT/brand_mask.bmp"

# The mark (the seed alone, left of the wordmark), square on transparency,
# for icons: assets/brand/warpine-mark-<n>.png. The small ones sharpened so
# the seed's outline stays readable.
mkdir -p assets/brand
# The crop reaches into the "W" (with its white outline, from x 662 and
# y 150 down); that corner is cleared from the alpha.
convert "$SRC" +repage -crop 720x512+0+0 +repage seed.tmp.png
convert seed.tmp.png -alpha extract -fill black -draw "rectangle 662,150 719,511" seedmask.tmp.png
convert seed.tmp.png seedmask.tmp.png -compose CopyOpacity -composite seed2.tmp.png
convert seed2.tmp.png -trim +repage -background none -gravity center -extent 640x640 mark.tmp.png
rm -f seed.tmp.png seedmask.tmp.png seed2.tmp.png
for n in 16 20 24 32 48 64 128 256 512; do
    sharpen=""
    [ "$n" -le 32 ] && sharpen="-unsharp 0x0.6+0.8+0"
    # shellcheck disable=SC2086
    convert mark.tmp.png -filter Lanczos -resize "${n}x${n}" $sharpen \
            -strip -define png:exclude-chunks=date,time "assets/brand/warpine-mark-$n.png"
done
rm -f mark.tmp.png

# The wordmark for the README, at 480 and 960 pels wide (960 for 2x
# screens); its white outline keeps it readable on dark themes too.
convert "$SRC" +repage -trim +repage logo.tmp.png
for w in 480 960; do
    convert logo.tmp.png -filter Lanczos -resize "${w}x" -strip \
            -define png:exclude-chunks=date,time "doc/warpine_logo_$w.png"
done

# The repository's social preview (GitHub's 1280 x 640; uploaded by hand
# in the repository's settings): the wordmark centred on white.
convert logo.tmp.png -filter Lanczos -resize 1000x -background white \
        -gravity center -extent 1280x640 -alpha remove -alpha off -strip \
        -define png:exclude-chunks=date,time doc/social_preview.png
rm -f logo.tmp.png
