# Market — GPUI catalog demo

Rust runs in the browser via WebAssembly. Cloudflare Workers serves static files.
The search field adapts GPUI's input example and uses its browser IME bridge.
The catalog uses uniform_list and extends in 10,000-row batches. Twenty sample products repeat with distinct SKUs. Search by name or enter an exact SKU. Tap a row to add a unit, minus to remove one, and the footer to review the basket. Reloading clears all data.

The HTML overlay samples requestAnimationFrame callbacks per second during interaction and for three seconds afterward. It shows browser callback cadence, not GPUI paint rate or input latency.

With rustup and Wrangler installed, run from this directory:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh
wrangler dev
```

Run `wrangler deploy` from this directory to publish the build to the standalone gpui-hello-world Worker.

GPUI example code is licensed under Apache-2.0. IBM Plex Sans is bundled under the SIL Open Font License (fonts/OFL.txt).
