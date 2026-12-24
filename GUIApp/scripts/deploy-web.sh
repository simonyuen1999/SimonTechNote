#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/deploy-web.sh [options]

Build the static web app and copy dist/ to the wiki host.

Defaults:
  WIKI_HOST=wiki
  REMOTE_PATH=/var/www/html/GUIApp
  PUBLIC_URL=https://www.cmee4k.com/GUIApp/

Remote target:
  /var/www/html/GUIApp/index.html is the main HTML document.
  The remote folder is managed by this script; rsync --delete removes stale
  hashed assets. To protect the rest of the web root, REMOTE_PATH must end in
  /GUIApp unless ALLOW_ANY_REMOTE_PATH=1 is set.

Options:
  --host HOST         SSH host/alias (default: wiki)
  --remote-path PATH  Remote deployment directory
  --public-url URL    URL checked after deployment (empty to skip)
  --skip-install      Do not run npm ci
  --skip-build        Reuse the existing dist/ build
  --dry-run           Build locally, print remote steps, do not connect
  -h, --help          Show this help

Environment overrides:
  WIKI_HOST, REMOTE_PATH, PUBLIC_URL, ALLOW_ANY_REMOTE_PATH
  SSH_OPTS may contain extra options; a space-separated string is supported.
EOF
}

wiki_host="${WIKI_HOST:-wiki}"
remote_path="${REMOTE_PATH:-/var/www/html/GUIApp}"
public_url="${PUBLIC_URL:-https://www.cmee4k.com/GUIApp/}"
skip_install=0
skip_build=0
dry_run=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --host)
      if [ "$#" -lt 2 ]; then
        echo "--host requires a value." >&2
        exit 1
      fi
      wiki_host="$2"
      shift 2
      ;;
    --remote-path)
      if [ "$#" -lt 2 ]; then
        echo "--remote-path requires a value." >&2
        exit 1
      fi
      remote_path="$2"
      shift 2
      ;;
    --public-url)
      if [ "$#" -lt 2 ]; then
        echo "--public-url requires a value." >&2
        exit 1
      fi
      public_url="$2"
      shift 2
      ;;
    --skip-install)
      skip_install=1
      shift
      ;;
    --skip-build)
      skip_build=1
      shift
      ;;
    --dry-run)
      dry_run=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_root"

# Normalize the remote directory. Keep this deliberately strict because the
# upload uses --delete and the web root contains other applications.
while [ "${remote_path%/}" != "$remote_path" ]; do
  remote_path="${remote_path%/}"
done

case "$remote_path" in
  ""|/)
    echo "REMOTE_PATH must name a deployment directory, not '/'." >&2
    exit 1
    ;;
esac

case "$remote_path" in
  *..*)
    echo "REMOTE_PATH must not contain '..'." >&2
    exit 1
    ;;
  *[!A-Za-z0-9._/-]*)
    echo "REMOTE_PATH contains unsupported characters: $remote_path" >&2
    exit 1
    ;;
esac

case "$wiki_host" in
  ""|-*|*[!A-Za-z0-9_.@:-]*)
    echo "Invalid SSH host or alias: $wiki_host" >&2
    exit 1
    ;;
esac

if [ "${ALLOW_ANY_REMOTE_PATH:-0}" != "1" ]; then
  case "$remote_path" in
    */GUIApp)
      ;;
    *)
      echo "Refusing to delete files outside a directory named GUIApp." >&2
      echo "Use REMOTE_PATH=/var/www/html/GUIApp, or set ALLOW_ANY_REMOTE_PATH=1." >&2
      exit 1
      ;;
  esac
fi

if ! command -v ssh >/dev/null 2>&1; then
  echo "ssh is not installed or not on PATH." >&2
  exit 1
fi

if ! command -v rsync >/dev/null 2>&1; then
  echo "rsync is not installed or not on PATH." >&2
  exit 1
fi

echo "==> Target: ${wiki_host}:${remote_path}"
if [ -n "$public_url" ]; then
  echo "    Public URL: $public_url"
fi

if [ "$skip_install" -eq 0 ]; then
  "$project_root/scripts/setup.sh" web
fi

if [ "$skip_build" -eq 0 ]; then
  "$project_root/scripts/build.sh" web
fi

if [ ! -f "$project_root/dist/index.html" ]; then
  echo "dist/index.html is missing. Build the web app first." >&2
  exit 1
fi

# SSH_OPTS is intentionally expanded as separate words. Example:
#   SSH_OPTS="-o BatchMode=yes -o ConnectTimeout=10" scripts/deploy-web.sh
# shellcheck disable=SC2086
ssh_command() {
  ssh ${SSH_OPTS:-} "$@"
}

chmod_request="find '$remote_path' -type d -exec chmod 755 {} +; find '$remote_path' -type f -exec chmod 644 {} +"
restorecon_request="if command -v restorecon >/dev/null 2>&1; then restorecon -R '$remote_path'; fi"

if [ "$dry_run" -eq 1 ]; then
  echo
  echo "==> Dry run: no remote changes will be made"
  echo "    ssh ${SSH_OPTS:-} $wiki_host \"mkdir -p '$remote_path'\""
  echo "    ssh ${SSH_OPTS:-} $wiki_host \"command -v rsync >/dev/null 2>&1\""
  echo "    rsync -rlptz --delete --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r dist/ ${wiki_host}:${remote_path}/"
  echo "    ssh ${SSH_OPTS:-} $wiki_host \"$chmod_request\""
  echo "    ssh ${SSH_OPTS:-} $wiki_host \"$restorecon_request\""
  echo "    ssh ${SSH_OPTS:-} $wiki_host \"test -f '$remote_path/index.html'\""
  if [ -n "$public_url" ]; then
    echo "    curl -fsS -I '$public_url'"
  fi
  exit 0
fi

echo
echo "==> Checking SSH access and remote rsync"
remote_parent="$(dirname "$remote_path")"
if ! ssh_command "$wiki_host" "test -d '$remote_parent'"; then
  echo "Cannot SSH to $wiki_host, or the remote parent directory is missing:" >&2
  echo "  $remote_parent" >&2
  exit 1
fi

if ! ssh_command "$wiki_host" "command -v rsync >/dev/null 2>&1"; then
  echo "rsync is missing on $wiki_host. Install rsync on the remote host." >&2
  exit 1
fi

echo "==> Creating remote directory"
ssh_command "$wiki_host" "mkdir -p '$remote_path'"

echo "==> Uploading dist/ to ${wiki_host}:${remote_path}/"
rsync -rlptz --delete \
  --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r \
  "$project_root/dist/" "${wiki_host}:${remote_path}/"

echo "==> Setting permissions and SELinux context"
ssh_command "$wiki_host" "$chmod_request"
ssh_command "$wiki_host" "$restorecon_request"

if ! ssh_command "$wiki_host" "test -f '$remote_path/index.html'"; then
  echo "Deployment finished but the main HTML document is missing." >&2
  exit 1
fi

echo "    Main HTML: ${wiki_host}:${remote_path}/index.html"

if [ -n "$public_url" ] && command -v curl >/dev/null 2>&1; then
  if curl -fsS -I --max-time 20 "$public_url" >/dev/null 2>&1; then
    echo "    HTTP check OK: $public_url"
  else
    echo "    Warning: HTTP check failed for $public_url; verify Apache and DNS." >&2
  fi
fi

echo
echo "Deployment complete."
