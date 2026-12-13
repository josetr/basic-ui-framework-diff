# Market — Svelte

Run `npm ci`, then `npm run dev` for local development. Use `npm test` and `npm run build` before publishing the static dist directory with `wrangler deploy`.

Svelte renders a window of 76-pixel rows with six extra rows on each side. The browser handles scrolling and text editing. SKU lookup and filtering use the same twenty products as the other demos. Each time the viewport nears the end, the catalog grows by 10,000 rows without allocating a full array of products.

IBM Plex Sans is bundled under the SIL Open Font License in public/OFL.txt.
