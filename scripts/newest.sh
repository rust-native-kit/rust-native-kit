#!/bin/sh
# Check the kit with the newest version of every outside package, as a new app
# gets them. A copy of the checkout is used, so its lock file stays.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
copy="$root/target/newest"
rm -rf "$copy/kit"
mkdir -p "$copy/kit"
(cd "$root" && git ls-files -z | tar --null -T - -cf -) | tar -xf - -C "$copy/kit"
cd "$copy/kit"
export CARGO_TARGET_DIR="$copy/target"
cargo update
features=canvas,http,query,grpc,websocket,network,crash,translations
cargo check -p rust-native-kit --features "$features"
# Hot reload brings more packages together than a build does.
for mode in dev-vm live guest-live ota; do
  cargo check --target wasm32-unknown-unknown -p rust-native-kit --features "$mode,$features"
done
