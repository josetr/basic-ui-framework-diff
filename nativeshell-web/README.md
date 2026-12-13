# Market — Native Shell

A TSX version of the GPUI catalog demo for Native Shell (nsh.dev, CLI 0.4.0).
Run `./build.sh` to check, test and package the app, then `wrangler deploy` to publish the dedicated Worker.

The virtualized List grows in batches of 10,000 SKUs based on twenty products. Search by name or exact SKU, filter by department, tap products to add them and use the footer to review the basket. Reloading clears the basket.

The HTML overlay samples browser animation callbacks during interaction and for three seconds afterward, just like the GPUI demo. It does not measure rendered frames or input latency.
