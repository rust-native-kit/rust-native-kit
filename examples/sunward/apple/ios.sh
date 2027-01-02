#!/usr/bin/env bash
# A UIKit app with two independently hosted RNKit game surfaces.
set -euo pipefail
cd "$(dirname "$0")/.."
export IPHONEOS_DEPLOYMENT_TARGET=16.0
export CLANG_MODULE_CACHE_PATH="${CLANG_MODULE_CACHE_PATH:-$PWD/target/clang}"
profile="${GAME_PROFILE:-dev}"
folder="$profile"
if [[ "$profile" == dev ]]; then folder=debug; fi
bundle_id=dev.rnkit.gamehost
bundle=GameHost.app
case "${RNKIT_IOS_TARGET:-sim}" in
    sim)
        export CFLAGS_aarch64_apple_ios_sim="${CFLAGS_aarch64_apple_ios_sim:--mios-simulator-version-min=16.0}"
        target=aarch64-apple-ios-sim
        platform=iphonesimulator
        swift_target=arm64-apple-ios16.0-simulator
        ;;
    device)
        export CFLAGS_aarch64_apple_ios="${CFLAGS_aarch64_apple_ios:--miphoneos-version-min=16.0}"
        target=aarch64-apple-ios
        platform=iphoneos
        swift_target=arm64-apple-ios16.0
        bundle_id="${IOS_BUNDLE_ID:-$bundle_id}"
        if [[ ${1:-} == run ]]; then
            : "${IOS_DEVICE_ID:?Set IOS_DEVICE_ID to the destination device}"
            : "${IOS_SIGN_IDENTITY:?Provide a development signing identity}"
        fi
        if [[ -n ${IOS_SIGN_IDENTITY:-} ]]; then
            : "${IOS_PROFILE:?Provide a provisioning profile for this bundle}"
            : "${IOS_ENTITLEMENTS:?Provide an entitlements plist for this app}"
        else
            bundle=GameHost-unsigned.app
        fi
        ;;
    *) echo "RNKIT_IOS_TARGET must be sim or device" >&2; exit 2 ;;
esac
base="${CARGO_TARGET_DIR:-$PWD/target}/$target/$folder"
if [[ ${1:-} != link ]]; then
    cargo build --locked --profile "$profile" --target "$target" -p sunward-apple --example ios_host
fi
out="$base/$bundle"
mkdir -p "$out"
sed -e 's/Sunward/GameHost/g' mobile/Info.plist > "$out/Info.plist"
plutil -replace CFBundleIdentifier -string "$bundle_id" "$out/Info.plist"
plutil -insert UIApplicationSceneManifest -xml '<dict><key>UIApplicationSupportsMultipleScenes</key><false/></dict>' "$out/Info.plist"
sdk="$(xcrun --sdk "$platform" --show-sdk-path)"
xcrun --sdk "$platform" swiftc -sdk "$sdk" -target "$swift_target" \
    -parse-as-library -import-objc-header apple/Host.h apple/Host.swift \
    "$base/examples/libios_host.a" -o "$out/GameHost" -Xlinker -dead_strip \
    -framework Security -framework ImageIO -framework QuartzCore -framework Network \
    -framework UserNotifications -framework UIKit -framework Foundation -framework CoreFoundation \
    -framework CoreGraphics -framework Metal -liconv
if [[ "$profile" != dev || "$platform" == iphoneos ]]; then
    if codesign -d "$out/GameHost" 2>/dev/null; then codesign --remove-signature "$out/GameHost"; fi
fi
if [[ "$profile" != dev ]]; then xcrun strip -x "$out/GameHost"; fi
if [[ "$platform" == iphoneos ]]; then
    plutil -insert CFBundleSupportedPlatforms -xml '<array><string>iPhoneOS</string></array>' "$out/Info.plist"
    if [[ -z ${IOS_SIGN_IDENTITY:-} ]]; then
        echo "Built for arm64 iOS. Installation requires a signature and provisioning profile."
        echo "$out"
        exit 0
    fi
    cp "$IOS_PROFILE" "$out/embedded.mobileprovision"
    codesign --force --sign "$IOS_SIGN_IDENTITY" --entitlements "$IOS_ENTITLEMENTS" "$out"
else
    codesign --force -s - "$out"
fi
codesign --verify --strict "$out"
echo "$out"
if [[ ${1:-} == run ]]; then
    if [[ "$platform" == iphoneos ]]; then
        xcrun devicectl device install app --device "$IOS_DEVICE_ID" "$out"
        xcrun devicectl device process launch --device "$IOS_DEVICE_ID" "$bundle_id"
    else
        xcrun simctl install "${2:-booted}" "$out"
        xcrun simctl launch --terminate-running-process "${2:-booted}" "$bundle_id" "${@:3}"
    fi
fi
