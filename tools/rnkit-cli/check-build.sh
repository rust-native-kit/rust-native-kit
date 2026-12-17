#!/bin/sh
# Run from the SDK root with the requested target's tools installed.
set -eu
export CARGO_PROFILE_DEV_DEBUG=0
cargo build --locked -q -p rnkit-cli
work=$(mktemp -d target/reader.XXXXXX)
fixture=$(mktemp -d target/observer.XXXXXX)
trap 'rm -rf "$work" "$fixture"' EXIT
cli=target/debug/rnkit
"$cli" init "$work" --name reader --targets "$1"
manifest="$work/Cargo.toml"
"$cli" doctor --manifest-path "$manifest"
cargo generate-lockfile --manifest-path "$manifest"
"$cli" test --target "$1" --manifest-path "$manifest" --locked
if [ "${RNKIT_CHECK_UI:-0}" = 1 ]; then
    python3 tools/rnkit-cli/check-ui.py "$cli" "$manifest" "$1"
fi
if [ "$1" = web ] && [ "${RNKIT_CHECK_BROWSER:-0}" = 1 ]; then
    RNKIT_APP="$work" RNKIT="$cli" node tools/rnkit-cli/check-dev.cjs
fi

cp -R tools/rnkit-build/tests/fixtures/observer/. "$fixture/"
cat >>"$manifest" <<MANIFEST

[dependencies.observer]
package = "rnkit-example-observer"
path = "../$(basename "$fixture")"
optional = true

[features]
observer = ["dep:observer"]
MANIFEST
cargo generate-lockfile --manifest-path "$manifest"
"$cli" check --target "$1" --locked --features observer --manifest-path "$manifest" --json >"$work/plan.json"
grep -q 'dev.rnkit.observer' "$work/plan.json"
if [ "$1" = web ] && [ "${RNKIT_CHECK_BROWSER:-0}" = 1 ]; then
    RNKIT_FIXTURE="$fixture" RNKIT_APP="$work" RNKIT="$cli" node tools/rnkit-cli/check-extensions.cjs
else
    "$cli" build --target "$1" --features observer --locked --manifest-path "$manifest"
    "$cli" build --target "$1" --locked --manifest-path "$manifest"
    if grep -q 'dev.rnkit.observer' "$work/target/rnkit/$1/debug/extensions.json"; then
        echo "Disabled extension is still active" >&2
        exit 1
    fi
fi
if [ "$1" = ios ]; then
    "$cli" build --target ios --locked --release --manifest-path "$manifest"
    "$cli" build --target ios --locked --release --ios-device --manifest-path "$manifest"
    python3 tools/rnkit-cli/check-ios-release.py \
        "$work/target/rnkit/ios/release/products/App.app" \
        "$work/target/rnkit/ios-device/release/products/App.app"
fi
if [ "$1" = android ]; then
    python3 tools/rnkit-cli/check-android.py "$work/target/rnkit/android/debug/App.apk" arm64-v8a
    if [ "${RNKIT_CHECK_ANDROID_ABIS:-0}" = 1 ]; then
        # Keep the original ARM64 debug host and exercise an emulator ABI in release too.
        python3 - "$manifest" <<'RNKIT_CONFIG'
from pathlib import Path
import sys
manifest = Path(sys.argv[1])
section = '[package.metadata.rnkit.android]'
before = manifest.read_text(encoding='utf-8')
assert before.count(section) == 1
manifest.write_text(before.replace(section, section + '\nabis = ["arm64-v8a","x86_64"]'), encoding='utf-8')
RNKIT_CONFIG
        "$cli" doctor --target android --manifest-path "$manifest" --tools
        "$cli" check --target android --release --locked --manifest-path "$manifest"
        set -- arm64-v8a x86_64
    else
        set -- arm64-v8a
    fi
    "$cli" build --target android --release --locked --android-bundle --json --manifest-path "$manifest" > "$work/bundle.json"
    python3 tools/rnkit-cli/check-android.py --stripped "$work/target/rnkit/android/release/App.aab" "$@"
    python3 - "$work" "$@" <<'PY'
import json, sys, zipfile
from pathlib import Path
app = Path(sys.argv[1])
report = json.loads((app / 'bundle.json').read_text())
triple = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}
assert report["triples"] == [triple[name] for name in sys.argv[2:]], report
assert report["triple"] == report["triples"][0]
artifact = report["artifact"]
assert report["ok"] and report["release"] and report["target"] == "android"
assert artifact["path"] == "target/rnkit/android/release/App.aab", report
assert artifact["androidId"] == "dev.rnkit.app_reader", report
with zipfile.ZipFile(app / artifact["path"]) as bundle:
    assert bundle.testzip() is None
    for f in ["BundleConfig.pb", "base/manifest/AndroidManifest.xml", "base/dex/classes.dex",
              "base/lib/arm64-v8a/librnkit_host_android.so"]:
        assert bundle.getinfo(f).file_size, f
    mapping = "BUNDLE-METADATA/com.android.tools.build.obfuscation/proguard.map"
    assert bundle.getinfo(mapping).file_size, "release should be minified"
    dex = [bundle.read(f) for f in bundle.namelist() if f.startswith("base/dex/") and f.endswith(".dex")]
    for entry in (b"Components", b"RnkitList", b"RnkitImages"):
        assert any(b"Ldev/rnkit/" + entry + b";" in body for body in dex), entry
    assert all(b"Ldev/rnkit/RnkitFolds;" not in body for body in dex)
    # Kotlin method names referenced by Rust must survive the release build.
    seeds = (app / "hosts/android/build/outputs/mapping/release/seeds.txt").read_text()
    for signature in [
        "dev.rnkit.RnkitList: void change(int,int,long,int,boolean)",
        "dev.rnkit.RnkitList: void metadata(java.lang.String,java.lang.String)",
        "dev.rnkit.RnkitImages: void start(android.content.Context,long,java.lang.String,int,int,boolean)",
        "dev.rnkit.RnkitImages: void cancel(long)",
    ]:
        assert signature in seeds, signature
PY
fi
