#!/bin/sh
set -eu
src=examples/counter/bench
out=target/bench
mkdir -p "$out/Trial.app"
if [ "${1:-}" != swift-only ]; then
    cargo rustc --locked --release -p counter-native --lib --crate-type staticlib
    cargo rustc --locked --release -p counter-native --lib --crate-type staticlib --target aarch64-apple-ios-sim
fi
cat >"$out/Trial.h" <<'HEADER'
#include <stdint.h>
#include <stddef.h>
size_t trial_cache_bytes(void);
size_t trial_cache_count(void);
size_t trial_cache_pending(void);
void trial_cache_limit(size_t bytes);
void trial_cache_clear(void);
uint64_t trial_open(void);
uint64_t trial_open_history(void);
const void *trial_root(uint64_t);
void trial_close(uint64_t);
HEADER
build() {
    xcrun --sdk "$1" swiftc -swift-version 5 -sdk "$(xcrun --sdk "$1" --show-sdk-path)" -target "$2" -O -parse-as-library \
        -import-objc-header "$out/Trial.h" "$src/Reference.swift" "$src/Trial.swift" "$src/RepeatedScreens.swift" "$src/History.swift" \
        "$3/release/libcounter_native.a" -o "$4"
}
build macosx arm64-apple-macosx14.0 target "$out/trial"
build iphonesimulator arm64-apple-ios16.0-simulator target/aarch64-apple-ios-sim "$out/Trial.app/Trial"
python3 - <<'PY'
import plistlib
with open('target/bench/Trial.app/Info.plist','wb') as f:
    plistlib.dump(dict(CFBundleName='Trial',CFBundleDevelopmentRegion='en',
        CFBundleExecutable='Trial',CFBundleIdentifier='dev.rust-native-kit.trial',
        CFBundleVersion='1',CFBundleShortVersionString='1.0',CFBundlePackageType='APPL',
        UIDeviceFamily=[1,2],UILaunchScreen={},UIApplicationSceneManifest={
        'UIApplicationSupportsMultipleScenes':False, 'UISceneConfigurations':{}}),f)
PY
codesign --force --sign - "$out/Trial.app"
