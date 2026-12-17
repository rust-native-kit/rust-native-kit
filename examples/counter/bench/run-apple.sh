#!/bin/sh
set -eu
# Run only one device at a time. Pass a booted simulator UDID or "mac".
dev=${1:?supply mac or a simulator UDID}
out=target/bench
if [ "$dev" != mac ]; then
    xcrun simctl install "$dev" "$out/Trial.app"
fi
variant=${3:-rnkit}
case "$variant" in
    rnkit) log="$out/$dev.jsonl" ;;
    rebuild) test "$dev" != mac; log="$out/$dev-rebuild.jsonl" ;;
    *) exit 2 ;;
esac
: >"$log"
i=0
while [ "$i" -lt "${2:-4}" ]; do
    modes="native $variant"
    if [ $((i%2)) = 1 ]; then modes="$variant native";fi
    for mode in $modes; do
        raw="$out/$dev-$variant-$mode-$i.log"
        if [ "$dev" = mac ]; then
            "$out/trial" "$mode" >"$raw" 2>&1
        else
            xcrun simctl launch --console --terminate-running-process "$dev" dev.rust-native-kit.trial "$mode" >"$raw" 2>&1
        fi
        grep '^TRIAL ' "$raw" >/dev/null || { head -8 "$raw" >&2;exit 1; }
        sed -n 's/^TRIAL //p' "$raw" >>"$log"
        echo "$dev $mode $i"
    done
    i=$((i+1))
done
