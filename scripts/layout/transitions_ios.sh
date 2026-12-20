#!/bin/bash
set -euo pipefail
device=${1:?Pass the UDID of a booted iPhone simulator}
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
bundle="dev.rnkit.transitioncheck.x$$"
app="$work/TransitionCheck.app"
cleanup() {
    xcrun simctl uninstall "$device" "$bundle" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT
mkdir "$app"
cat >"$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>$bundle</string>
<key>CFBundleExecutable</key><string>TransitionCheck</string>
<key>CFBundleName</key><string>TransitionCheck</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>UILaunchScreen</key><dict/>
</dict></plist>
PLIST
xcrun --sdk iphonesimulator swiftc -sdk "$(xcrun --sdk iphonesimulator --show-sdk-path)" \
    -target "$(uname -m)-apple-ios16.0-simulator" -D RNKIT_DESTINATION \
    platforms/apple/rnkit-swift/src/{Area,Destination,Page,Environment,OutsideTap}.swift \
    scripts/layout/transitions_ios.swift -o "$app/TransitionCheck"
xcrun simctl install "$device" "$app"
xcrun simctl launch --console "$device" "$bundle" | tee "$work/log"
grep -q '^RNKIT_TRANSITIONS_PASS' "$work/log"
