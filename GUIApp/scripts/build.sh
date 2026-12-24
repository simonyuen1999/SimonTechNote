#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/build.sh [web|electron|tauri|all]

Build targets:
  web       Static web app in dist/ (main document: dist/index.html)
  electron  Electron app packaged by Forge (ZIP in out/make/)
  tauri     Unsigned Tauri 2 app bundle for the current platform
  all       Build web, Electron, and Tauri 2 (default: web)

The Tauri target uses --no-sign --bundles app so it works without a code-signing
certificate. For signed/distribution builds, use:
  npm run tauri:build

If node_modules is missing, this script runs scripts/setup.sh first.
EOF
}

target="${1:-web}"
case "$target" in
  -h|--help)
    usage
    exit 0
    ;;
  web|electron|tauri|all)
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
  echo "==> Dependencies are missing; running setup for '$target'"
  "$project_root/scripts/setup.sh" "$target"
fi

build_web() {
  echo
  echo "==> Building the web app"
  npm run build
  echo "    Main HTML: $project_root/dist/index.html"
}

build_electron() {
  echo
  echo "==> Type-checking and packaging the Electron app"
  npm run typecheck
  npm run electron:make
  echo "    Electron artifacts: $project_root/out/"
}

build_tauri() {
  echo
  echo "==> Type-checking and building the Tauri 2 app (unsigned)"
  npm run typecheck
  npm run tauri:build -- --no-sign --bundles app
  echo "    Tauri bundle directory: $project_root/src-tauri/target/release/bundle/"
}

case "$target" in
  web)
    build_web
    ;;
  electron)
    build_electron
    ;;
  tauri)
    build_tauri
    ;;
  all)
    build_web
    build_electron
    build_tauri
    ;;
esac

echo
echo "Build complete for target: $target"
