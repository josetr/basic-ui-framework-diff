# Market — Coi

Built with [Coi](https://coi.github.io/coi/) at [revision b0cf21a](https://github.com/coi/coi/tree/b0cf21aa5388d35d9ce0958d0f11ada4bf08183e). Coi is experimental. Use the pinned compiler revision for reproducible syntax and API support.

Build the compiler following the upstream instructions, with Clang, Ninja and wasm-ld available. Put the resulting coi executable on PATH. With Python 3 and Wrangler installed, run from this directory:

```sh
./build.sh
wrangler deploy
```

The Coi component implements filtering, quantities, totals and virtual scrolling. It keeps the visible rows plus a small buffer and extends the catalog in batches of 10,000. A keyed container resets the scroll position when filters change. The build script adds the same stylesheet and browser animation callback meter used in the other DOM demos.

IBM Plex Sans is bundled under the SIL Open Font License in fonts/OFL.txt.
