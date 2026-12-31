#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v node >/dev/null 2>&1; then
  echo "Node.js 18+ is required. Install from https://nodejs.org or run: brew install node" >&2
  exit 1
fi
exec env PORT="${PORT:-8080}" HOST="${HOST:-127.0.0.1}" node server.js
