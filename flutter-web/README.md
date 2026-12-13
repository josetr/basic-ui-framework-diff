# Market — Flutter Web

Built with Flutter 3.50.3. The WebAssembly build includes JavaScript fallback and serves renderer assets locally. IBM Plex Sans is bundled under the SIL Open Font License in fonts/OFL.txt.

Run from this directory:

```sh
flutter pub get
flutter analyze
flutter test
flutter build web --release --wasm --no-web-resources-cdn
wrangler deploy
```
