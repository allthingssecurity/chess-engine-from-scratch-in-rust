#!/bin/sh
# Build the two WebAssembly files and put them next to the page.
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p add -p web-engine
cp target/wasm32-unknown-unknown/release/add.wasm web/add.wasm
cp target/wasm32-unknown-unknown/release/web_engine.wasm web/engine.wasm
ls -l web/*.wasm
