#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/setup.sh [web|electron|tauri|all]

Resolve dependencies for a build target:
  web       JavaScript dependencies only (default)
  electron  JavaScript dependencies, including the Electron binary
  tauri     JavaScript dependencies plus Rust crates
  all       Everything needed for web, Electron, and Tauri 2

Requirements:
  Node.js 22.13 or newer
  Rust 1.92 or newer for Tauri
  The project's .nvmrc selects Node 24 when used with nvm.

Tauri also needs platform-specific WebView/build libraries. See DEPLOY.md.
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

if ! command -v node >/dev/null 2>&1; then
  echo "Node.js is not installed. Install Node.js 22.13 or newer, then rerun this script." >&2
  exit 1
fi

if ! command -v npm >/dev/null 2>&1; then
  echo "npm is not installed. Install npm, then rerun this script." >&2
  exit 1
fi

if ! node -e '
const [major, minor] = process.versions.node.split(".").map(Number);
process.exit(major > 22 || (major === 22 && minor >= 13) ? 0 : 1);
'; then
  echo "Node.js 22.13 or newer is required; found $(node --version)." >&2
  echo "If you use nvm: run 'nvm install' and 'nvm use' in this directory." >&2
  exit 1
fi

echo "==> Node.js $(node --version), npm $(npm --version)"
echo "==> Resolving npm dependencies from package-lock.json"
npm ci

if [ "$target" = "electron" ] || [ "$target" = "all" ]; then
  electron_version="$(node -p "require('./node_modules/electron/package.json').version")"
  echo "    Electron package: $electron_version"
fi

if [ "$target" = "tauri" ] || [ "$target" = "all" ]; then
  if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    echo "Rust is not installed. Install Rust 1.92 or newer (rustup) for Tauri." >&2
    exit 1
  fi

  rust_version="$(rustc --version | awk '{print $2}')"
  if ! awk -v v="$rust_version" -v r="1.92" '
    BEGIN {
      split(v, actual, ".");
      split(r, required, ".");
      exit (actual[1] > required[1] ||
            (actual[1] == required[1] && actual[2] >= required[2])) ? 0 : 1;
    }
  '; then
    echo "Rust 1.92 or newer is required; found $rust_version." >&2
    echo "Install or update it with rustup, then rerun this script." >&2
    exit 1
  fi

  echo "    Rust $rust_version, $(cargo --version)"
  echo "==> Resolving Rust crates from src-tauri/Cargo.lock"
  cargo fetch --locked --manifest-path "$project_root/src-tauri/Cargo.toml"

  if [ "$(uname -s)" = "Darwin" ] && ! xcode-select -p >/dev/null 2>&1; then
    echo "    Warning: Xcode Command Line Tools were not detected."
    echo "    Install them with: xcode-select --install"
  fi

  if [ "$(uname -s)" = "Linux" ]; then
    echo "    Note: on Linux, Tauri also needs WebKitGTK and other system libraries."
    echo "    See DEPLOY.md for the package list for your distribution."
  fi
fi

echo
echo "Dependencies are ready."
echo "Next: ./scripts/build.sh $target"
