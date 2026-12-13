#!/bin/sh
set -eu
cd "$(dirname "$0")"
coi build
cp fonts/* style.css dist/
python3 - <<'PY'
from pathlib import Path
p = Path('dist/index.html')
html = p.read_text().replace('</head>', '<link rel="stylesheet" href="/style.css"></head>')
p.write_text(html.replace('</body>', Path('meter.html').read_text() + '</body>'))
PY
