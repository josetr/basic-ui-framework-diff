#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp static/* dist/
wasm-bindgen --target web --no-typescript --out-dir dist --out-name market target/wasm32-unknown-unknown/release/dioxus-market.wasm
