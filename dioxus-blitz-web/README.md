# Market — Dioxus Native with Blitz

This experimental build runs Dioxus Native and Blitz inside WebAssembly, using Vello GPU and WebGL2 to draw into a canvas. The separate dioxus-web demo renders HTML with the browser's DOM. These builds use different Dioxus versions.

The browser entry point follows the [Blitz TodoMVC example](https://github.com/DioxusLabs/blitz/tree/6952488426f02c7569f1cb2d2474a4d6bb45cbbb/examples/todomvc). Cargo pins the Blitz revision. The catalog renders a window of 76-pixel rows using Blitz scroll events. A fresh scroll container resets the position after filtering or switching views.

From this directory, with rustup and Wrangler installed:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh
wrangler deploy
```

IBM Plex Sans is embedded in the WASM module under the SIL Open Font License in static/OFL.txt.

## Input and compatibility

WebGL2 is required. With a mouse, the search field uses Blitz's text editor. Winit's browser backend does not support IME requests in this revision. On browsers reporting a coarse primary pointer, an HTML input covers the search area so the software keyboard can open. It sends text to the Rust state. All product rows, controls and scrolling remain in Blitz. The rAF/s overlay measures browser callback frequency only.
