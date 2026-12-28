#!/bin/sh
# Builds the phone app into /site.
set -e
cd "$(dirname "$0")"
# more room for functions that call themselves in the code runner
RUSTFLAGS="--remap-path-prefix=$(cygpath -w "$HOME" 2>/dev/null || echo "$HOME")=home -C link-arg=-zstack-size=8388608" cargo build --release --target wasm32-unknown-unknown
(cd pdf && RUSTFLAGS="--remap-path-prefix=$(cygpath -w "$HOME" 2>/dev/null || echo "$HOME")=home" cargo build --release --target wasm32-unknown-unknown)
mkdir -p ../site
cp static/* ../site/
cp target/wasm32-unknown-unknown/release/revision_web.wasm ../site/engine.wasm
cp pdf/target/wasm32-unknown-unknown/release/revision_pdf.wasm ../site/pdf.wasm
v=$(cat ../site/engine.wasm ../site/pdf.wasm ../site/app.js ../site/app.css ../site/index.html | sha256sum | cut -c1-12)
sed -i "s/VERSION/$v/" ../site/sw.js
ls -la ../site
