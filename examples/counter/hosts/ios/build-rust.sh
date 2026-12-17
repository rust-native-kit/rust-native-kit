#!/bin/sh
set -eu
export PATH="$HOME/.cargo/bin:$PATH"
cd "$SRCROOT/../../../.."
case "$PLATFORM_NAME" in
    iphonesimulator) target=aarch64-apple-ios-sim ;;
    iphoneos) target=aarch64-apple-ios ;;
    *) exit 2 ;;
esac
profile=dev; folder=debug
if [ "$CONFIGURATION" = Release ]; then profile=release; folder=release; fi
export CARGO_TARGET_DIR="$PWD/target"
# The host's plist build settings (scene, launch screen, signing) stay in Xcode.
inputs="$DERIVED_FILE_DIR/rnkit"
cargo run --locked -q -p rnkit-cli -- config --manifest-path "$SRCROOT/../../Cargo.toml" \
    --target ios --out-dir "$inputs"
icons="$inputs/App.xcassets"
resources="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
# This example has no other asset catalog. Compile into a staging area so
# removing the icon also removes the previously installed compiled assets.
installed="$inputs/installed"
if [ -f "$icons/Contents.json" ] || [ -d "$installed" ]; then
    stage=$(mktemp -d "$inputs/compiled.XXXXXX")
    trap 'rm -rf "$stage"' EXIT
    if [ -f "$icons/Contents.json" ]; then
        set -- --target-device iphone
        case "$TARGETED_DEVICE_FAMILY" in *2*) set -- "$@" --target-device ipad ;; esac
        xcrun actool "$icons" --compile "$stage" --platform "$PLATFORM_NAME" \
            --minimum-deployment-target "$IPHONEOS_DEPLOYMENT_TARGET" "$@" --app-icon AppIcon \
            --output-partial-info-plist "$inputs/Icon.plist"
        /usr/libexec/PlistBuddy -c "Merge '$inputs/Icon.plist'" "$inputs/Info.plist"
    fi
    mkdir -p "$resources" "$installed"
    for old in "$installed"/*; do
        [ -f "$old" ] || continue
        file=${old##*/}
        if [ ! -f "$stage/$file" ]; then
            if cmp -s "$old" "$resources/$file"; then rm -f "$resources/$file"; fi
            rm -f "$old"
        fi
    done
    for new in "$stage"/*; do
        [ -f "$new" ] || continue
        file=${new##*/}
        if [ -e "$resources/$file" ] && ! cmp -s "$installed/$file" "$resources/$file" && ! cmp -s "$new" "$resources/$file"; then
            echo "error: app.icon conflicts with an existing host asset $file" >&2
            exit 1
        fi
        cp "$new" "$resources/$file"
        cp "$new" "$installed/$file"
    done
fi
cargo rustc --locked -p counter-native --lib --crate-type staticlib --target "$target" --profile "$profile"
cp "$CARGO_TARGET_DIR/$target/$folder/libcounter_native.a" "$BUILT_PRODUCTS_DIR/libcounter_native.a"
