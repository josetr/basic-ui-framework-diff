# Market with Slint

[Live demo](https://slint-market.vendefy.workers.dev/)

Flickable with virtualized rows and TextInput via FemtoVG. The catalog and basket logic are shared in [market.rs](../market.rs). Keep the parent directory when building.

Run from this directory with rustup and a matching wasm-bindgen CLI.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh
python3 -m http.server 8000 --directory dist
```

Open http://localhost:8000. For deployment, choose a Worker name in wrangler.toml and run `wrangler deploy` after building.
