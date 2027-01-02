#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -d levels ]]; then export RNKIT_BAKE_LEVELS="${RNKIT_BAKE_LEVELS:-$PWD/levels}"; fi
base="${CARGO_TARGET_DIR:-$PWD/target}"
profile="${GAME_PROFILE:-dev}"
folder="$profile"
if [[ "$profile" == dev ]]; then folder=debug; fi
export IPHONEOS_DEPLOYMENT_TARGET=16.0
case "${RNKIT_IOS_TARGET:-sim}" in
    sim)
        export CFLAGS_aarch64_apple_ios_sim="${CFLAGS_aarch64_apple_ios_sim:--mios-simulator-version-min=16.0}"
        target=aarch64-apple-ios-sim
        ;;
    device)
        export CFLAGS_aarch64_apple_ios="${CFLAGS_aarch64_apple_ios:--miphoneos-version-min=16.0}"
        target=aarch64-apple-ios
        if [[ ${1:-} == run ]]; then
            : "${IOS_DEVICE_ID:?Set IOS_DEVICE_ID to the connected development device}"
            : "${IOS_SIGN_IDENTITY:?Set IOS_SIGN_IDENTITY for physical device installation}"
        fi
        if [[ -n ${IOS_SIGN_IDENTITY:-} ]]; then
            : "${IOS_PROFILE:?Provide a matching development provisioning profile}"
            : "${IOS_ENTITLEMENTS:?Provide an entitlements plist for this app}"
        fi
        ;;
    *) echo "RNKIT_IOS_TARGET must be sim or device" >&2; exit 2 ;;
esac
cargo build --locked --profile "$profile" --target "$target" -p rnkit-gallery --bin rnkit-gallery
out="$base/$target/$folder/Sunward.app"
if [[ "$target" == aarch64-apple-ios && -z ${IOS_SIGN_IDENTITY:-} ]]; then
    out="$base/$target/$folder/Sunward-unsigned.app"
fi
mkdir -p "$out"
cp mobile/Info.plist "$out/"
cp "$base/$target/$folder/rnkit-gallery" "$out/Sunward"
if [[ "$profile" != dev ]]; then
    if codesign -d "$out/Sunward" 2>/dev/null; then codesign --remove-signature "$out/Sunward"; fi
    xcrun strip -x "$out/Sunward"
fi
bundle_id="${IOS_BUNDLE_ID:-dev.rnkit.sunward}"
plutil -replace CFBundleIdentifier -string "$bundle_id" "$out/Info.plist"
if [[ "$target" == aarch64-apple-ios ]]; then
    plutil -insert CFBundleSupportedPlatforms -xml '<array><string>iPhoneOS</string></array>' "$out/Info.plist"
    if [[ -z ${IOS_SIGN_IDENTITY:-} ]]; then
        echo "Built for arm64 iOS. A development signature and provisioning profile are required to install."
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
    if [[ "$target" == aarch64-apple-ios ]]; then
        xcrun devicectl device install app --device "$IOS_DEVICE_ID" "$out"
        xcrun devicectl device process launch --device "$IOS_DEVICE_ID" "$bundle_id"
    else
        xcrun simctl install "${2:-booted}" "$out"
        xcrun simctl launch --terminate-running-process "${2:-booted}" "$bundle_id"
    fi
fi
