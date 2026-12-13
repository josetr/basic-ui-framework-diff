# Market — Avalonia

Use the .NET 10 SDK with the wasm-tools workload. Build from this directory and deploy the published web assets with Wrangler.

```sh
dotnet workload install wasm-tools
dotnet publish -c Release -o dist
wrangler deploy
```

The browser runs the C# app with Avalonia.Browser. A TextBox filters the catalog. A ScrollViewer hosts a Canvas with 76-pixel rows. Rows outside the viewport and a small buffer are removed as you scroll. The catalog extends in batches of 10,000 SKUs.

IBM Plex Sans is bundled under the SIL Open Font License in fonts/OFL.txt.
