#!/bin/sh
# Builds the phone app into /site.
set -e
cd "$(dirname "$0")"
RUSTFLAGS="--remap-path-prefix=$(cygpath -w "$HOME" 2>/dev/null || echo "$HOME")=home" cargo build --release --target wasm32-unknown-unknown
mkdir -p ../site
cp static/* ../site/
cp target/wasm32-unknown-unknown/release/revision_web.wasm ../site/engine.wasm
ls -la ../site
