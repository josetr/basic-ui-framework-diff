#!/bin/sh
set -eu
cd "$(dirname "$0")"
nsh check
nsh test
nsh package --target web -o dist
python3 - <<'PY'
from pathlib import Path
import json
page = Path('dist/nativeshell-web/index.html')
html = page.read_text().replace('<title>nativeshell-web</title>', '<title>Market · Native Shell</title>')
page.write_text(html.replace('</body>', Path('meter.html').read_text() + '</body>'))
manifest = page.with_name("manifest.webmanifest")
data = json.loads(manifest.read_text())
data.update(name="Market", short_name="Market")
manifest.write_text(json.dumps(data, indent=2) + "\n")
PY
