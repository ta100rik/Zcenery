#!/bin/bash
# Serves the website on this computer and opens it: http://localhost:8080 (another port: PORT=9000).
# A web server is needed because browsers don't run the pages' modules from a file:// page.
# With Node.js 22.6 or newer it runs the website with its library (apps/server/); else python3 serves
# the pages only (no library). Ctrl-C stops it.
set -euo pipefail

SITE=$(cd "$(dirname "$0")/site" && pwd)
SERVER=$(cd "$(dirname "$0")/../server" && pwd)
PORT=${PORT:-8080}
URL="http://localhost:$PORT/"

open_browser() {
  sleep 1
  if command -v open >/dev/null; then open "$URL"
  elif command -v xdg-open >/dev/null; then xdg-open "$URL" >/dev/null 2>&1
  fi
}

echo "Zcenery website: $URL  · Ctrl-C stops it"
open_browser &
if command -v node >/dev/null && node -e 'const [a,b]=process.versions.node.split(".").map(Number);process.exit(a>22||(a===22&&b>=6)?0:1)'; then
  [ -d "$SERVER/node_modules" ] || (cd "$SERVER" && npm ci --no-audit --no-fund)
  cd "$SERVER" && PORT=$PORT exec npm start --silent
fi
echo "  (no Node.js 22.6+: the pages only, without the library)"
if command -v python3 >/dev/null && python3 -c 'import http.server' 2>/dev/null; then
  exec python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$SITE"
fi
echo "✗ Serving needs Node.js 22.6+ or python3." >&2
exit 1
