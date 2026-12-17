#!/bin/sh
# Run the UIKit list checks without assuming a fixed Cargo executable hash.
set -eu
device=${1:?Pass a booted iOS simulator UDID}
cd "$(dirname "$0")/../../.."
messages=$(mktemp)
trap 'rm -f "$messages"' EXIT
cargo test --locked --release --target aarch64-apple-ios-sim -p counter-native \
  --test uikit_input --no-run --message-format=json-render-diagnostics > "$messages"
executable=$(python3 - "$messages" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as records:
    executable, = (r["executable"] for r in map(json.loads, records)
                   if r.get("executable") and r["target"]["name"] == "uikit_input")
print(executable)
PY
)
SIMCTL_CHILD_RNKIT_LIST_TRIAL=1 xcrun simctl spawn "$device" "$executable"
