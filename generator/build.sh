#!/bin/sh
# Rebuild the themes from Telegram's pinned sources.
#   ./build.sh           generate, check, render previews, install into ../themes and ../previews, package the zip
#   ./build.sh --check   generate and check only, then fail if ../themes differs from the fresh build (CI)
set -e
cd "$(dirname "$0")"
[ -f src/ThemeColors.java ] || python3 fetch_sources.py
python3 gen.py out
if [ "$1" = "--check" ]; then
    exec python3 check.py out --same-as ../themes
fi
python3 check.py out
for s in preview details darkui swatch bubbles circles; do python3 "$s.py" out >/dev/null; done
cp out/*.attheme ../themes/android/
cp out/*.tgios-theme ../themes/ios/
cp out/*.tdesktop-theme ../themes/desktop/
cp out/*.png ../previews/
python3 package.py
echo "installed into $(cd .. && pwd)/themes"
