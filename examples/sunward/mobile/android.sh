#!/usr/bin/env bash
# Development APK. Requires the Android SDK, NDK, cargo-ndk and a JDK.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -d levels ]]; then export RNKIT_BAKE_LEVELS="${RNKIT_BAKE_LEVELS:-$PWD/levels}"; fi
base="${CARGO_TARGET_DIR:-$PWD/target}"
profile="${GAME_PROFILE:-dev}"
folder="$profile"
if [[ "$profile" == dev ]]; then folder=debug; fi
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
tools="$ANDROID_HOME/build-tools/${BUILD_TOOLS:-36.0.0}"
out="$base/android"
mkdir -p "$out/lib/arm64-v8a"
cargo ndk -t arm64-v8a -P 26 rustc --locked --profile "$profile" -p rnkit-gallery --lib -- -C link-arg=-Wl,-z,max-page-size=16384
cp "$base/aarch64-linux-android/$folder/librnkit_gallery.so" "$out/lib/arm64-v8a/"
# Keep the Cargo output intact for symbolication. Only shrink the copy
# going into an optimized APK, using the selected Android toolchain.
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [[ "$profile" != dev && -n "$ndk" ]]; then
    for tool in "$ndk"/toolchains/llvm/prebuilt/*/bin/llvm-strip{,.exe}; do
        if [[ -x "$tool" ]]; then
            "$tool" --strip-unneeded "$out/lib/arm64-v8a/librnkit_gallery.so"
            break
        fi
    done
fi
"$tools/aapt2" link -I "$ANDROID_HOME/platforms/android-36/android.jar" --manifest mobile/AndroidManifest.xml -o "$out/unsigned.apk"
cd "$out"
zip -6q unsigned.apk lib/arm64-v8a/librnkit_gallery.so
"$tools/zipalign" -f -P 16 4 unsigned.apk aligned.apk
if [[ ! -f debug.jks ]]; then
    keytool -genkeypair -keystore debug.jks -storepass android -keypass android -alias androiddebugkey -keyalg RSA -validity 3650 -dname "CN=RNKit Local Debug"
fi
"$tools/apksigner" sign --ks debug.jks --ks-pass pass:android --out Sunward.apk aligned.apk
"$tools/apksigner" verify Sunward.apk
echo "$out/Sunward.apk"
if [[ ${1:-} == run ]]; then
    "$ANDROID_HOME/platform-tools/adb" install --no-incremental -r Sunward.apk
    "$ANDROID_HOME/platform-tools/adb" shell am start -n dev.rnkit.sunward/android.app.NativeActivity
fi
