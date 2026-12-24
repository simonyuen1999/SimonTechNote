# Deployment and Operations Guide — GUIApp

This guide covers dependency resolution, builds, local runs, and deployment of the web app to the wiki host.

- [Quick reference](#quick-reference)
- [1. Requirements](#1-requirements)
- [2. Resolve dependencies](#2-resolve-dependencies)
- [3. Build](#3-build)
- [4. Run locally](#4-run-locally)
- [5. Deploy the web app to the wiki host](#5-deploy-the-web-app-to-the-wiki-host)
- [6. Main HTML file and URL](#6-main-html-file-and-url)
- [7. Verification and troubleshooting](#7-verification-and-troubleshooting)

## Quick reference

```bash
cd SimonTechNote/GUIApp

# Resolve dependencies
./scripts/setup.sh web

# Build everything local (web + Electron ZIP + Tauri app)
./scripts/build.sh all

# Build just one target
./scripts/build.sh web
./scripts/build.sh electron
./scripts/build.sh tauri

# Run locally
./scripts/run.sh web          # http://127.0.0.1:5173/
./scripts/run.sh preview      # http://127.0.0.1:4173/
./scripts/run.sh electron
./scripts/run.sh tauri

# Deploy the static web build to the wiki host
./scripts/deploy-web.sh
```

The deploy script defaults to:

- SSH host/alias: `wiki`
- Remote directory: `/var/www/html/GUIApp`
- Public URL: `https://www.cmee4k.com/GUIApp/`

The **main HTML file is `index.html`**. The deployed main document is:

```text
/var/www/html/GUIApp/index.html
```

## 1. Requirements

### Web build

- Node.js **22.13 or newer**
- npm
- No Rust, Electron, or web server runtime is required for the [dist](dist) build itself.

The repository includes `.nvmrc` selecting Node 24:

```bash
nvm use
```

If the requested version is not installed:

```bash
nvm install
nvm use
```

### Electron

- Node.js 22.13+
- npm
- Platform-specific Electron packaging support. This project has been verified on macOS arm64.
- No globally installed Rust is required.

`npm ci` downloads Electron through its postinstall step. Electron Forge handles scaffolding, Vite integration, packaging, and ZIP creation.

### Tauri 2

- Node.js 22.13+
- Rust **1.92 or newer** (`rustc` and `cargo`)
- Tauri 2 CLI is installed locally through `@tauri-apps/cli`; no global Tauri CLI is required.
- Platform build dependencies.

macOS:

```bash
xcode-select --install
```

Debian/Ubuntu:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Fedora/RHEL-family (package names can vary by release):

```bash
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel
sudo dnf group install "c-development"
```

Windows:

- Microsoft Visual Studio C++ Build Tools
- WebView2 Runtime (usually already present on current Windows installations)
- Rust toolchain for Windows

Install Rust with rustup if necessary:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Wiki host deployment

The current SSH alias is:

```text
wiki
```

The remote web root is:

```text
/var/www/html/GUIApp/
```

The public site is:

```text
https://www.cmee4k.com/GUIApp/
```

The wiki server currently has:

- Apache 2.4 with `DocumentRoot /var/www/html`
- `rsync` installed
- SELinux `restorecon` available
- An SSH alias `wiki` that logs in as `root`

The deploy script assumes the SSH user can create `/var/www/html/GUIApp`, change its permissions, and run `restorecon`. It does not use `sudo`.

Requirements on the workstation:

- `rsync`
- `ssh`
- access to the `wiki` SSH alias, or another reachable host with `--host`
- `curl` if you want the optional post-deploy HTTP check

No Node.js, Rust, Electron, or Tauri installation is required on the wiki web server. Only the static `dist/` files are uploaded.

## 2. Resolve dependencies

### JavaScript dependencies

`package-lock.json` is committed. Prefer the reproducible install:

```bash
npm ci
```

Use `npm install` only when intentionally changing packages or updating the lockfile. Do not deploy with a different, uncommitted dependency set.

Helper:

```bash
./scripts/setup.sh web
```

What it does:

1. Checks the Node.js version.
2. Runs `npm ci`.
3. For Tauri, checks Rust and runs `cargo fetch --locked`.

### Rust dependencies

Tauri dependencies are locked by [src-tauri/Cargo.lock](src-tauri/Cargo.lock):

```bash
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
```

Helper:

```bash
./scripts/setup.sh tauri
```

### Tauri environment check

Tauri also provides an environment diagnostic:

```bash
npx tauri info
```

Use it to inspect WebView and system-library availability. On Linux, the exact package names depend on the distribution; see the Tauri prerequisites for your release.

## 3. Build

### Web app

```bash
npm run build
```

This runs TypeScript checks and produces:

```text
dist/
├── index.html
├── favicon.png
├── apple-touch-icon.png
└── assets/
    ├── index-<hash>.js
    └── index-<hash>.css
```

The main document is [dist/index.html](dist/index.html).

Convenience script:

```bash
./scripts/build.sh web
```

### Electron

```bash
npm run electron:make
```

Outputs are under:

```text
out/
├── Contact List-darwin-arm64/Contact List.app
└── make/zip/darwin/arm64/Contact List-darwin-arm64-0.1.0.zip
```

Platform-specific output names and architectures vary. The exact Electron Forge Vite build and packaging steps are driven by [forge.config.mts](forge.config.mts).

Convenience script:

```bash
./scripts/build.sh electron
```

### Tauri 2

For a local unsigned build that does not require a signing certificate:

```bash
npm run tauri:build -- --no-sign --bundles app
```

Output:

```text
src-tauri/target/release/bundle/macos/Contact List.app
```

Platform-specific bundles may differ. For signed distribution builds, configure the Tauri signing environment for the target platform and run:

```bash
npm run tauri:build
```

Convenience script:

```bash
./scripts/build.sh tauri
```

The convenience script deliberately uses `--no-sign --bundles app` for local verification. A signed distribution workflow should use the appropriate Tauri signing credentials and bundle targets.

### All targets

```bash
./scripts/build.sh all
```

This builds the web app, Electron ZIP, and unsigned Tauri 2 app for the current platform. The Tauri and Electron shell builds each use the shared frontend but produce independent desktop applications.

## 4. Run locally

### Web development server

```bash
./scripts/run.sh web
# http://127.0.0.1:5173/
```

This is Vite with hot reload.

### Production web preview

```bash
./scripts/build.sh web
./scripts/run.sh preview
# http://127.0.0.1:4173/
```

Vite `preview` is for local verification. For real hosting, copy the static `dist/` files to the web server as described below.

### Electron development window

```bash
./scripts/run.sh electron
```

### Tauri 2 development window

```bash
./scripts/run.sh tauri
```

The web dev server, Electron Forge dev, and Tauri dev all use port **5173**. Do not run them simultaneously; stop the current one before starting another. The production preview uses port **4173**.

## 5. Deploy the web app to the wiki host

### 5.1 Scripted deployment

```bash
cd SimonTechNote/GUIApp
./scripts/deploy-web.sh
```

Default behavior:

1. Runs `npm ci`.
2. Runs `npm run build`.
3. Connects to `wiki` and checks SSH/rsync.
4. Creates `/var/www/html/GUIApp`.
5. Uploads only the contents of `dist/` into `/var/www/html/GUIApp/`.
6. Removes stale hashed asset files with `rsync --delete`.
7. Sets directories to `755` and files to `644`.
8. Runs `restorecon -R /var/www/html/GUIApp` when SELinux tools are available.
9. Verifies `/var/www/html/GUIApp/index.html`.
10. Checks `https://www.cmee4k.com/GUIApp/` if `curl` is available.

Because the upload uses `--delete`, the script protects against accidentally targeting the whole web root. By default `REMOTE_PATH` must end in `/GUIApp`. It refuses a path such as `/var/www/html`. Only override that protection if you have deliberately changed the destination:

```bash
REMOTE_PATH=/var/www/html/SomeOtherDirectory ALLOW_ANY_REMOTE_PATH=1 \
  ./scripts/deploy-web.sh
```

### 5.2 Dry run

Build locally and print the remote actions without connecting:

```bash
./scripts/deploy-web.sh --dry-run
```

Reuse an existing build and skip dependency installation:

```bash
./scripts/deploy-web.sh --dry-run --skip-install --skip-build
```

### 5.3 Options and overrides

```text
--host HOST         SSH alias or user@host (default: wiki)
--remote-path PATH  Remote deployment directory (default: /var/www/html/GUIApp)
--public-url URL    URL checked after deployment
--skip-install      Do not run npm ci
--skip-build        Reuse the current dist/
--dry-run           Do not connect to the remote host
```

Environment variables already supported:

```bash
WIKI_HOST=wiki
REMOTE_PATH=/var/www/html/GUIApp
PUBLIC_URL=https://www.cmee4k.com/GUIApp/
```

Example:

```bash
WIKI_HOST=wiki \
REMOTE_PATH=/var/www/html/GUIApp \
PUBLIC_URL=https://www.cmee4k.com/GUIApp/ \
./scripts/deploy-web.sh
```

If SSH is not key-based, either configure the `wiki` alias or pass extra SSH options:

```bash
SSH_OPTS="-o ConnectTimeout=15" ./scripts/deploy-web.sh
```

For non-interactive automation, add `BatchMode=yes` only after confirming key authentication works:

```bash
SSH_OPTS="-o BatchMode=yes -o ConnectTimeout=10" ./scripts/deploy-web.sh
```

### 5.4 Manual equivalent

If you prefer to run the steps manually:

```bash
cd SimonTechNote/GUIApp
npm ci
npm run build

ssh wiki "mkdir -p '/var/www/html/GUIApp'"
rsync -rlptz --delete \
  --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r \
  dist/ wiki:/var/www/html/GUIApp/

ssh wiki "find /var/www/html/GUIApp -type d -exec chmod 755 {} +"
ssh wiki "find /var/www/html/GUIApp -type f -exec chmod 644 {} +"
ssh wiki "if command -v restorecon >/dev/null 2>&1; then restorecon -R /var/www/html/GUIApp; fi"

ssh wiki "test -f /var/www/html/GUIApp/index.html"
curl -I https://www.cmee4k.com/GUIApp/
```

No Apache restart is needed for static file deployment.

### 5.5 Deployed directory shape

```text
/var/www/html/GUIApp/
├── index.html                  <-- main HTML document
├── favicon.png
├── apple-touch-icon.png
└── assets/
    ├── index-<hash>.js
    └── index-<hash>.css
```

The app uses relative asset URLs (`./assets/...`). That is why it works when hosted under `/GUIApp/` rather than only at a domain root. There are no client-side pages or routes, so no rewrite rule is required. Apache's normal `index.html` directory-index behavior serves the app.

### 5.6 Backup and rollback

Before updating an existing deployment, it is prudent to save the current directory on the server:

```bash
ssh wiki 'tar -C /var/www/html -czf /root/GUIApp-backup-$(date +%Y%m%d-%H%M%S).tgz GUIApp'
```

To roll back, extract the desired backup into `/var/www/html/`, then restore permissions and SELinux labels:

```bash
ssh wiki 'tar -C /var/www/html -xzf /root/GUIApp-backup-YYYYMMDD-HHMMSS.tgz'
ssh wiki 'chmod 755 /var/www/html/GUIApp'
ssh wiki 'find /var/www/html/GUIApp -type d -exec chmod 755 {} +'
ssh wiki 'find /var/www/html/GUIApp -type f -exec chmod 644 {} +'
ssh wiki 'restorecon -R /var/www/html/GUIApp'
```

Alternatively, check out an earlier Git revision, rebuild, and redeploy.

## 6. Main HTML file and URL

### Main HTML file

The application has exactly one HTML page:

```text
index.html
```

Source file:

```text
GUIApp/index.html
```

Production file:

```text
GUIApp/dist/index.html
```

Deployed file:

```text
/var/www/html/GUIApp/index.html
```

The page loads the hashed JavaScript and CSS from `./assets/` and the two icons from its own directory.

### URLs

After deployment:

```text
https://www.cmee4k.com/GUIApp/
https://www.cmee4k.com/GUIApp/index.html
```

Apache will normally serve `index.html` for the directory URL. No `.htaccess` or server-side application code is required.

### Data note

The web server stores only static files. Contacts and language preference are stored in the visitor's browser using `localStorage`. Different browsers, devices, and desktop apps do not share the list. A server-side API and database would be required for a centrally shared contact list.

## 7. Verification and troubleshooting

### Verify deployment

```bash
curl -I https://www.cmee4k.com/GUIApp/
curl -I https://www.cmee4k.com/GUIApp/index.html
```

Expected result: HTTP `200`.

Also check in the browser:

1. The page title is **Contact List**.
2. The header shows **Web app**.
3. The language selector offers **English**, **简体中文**, and **繁體中文**.
4. A contact can be added, edited, searched, and deleted.
5. A page reload keeps the contact and language.

If the deployed directory is served over HTTP instead of HTTPS, use the corresponding `http://` URL for that test.

### Common issues

| Symptom | Check |
| --- | --- |
| `404` at `/GUIApp/` | Confirm `/var/www/html/GUIApp/index.html` exists and Apache's `DocumentRoot` is `/var/www/html`. |
| `403 Forbidden` | Confirm directories are `755`, files are `644`, and SELinux context was restored with `restorecon`. |
| Old JavaScript/CSS after an update | Hard-refresh the browser. Asset filenames are hashed, so only `index.html` normally needs to be refreshed. |
| `ssh: Could not resolve hostname wiki` | Add the `wiki` host to SSH config, use `--host user@server`, or set `WIKI_HOST`. |
| `npm ci` fails | Confirm Node.js 22.13+ and that no uncommitted lockfile conflict exists. Use `nvm use` if available. |
| Electron dev window needs port 5173 | Stop the web dev server or Tauri dev window first. |
| Tauri build cannot find WebKit/GTK | Install the Linux Tauri prerequisites listed in section 1. |
| Tauri build prompted for signing | Use `npm run tauri:build -- --no-sign --bundles app` for local builds, or configure signing for distribution. |
| Portal page needs a server API | This repository is static/local-first. Add a backend; the server itself cannot store contacts without one. |

### Related documents

- [README.md](README.md) — design, the two desktop apps, and the web app
- [scripts/setup.sh](scripts/setup.sh) — dependency resolution
- [scripts/build.sh](scripts/build.sh) — builds
- [scripts/run.sh](scripts/run.sh) — local run targets
- [scripts/deploy-web.sh](scripts/deploy-web.sh) — wiki-host deployment
- [src-tauri/tauri.conf.json](src-tauri/tauri.conf.json) — Tauri configuration
- [forge.config.mts](forge.config.mts) — Electron Forge configuration
