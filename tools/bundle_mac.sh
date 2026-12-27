#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"

app="build/Ninja.app"
iconset="build/Ninja.iconset"

cargo build --release
cargo run --quiet --example art_sheet

rm -rf "$app" "$iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$iconset"
cp target/release/ninja "$app/Contents/MacOS/ninja"
cp -R assets "$app/Contents/MacOS/assets"

for size in 16 32 128 256; do
    sips -z "$size" "$size" target/art/icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" target/art/icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns "$iconset" --output "$app/Contents/Resources/Ninja.icns"
rm -rf "$iconset"

cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Ninja</string>
    <key>CFBundleIdentifier</key><string>io.github.mlaskowski7.ninja</string>
    <key>CFBundleExecutable</key><string>ninja</string>
    <key>CFBundleIconFile</key><string>Ninja</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --deep --sign - "$app"
echo "Built $app"
