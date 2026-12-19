#!/bin/sh
# Rebuild the themes from Telegram's pinned sources.
#   ./build.sh              generate, check, install into ../themes, package the zip
#   ./build.sh --check      generate and check only, then fail if ../themes differs from the fresh build (CI)
#   ./build.sh --previews   also render PNG mockups into ../previews (requires python3, numpy, Pillow, fonts)
set -e
cd "$(dirname "$0")"
cargo build --release --locked
BIN=./target/release/tg-theme
[ -f upstream/ThemeColors.java ] || "$BIN" fetch
"$BIN" gen out
if [ "$1" = "--check" ]; then
    exec "$BIN" check out --same-as ../themes
fi
"$BIN" check out
cp out/*.attheme ../themes/android/
cp out/*.tgios-theme ../themes/ios/
cp out/*.tdesktop-theme ../themes/desktop/
if [ "$1" = "--previews" ]; then
    for s in preview details darkui swatch bubbles circles; do python3 "previews/$s.py" out >/dev/null; done
    cp out/*.png ../previews/
fi
"$BIN" package
echo "installed into $(cd .. && pwd)/themes"
