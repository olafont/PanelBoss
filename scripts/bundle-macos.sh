#!/bin/sh
# Build PanelBoss.app, a double-clickable macOS application.
#
#   scripts/bundle-macos.sh               # -> target/bundle/PanelBoss.app
#   scripts/bundle-macos.sh --universal   # the same, for Apple silicon and Intel
#
# Uses only cargo and tools that ship with macOS (sips, iconutil, codesign,
# lipo). --universal also needs both Rust targets:
#   rustup target add aarch64-apple-darwin x86_64-apple-darwin
# The app is signed ad hoc: it runs on this Mac, but it is not notarised, so
# another Mac will refuse to open it until the user allows it in
# System Settings > Privacy & Security.
set -eu

cd "$(dirname "$0")/.."

NAME=PanelBoss
BUNDLE_ID=org.panelboss.PanelBoss
ICON=crates/panelboss-app/assets/icon.png
VERSION=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
[ -n "$VERSION" ] || { echo "could not read the version from Cargo.toml" >&2; exit 1; }

UNIVERSAL=no
case "${1:-}" in
    "") ;;
    --universal) UNIVERSAL=yes ;;
    *) echo "usage: $0 [--universal]" >&2; exit 2 ;;
esac

if [ "$UNIVERSAL" = yes ]; then
    for target in aarch64-apple-darwin x86_64-apple-darwin; do
        cargo build --release -p panelboss-app --target "$target"
    done
else
    cargo build --release -p panelboss-app
fi

APP=target/bundle/$NAME.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
if [ "$UNIVERSAL" = yes ]; then
    lipo -create -output "$APP/Contents/MacOS/$NAME" \
        target/aarch64-apple-darwin/release/panelboss \
        target/x86_64-apple-darwin/release/panelboss
else
    cp target/release/panelboss "$APP/Contents/MacOS/$NAME"
fi

# Icon: every size macOS asks for, from the one 1024 px PNG.
ICONSET=$(mktemp -d)/$NAME.iconset
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" "$ICON" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" "$ICON" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/$NAME.icns"
rm -rf "$(dirname "$ICONSET")"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>$NAME</string>
    <key>CFBundleDisplayName</key>
    <string>$NAME</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key>
    <string>$NAME</string>
    <key>CFBundleIconFile</key>
    <string>$NAME</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.graphics-design</string>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright © 2026 Olivier Lafont. Released under the GNU GPL, version 3 or later.</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

codesign --force --sign - "$APP"

echo "Built $APP (version $VERSION)"
