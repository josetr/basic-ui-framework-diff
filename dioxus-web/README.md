# Market — Dioxus

Rust and Dioxus render HTML in the browser via WebAssembly. This demo uses the same stylesheet, typography and native input as Svelte. Each product has a stable key. The list keeps six extra rows above and below the visible range and extends by 10,000 rows as the end approaches.

Run from this directory with rustup and Wrangler installed:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh
wrangler deploy
```

IBM Plex Sans is bundled under the SIL Open Font License in static/OFL.txt.
