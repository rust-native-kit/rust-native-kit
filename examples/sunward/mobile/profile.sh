#!/usr/bin/env bash
# Exercise the actual packaged development app and retrieve only its captures.
set -euo pipefail
cd "$(dirname "$0")/.."
base="${CARGO_TARGET_DIR:-$PWD/target}"
platform="${1:?Choose android or ios-sim}"
rounds="${2:-1}"
stats="${3:-0}"
fixed="${4:-0}"
authored="${5:-0}"
[[ "$rounds" =~ ^[1-9][0-9]{0,3}$ && "$rounds" -le 1000 ]] || exit 2
for flag in "$stats" "$fixed" "$authored"; do [[ "$flag" =~ ^[01]$ ]] || exit 2; done
run="$(date +%s)$$"
out="${RNKIT_CAPTURE_OUT:-$PWD/target/captures/$platform/$run}"
app=dev.rnkit.sunward
case "$platform" in
    android)
        adb="${ANDROID_HOME:-$HOME/Library/Android/sdk}/platform-tools/adb"
        if [[ ! -x "$adb" ]]; then adb=adb; fi
        "$adb" install --no-incremental -r "$base/android/Sunward.apk"
        "$adb" shell am force-stop "$app"
        "$adb" shell run-as "$app" mkdir -p files
        printf '%s %s %s %s %s\n' "$run" "$rounds" "$stats" "$fixed" "$authored" |
            "$adb" shell -T run-as "$app" tee files/rnkit-profile.request >/dev/null
        "$adb" shell am start -W -n "$app/android.app.NativeActivity"
        remote="files/captures/$run"
        finished() { "$adb" shell run-as "$app" test -s "$remote/complete" >/dev/null 2>&1; }
        retrieve() { "$adb" exec-out "run-as $app cat '$remote/$1'" > "$out/$1"; }
        ;;
    ios-sim)
        device="${IOS_SIMULATOR:-booted}"
        app="${IOS_BUNDLE_ID:-$app}"
        xcrun simctl install "$device" "$base/aarch64-apple-ios-sim/play/Sunward.app"
        container="$(xcrun simctl get_app_container "$device" "$app" data)"
        remote="$container/Documents/captures/$run"
        export SIMCTL_CHILD_RNKIT_CAPTURE="$remote" SIMCTL_CHILD_RNKIT_ROUNDS="$rounds"
        if [[ "$stats" == 1 ]]; then export SIMCTL_CHILD_RNKIT_RENDER_STATS=1; fi
        if [[ "$fixed" == 1 ]]; then export SIMCTL_CHILD_RNKIT_STEP_PER_FRAME=1; fi
        if [[ "$authored" == 1 ]]; then export SIMCTL_CHILD_RNKIT_PROFILE_MAPS=1; fi
        xcrun simctl launch --terminate-running-process "$device" "$app"
        finished() { [[ -s "$remote/complete" ]]; }
        retrieve() { cp "$remote/$1" "$out/$1"; }
        ;;
    *) echo "Expected android or ios-sim" >&2; exit 2 ;;
esac
echo "Waiting for $rounds round(s) in the foreground on $platform."
deadline=$((SECONDS + 90 + 300 * rounds))
until finished; do
    if ((SECONDS > deadline)); then echo "Capture timed out. Check the device log." >&2; exit 1; fi
    sleep 1
done
mkdir -p "$out"
for file in report.json summary.json frames.csv "SOLAR HARBOR.png" "MINT GROVE.png"; do
    retrieve "$file"
    test -s "$out/$file"
done
cat "$out/summary.json"
echo
echo "Captures in $out"
