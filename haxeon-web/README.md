# Market with Haxeon

[Live demo](https://haxeon-market.joao-9f7.workers.dev/)

`VirtualList.fromSlots` and `TextField` rendered through Haxeon UI / NativeKit on WebAssembly (WebGL2 + browser Canvas 2D text + DOM accessibility bridge). The same Haxeon source also runs natively on Linux.

## Building

Requires [Haxeon](https://github.com/tritao/haxeon) (`haxeon` on `PATH` or `HAXEON_ROOT` pointing at a Haxeon checkout with Emscripten set up via `vendor/nativekit/tools/setup-web.sh`).

```sh
./build.sh
python3 -m http.server 8792 --bind 127.0.0.1 --directory dist
```

Open http://127.0.0.1:8792/. For deployment, choose a Worker name in `wrangler.toml` and run `wrangler deploy` after building.

## Keyboard and editing tests

With `dist/` served at http://127.0.0.1:8792/ (Node 22+ and Chrome):

```sh
node tests/keyboard.mjs http://127.0.0.1:8792/
```

The original example includes the Apache 2.0 license in `LICENSE-APACHE`.
IBM Plex Sans is bundled under the SIL Open Font License in `web/fonts/OFL.txt`.
