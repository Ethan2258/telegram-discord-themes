#!/bin/sh
# Rebuild the themes from Telegram's pinned sources.
#   ./build.sh              generate, check, install into ../themes, package the zip
#   ./build.sh --check      generate and check only, then fail if ../themes differs from the fresh build (CI)
#   ./build.sh --previews   also redraw ../previews from the finished themes (needs Chrome or Chromium)
set -e
cd "$(dirname "$0")"

# The first of these that is installed; set CHROME to use another one.
find_chrome() {
    for c in "$CHROME" google-chrome google-chrome-stable chromium chromium-browser \
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
        "/Applications/Chromium.app/Contents/MacOS/Chromium"; do
        if command -v "$c" >/dev/null 2>&1; then echo "$c"; return; fi
    done
    echo "--previews needs Chrome or Chromium; set CHROME to its path" >&2
    return 1
}

# shot SHEET WIDTH HEIGHT FILE: draw one sheet of previews/index.html at double resolution
shot() {
    root=$([ "$(id -u)" = 0 ] && echo --no-sandbox || true)      # Chrome refuses to run as root otherwise
    rm -f "out/$4"
    "$CHROME" --headless $root --hide-scrollbars --user-data-dir="$PWD/out/chrome/$1" \
        --force-device-scale-factor=2 --default-background-color=00000000 --virtual-time-budget=5000 \
        --window-size="$2,$3" --screenshot="$PWD/out/$4" "file://$PWD/previews/index.html?$1" >/dev/null 2>&1 || true
    [ -s "out/$4" ] || { echo "could not draw $4" >&2; return 1; }
    mv "out/$4" "../previews/$4"
}

[ "$1" != "--previews" ] || CHROME=$(find_chrome)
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
    "$BIN" preview-data out
    shots=
    while read -r sheet width height file; do
        shot "$sheet" "$width" "$height" "$file" &
        shots="$shots $!"
    done <<LIST
rain          1120 780  preview Retro Raincloud.png
dusk          1120 780  preview Dusk.png
rain-desktop  1180 740  preview Retro Raincloud desktop.png
dusk-desktop  1180 740  preview Dusk desktop.png
ios           1420 736  preview iOS.png
compact       740  780  compact.png
details       740  850  details.png
darkui        740  780  darkui.png
swatch        1120 796  swatch.png
elements      1120 694  elements.png
LIST
    for pid in $shots; do wait "$pid"; done
    rm -rf out/chrome
fi
"$BIN" package
echo "installed into $(cd .. && pwd)/themes"
