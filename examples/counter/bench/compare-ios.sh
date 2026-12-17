#!/bin/sh
set -eu
before=${1:?path to the baseline Trial.app}
after=${2:?path to the updated Trial.app}
dev=${3:?booted simulator UDID}
out=${4:?directory for one device}
mkdir -p "$out"
: >"$out/order.txt"
: >"$out/before.jsonl"
: >"$out/after.jsonl"
i=0
for order in "native before after" "after before native" "native after before" "before after native"; do
    for impl in $order; do
        mode=rnkit
        app=$after
        case "$impl" in
            before) app=$before ;;
            native) mode=native ;;
        esac
        raw="$out/$i-$impl.log"
        xcrun simctl install "$dev" "$app"
        xcrun simctl launch --console --terminate-running-process "$dev" dev.rust-native-kit.trial "$mode" >"$raw" 2>&1 || { head -15 "$raw" >&2; exit 1; }
        test "$(grep -c '^TRIAL ' "$raw")" = 1 || { head -15 "$raw" >&2; exit 1; }
        for variant in before after; do
            if [ "$impl" = native ] || [ "$impl" = "$variant" ]; then
                sed -n 's/^TRIAL //p' "$raw" >>"$out/$variant.jsonl"
            fi
        done
        echo "$dev $i $impl" | tee -a "$out/order.txt"
    done
    i=$((i+1))
done
python3 examples/counter/bench/summarize.py "$out/before.jsonl" "$out/after.jsonl" >"$out/summary.csv"
