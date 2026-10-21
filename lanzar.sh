#!/usr/bin/env bash
# Lanza Factora en modo desarrollo (Vite + ventana de Tauri). Ciérrala con la ventana o con Ctrl+C.
set -euo pipefail
cd "$(dirname "$0")/app"
[ -d node_modules ] || npm install
exec npm run tauri dev
