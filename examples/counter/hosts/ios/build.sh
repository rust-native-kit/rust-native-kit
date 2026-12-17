#!/bin/sh
# Xcode resolves device families before running the project's build phases.
set -eu
host=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$host/../../../.." && pwd)
settings=$(cargo run --locked -q --manifest-path "$root/Cargo.toml" -p rnkit-cli -- config \
    --manifest-path "$host/../../Cargo.toml" --target ios)
tablet=null
if [ "$(printf '%s' "$settings" | plutil -type ios.supports_tablet -)" = bool ]; then
    tablet=$(printf '%s' "$settings" | plutil -extract ios.supports_tablet raw -o - -)
fi
case "$tablet" in
    true) set -- "$@" TARGETED_DEVICE_FAMILY=1,2 ;;
    false) set -- "$@" TARGETED_DEVICE_FAMILY=1 ;;
    null) ;;
    *) echo "Unexpected ios.supports_tablet setting" >&2; exit 1 ;;
esac
exec xcodebuild -project "$host/Counter.xcodeproj" -scheme Counter "$@"
