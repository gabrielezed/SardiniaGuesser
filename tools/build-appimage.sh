#!/usr/bin/env bash
set -euo pipefail
version=$(cargo metadata --locked --no-deps --format-version 1 | jq -er '.packages[] | select(.name=="guesser-app") | .version')
cargo build --release --locked -p guesser-app --features desktop
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/SardiniaGuesser.AppDir"
install -Dm755 target/release/guesser-app "$app/AppRun"
cp branding/play.png "$app/SardiniaGuesser.png"
cp docs/privacy.html data/README.md "$app/"
cat > "$app/SardiniaGuesser.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=SardiniaGuesser
Exec=AppRun
Icon=SardiniaGuesser
Categories=Game;Education;Geography;
Terminal=false
EOF
desktop-file-validate "$app/SardiniaGuesser.desktop"
curl -fsSL --retry 3 https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage -o "$work/tool"
curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o "$work/runtime"
echo "e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03  $work/tool" | sha256sum -c -
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $work/runtime" | sha256sum -c -
chmod +x "$work/tool"
ldd "$app/AppRun"
ARCH=x86_64 "$work/tool" --appimage-extract-and-run --runtime-file "$work/runtime" "$app" "SardiniaGuesser-$version-x86_64.AppImage"
