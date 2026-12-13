#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp static/index.html fonts/OFL.txt LICENSE-APACHE dist/
wasm-bindgen --target web --no-typescript --out-dir dist --out-name hello target/wasm32-unknown-unknown/release/gpui-hello.wasm
