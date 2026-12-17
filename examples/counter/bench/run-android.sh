#!/bin/sh
set -eu
dev=${1:-emulator-5554}
package=dev.rnkit.counter.debug
device() { adb -s "$dev" "$@"; }
if ! device reverse --list | grep -q 'tcp:18637 tcp:18637'; then
    device reverse tcp:18637 tcp:18637
    trap 'device reverse --remove tcp:18637' EXIT
fi
out=target/bench/android.jsonl
: >"$out"
i=0
while [ "$i" -lt "${2:-4}" ]; do
    modes="native rnkit"
    if [ $((i%2)) = 1 ]; then modes="rnkit native";fi
    for mode in $modes; do
        device shell am force-stop "$package"
        device shell run-as "$package" rm -f files/trial.json
        device shell am start -W -n "$package/dev.rnkit.PhotoTrialActivity" --es engine "$mode" >/dev/null
        sleep 4
        tries=0
        until device shell run-as "$package" test -s files/trial.json; do
            tries=$((tries+1))
            if [ "$tries" -gt 15 ]; then
                device logcat -b crash -t 24 | tail -24
                exit 1
            fi
            sleep 1
        done
        device exec-out run-as "$package" cat files/trial.json >>"$out"
        echo >>"$out"
        echo "$mode $i"
        sleep 0.4
    done
    i=$((i+1))
done
