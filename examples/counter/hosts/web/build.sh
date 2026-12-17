#!/bin/sh
# Publish static metadata and the existing Wasm module in one site directory.
set -eu
cd "$(dirname "$0")/../../../.."
host=examples/counter/hosts/web
site=target/counter-web
cargo run --locked -q -p rnkit-cli -- config --manifest-path examples/counter/Cargo.toml \
    --target web --out-dir "$site"
wasm-pack build "$host" --target web --release --out-name counter --out-dir "$PWD/$site/pkg" --no-pack --locked
cp "$host/main.js" "$site/main.js"
sed 's@./pkg/app.js@./pkg/counter.js@g' tools/rnkit-build/src/worker.js > "$site/rnkit-worker.js"
