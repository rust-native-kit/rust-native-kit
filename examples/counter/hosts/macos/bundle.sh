#!/bin/sh
# Local AppKit host and its graphical smoke test.
set -eu
cd "$(dirname "$0")/../../../.."
case "${1:-run}" in
    run) name=macos ;;
    check) name=appkit_check ;;
    *) echo "usage: $0 [run|check] [--screen|check-name]" >&2; exit 2 ;;
esac
cargo build --locked -p counter --example "$name"
output="${CARGO_TARGET_DIR:-target}/debug"
app="$output/RNKit-$name.app"
inputs="$output/rnkit-config/counter/$name"
cargo run --locked -q -p rnkit-cli -- config --manifest-path examples/counter/Cargo.toml \
    --target macos --out-dir "$inputs"
if [ -f "$inputs/rnkit.icns" ]; then
    mkdir -p "$app/Contents/Resources"
    cp "$inputs/rnkit.icns" "$app/Contents/Resources/rnkit.icns"
else
    rm -f "$app/Contents/Resources/rnkit.icns"
fi
mkdir -p "$app/Contents/MacOS"
cp "$output/examples/$name" "$app/Contents/MacOS/Counter"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Counter</string>
<key>CFBundleIdentifier</key><string>dev.rust-native-kit.$(echo "$name" | tr _ -)</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
/usr/libexec/PlistBuddy -c "Merge '$inputs/Info.plist'" "$app/Contents/Info.plist"
codesign --force --sign - "$app"
if [ "$name" = macos ]; then
    if [ "$#" -gt 0 ]; then shift; fi
    open -n "$app" --args "$@"
else
    log=$(mktemp -d)
    trap 'rm -f "$log/out" "$log/err"; rmdir "$log"' EXIT
    if [ -n "${2:-}" ]; then
        open -n -W --stdout "$log/out" --stderr "$log/err" "$app" --args --only "$2"
        expected="AppKit selected check OK"
    else
        open -n -W --stdout "$log/out" --stderr "$log/err" "$app"
        expected="AppKit close, detach and reopen OK"
    fi
    cat "$log/out"
    cat "$log/err" >&2
    grep -qx "$expected" "$log/out"
fi
