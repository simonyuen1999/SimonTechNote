#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/run.sh [web|preview|electron|tauri]

Run options:
  web       Vite development server with hot reload, http://127.0.0.1:5173/
  preview   Serve the production build from dist/, http://127.0.0.1:4173/
  electron  Open the Electron development window (Electron Forge)
  tauri     Open the Tauri 2 development window

Port 5173 is used by the web dev server, Electron Forge dev, and Tauri dev.
Stop one before starting another. The production preview uses port 4173.
EOF
}

target="${1:-web}"
case "$target" in
  -h|--help)
    usage
    exit 0
    ;;
  web|preview|electron|tauri)
    ;;
  *)
    echo "Unknown target: $target" >&2
    usage >&2
    exit 1
    ;;
esac

project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_root"

if [ ! -d node_modules ]; then
  setup_target="$target"
  if [ "$target" = "preview" ]; then
    setup_target="web"
  fi
  echo "==> Dependencies are missing; running setup for '$setup_target'"
  "$project_root/scripts/setup.sh" "$setup_target"
fi

case "$target" in
  web)
    echo "==> Starting Vite dev server"
    exec npm run dev
    ;;
  preview)
    if [ ! -f "$project_root/dist/index.html" ]; then
      echo "==> Production build is missing; building it first"
      "$project_root/scripts/build.sh" web
    fi
    echo "==> Serving production build"
    exec npm run preview
    ;;
  electron)
    echo "==> Starting Electron Forge development app"
    exec npm run electron:start
    ;;
  tauri)
    echo "==> Starting Tauri 2 development app"
    exec npm run tauri:dev
    ;;
esac
