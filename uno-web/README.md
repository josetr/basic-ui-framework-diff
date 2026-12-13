# Market — Uno Platform

The app targets .NET 10 WebAssembly with the Uno Skia renderer. It uses WinUI controls for text entry, buttons and scrolling. A canvas holds the visible product rows and a short buffer on each side. The catalog extends in batches of 10,000 SKUs.

With the .NET 10 SDK, wasm-tools workload, Python 3 and Wrangler installed, run from this directory:

```sh
./build.sh
wrangler deploy
```

IBM Plex Sans is bundled under the SIL Open Font License in Assets/Fonts/OFL.txt.
