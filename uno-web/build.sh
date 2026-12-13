#!/bin/sh
set -eu
cd "$(dirname "$0")"
dotnet publish -c Release -f net10.0-browserwasm -o dist
python3 - <<'PY'
from pathlib import Path
import re
page = Path('dist/wwwroot/index.html')
html = re.sub(r'<title>.*?</title>', '<title>Market · Uno</title>', page.read_text())
if "<title>" not in html:
    html = html.replace("</head>", "<title>Market · Uno</title></head>")
assert '</body>' in html
page.write_text(html.replace('</body>', Path('meter.html').read_text() + '</body>'))
PY
# Cloudflare negotiates compression for the original assets.
printf '**/*.gz\n**/*.br\n' >dist/wwwroot/.assetsignore
