# Market — LynxJS

Run `npm ci`, `npm test` and `npm run build` from this folder. Serve dist with a local HTTP server or publish it with `wrangler deploy`.

Rspeedy builds the ReactLynx entry into main.web.bundle. The assembly script copies the Lynx for Web runtime and its worker assets into dist so the browser loads everything from one origin.

The app uses x-input for search and virtualizes a vertical scroll-view with 76-pixel rows. It retains eight extra rows on each side and increases the catalog length by 10,000 near the end. The demo targets browsers. Native iOS and Android hosts are outside this build.

IBM Plex Sans is bundled under the SIL Open Font License in static/OFL.txt.
