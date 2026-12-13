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

# The mark (the seed alone) from its own drawing, doc/warpine_brand.png
# (GIMP source doc/warpine_brand.xcf), square on transparency, for icons:
# assets/brand/warpine-mark-<n>.png. Scaled in linear light (no darkened
# edges), the small sizes lightly sharpened.
BRAND=doc/warpine_brand.png
mkdir -p assets/brand
convert "$BRAND" +repage -trim +repage -background none -gravity center \
        -extent "%[fx:max(w,h)]x%[fx:max(w,h)]" mark.tmp.png 2>/dev/null ||
    convert "$BRAND" +repage -trim +repage -background none -gravity center -extent 640x640 mark.tmp.png
for n in 16 20 24 32 48 64 128 256 512; do
    sharpen=""
    [ "$n" -le 48 ] && sharpen="-unsharp 0x0.5+0.5+0.02"
    # shellcheck disable=SC2086
    convert mark.tmp.png -colorspace RGB -filter LanczosSharp -distort Resize "${n}x${n}" \
            -colorspace sRGB $sharpen \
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
