#!/usr/bin/env bash
# Bundle the native RNKit window and its game view for local testing.
set -euo pipefail
cd "$(dirname "$0")/.."
profile="${GAME_PROFILE:-play}"
folder="$profile"
if [[ "$profile" == dev ]]; then folder=debug; fi
base="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --locked --profile "$profile" -p sunward-apple --example embedded
out="$base/GameHost.app"
binary="$out/Contents/MacOS/GameHost"
mkdir -p "$out/Contents/MacOS"
cp "$base/$folder/examples/embedded" "$binary"
if [[ "$profile" != dev ]]; then
    if codesign -d "$binary" 2>/dev/null; then codesign --remove-signature "$binary"; fi
    xcrun strip -x "$binary"
fi
plist="$out/Contents/Info.plist"
plutil -create xml1 "$plist"
plutil -insert CFBundleIdentifier -string dev.rnkit.gamehost "$plist"
plutil -insert CFBundleName -string GameHost "$plist"
plutil -insert CFBundleExecutable -string GameHost "$plist"
plutil -insert CFBundlePackageType -string APPL "$plist"
plutil -insert CFBundleVersion -string 1 "$plist"
plutil -insert CFBundleShortVersionString -string 0.1 "$plist"
plutil -insert NSHighResolutionCapable -bool true "$plist"
codesign --force -s - "$out"
codesign --verify --strict "$out"
echo "$out"
if [[ ${1:-} == run ]]; then open "$out"; fi
