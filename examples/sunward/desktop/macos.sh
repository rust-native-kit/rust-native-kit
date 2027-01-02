#!/usr/bin/env bash
# Local development bundle. App Store / notarized distribution needs a team identity.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -d levels ]]; then export RNKIT_BAKE_LEVELS="${RNKIT_BAKE_LEVELS:-$PWD/levels}"; fi
profile="${GAME_PROFILE:-play}"
folder="$profile"
if [[ "$profile" == dev ]]; then folder=debug; fi
cargo build --locked --profile "$profile" -p rnkit-gallery --bin rnkit-gallery
out="${CARGO_TARGET_DIR:-$PWD/target}/Sunward.app"
mkdir -p "$out/Contents/MacOS"
cp "${CARGO_TARGET_DIR:-$PWD/target}/$folder/rnkit-gallery" "$out/Contents/MacOS/Sunward"
if [[ "$profile" != dev ]]; then
    binary="$out/Contents/MacOS/Sunward"
    if codesign -d "$binary" 2>/dev/null; then codesign --remove-signature "$binary"; fi
    xcrun strip -x "$binary"
fi
cat > "$out/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.rnkit.sunward</string>
<key>CFBundleName</key><string>Sunward</string>
<key>CFBundleExecutable</key><string>Sunward</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force -s - "$out"
codesign --verify --strict "$out"
echo "$out"
if [[ ${1:-} == run ]]; then open "$out"; fi
