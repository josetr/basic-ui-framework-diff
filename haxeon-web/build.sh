#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

if [[ -n "${HAXEON:-}" ]]; then
  haxeon_bin="$HAXEON"
elif [[ -n "${HAXEON_ROOT:-}" ]]; then
  haxeon_bin="$HAXEON_ROOT/scripts/haxeon"
elif command -v haxeon >/dev/null 2>&1; then
  haxeon_bin="haxeon"
elif [[ -x "../../haxeon/scripts/haxeon" ]]; then
  haxeon_bin="../../haxeon/scripts/haxeon"
else
  echo "haxeon CLI not found. Install Haxeon or set HAXEON_ROOT=/path/to/haxeon." >&2
  exit 1
fi

"$haxeon_bin" build --project . --target wasm32 --build-mode release

rm -rf dist
cp -R build/web/wasm32 dist
cp LICENSE-APACHE dist/LICENSE-APACHE
if [[ ! -f dist/haxeon-host.js && -n "${HAXEON_ROOT:-}" && -f "$HAXEON_ROOT/stdlib/haxeon/wasm/haxeon-host.js" ]]; then
  cp "$HAXEON_ROOT/stdlib/haxeon/wasm/haxeon-host.js" dist/haxeon-host.js
fi
