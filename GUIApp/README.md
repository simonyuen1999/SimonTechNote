# Contact List — GUIApp

A small, local-first contact list built from one React + TypeScript + Vite frontend and delivered in three forms:

| Delivery target | What it is | Main entry point |
| --- | --- | --- |
| **Web app** | Static SPA served by a web server | `index.html` in the built `dist/` |
| **Desktop app 1 — Electron** | Desktop shell with bundled Chromium + Node.js | Electron main process opens the shared renderer |
| **Desktop app 2 — Tauri 2** | Desktop shell with Rust core + OS WebView | Rust core opens the shared renderer |

![Contact List app](docs/contact-list.png)

The list stores a **short name**, **real name**, **mobile number**, and **email**. It supports add, edit, delete, search, validation, and persistence across reloads. The interface is available in **English**, **Simplified Chinese**, and **Traditional Chinese**.

## The two desktop apps

The two desktop apps are **Electron** and **Tauri 2**. They are not two separate GUI implementations; they are two different desktop runtimes hosting the same React UI.

### Electron desktop app

Electron bundles **Chromium** and **Node.js** into the application:

```text
Electron main process (Node.js)
  └─ creates BrowserWindow, lifecycle, OS integration
preload script
  └─ narrow contextBridge API
renderer process (Chromium)
  └─ React + TypeScript + Vite UI
```

- The main process is `electron/main.ts`.
- The preload is `electron/preload.ts`; it exposes only a runtime marker and keeps Node APIs out of the renderer.
- The renderer is the same `src/` application.
- Production security settings: context isolation, no Node integration, sandboxed preload, and Electron Fuses.
- Packaging and development are managed by **Electron Forge** with its Vite plugin.
- Development: `npm run electron:start`
- Package: `npm run electron:make`

Electron is the heavier option because each app ships its own Chromium runtime, but it gives consistent rendering across operating systems and direct Node.js access in the main process.

### Tauri 2 desktop app

Tauri 2 uses a **Rust core** and the operating system's WebView:

```text
Rust core (Tauri)
  └─ window lifecycle, native capabilities, permissions
system WebView (WKWebView / WebView2 / WebKitGTK)
  └─ React + TypeScript + Vite UI
```

- The Rust shell is in `src-tauri/`.
- Tauri's capability file currently grants only `core:default`; this app does not call native Tauri commands.
- The production Tauri configuration injects a Content Security Policy.
- Development: `npm run tauri:dev`
- Build: `npm run tauri:build`
- The current major version is **Tauri 2** (this project uses Tauri 2.13.1). Tauri 2 adds mobile support, a permissions/capabilities model, plugins, and multi-webview support. It still uses the same core architecture as Tauri 1: Rust plus a platform WebView.

Tauri is much smaller because it does not bundle a browser engine, but rendering depends on the system WebView, so visual and API differences across operating systems must be tested.

### What the desktop apps share

Both desktop targets use:

- the same React components and CSS;
- the same TypeScript data model and validation;
- the same translation dictionaries;
- the same `localStorage` persistence;
- the same search, form, modal, and responsive behavior.

Only the shell code differs. The header shows a runtime badge: **Electron desktop** or **Tauri 2 desktop**.

## The web app

The web app is the same frontend built as a static single-page application:

```text
src/ ──Vite build──> dist/
                     ├── index.html          <-- main HTML document
                     ├── favicon.png
                     ├── apple-touch-icon.png
                     └── assets/
                         ├── index-*.js
                         └── index-*.css
```

- **Main HTML file:** `index.html`
- **Source entry:** `index.html` at the project root
- **Build entry:** `dist/index.html`
- **Deployed entry for the wiki host:** `/var/www/html/GUIApp/index.html`

The Vite base is `./`, so the same build works at a domain root or under a subdirectory such as `/GUIApp/`. The app has no client-side routes, so it needs no rewrite rules or `.htaccess` file.

A web server only serves the files. All contact data is stored in the browser profile, not on the web server. See [DEPLOY.md](DEPLOY.md) for build, dependency, local run, and wiki-host deployment instructions.

## Features

- Create, edit, and delete contacts
- Required-field, mobile-number, and email validation
- Search by short name, real name, mobile number, or email
- Automatic sorting by real name using the active language's collator
- Language switcher: English, 简体中文, 繁體中文
- Browser/OS language detection on first launch
- Local persistence of contacts and language
- Responsive layout for desktop and mobile widths
- No network calls or external runtime dependencies

## Design

### One frontend, three shells

```text
                         ┌─────────────────────────────┐
                         │ React UI + TypeScript + Vite │
                         │ src/                        │
                         └─────────────┬───────────────┘
                                       │
             ┌─────────────────────────┼─────────────────────────┐
             │                         │                         │
        Web build                   Electron                  Tauri 2
        dist/                  main + preload + Chromium     Rust + OS WebView
             │                         │                         │
        Any web server             Desktop app               Desktop app
```

The UI is deliberately separated from the runtime shell so the same product logic is demonstrated by both desktop frameworks.

### Runtime detection

`src/runtime.ts` checks:

- an Electron preload marker (`window.simonDesktop.shell`);
- the Tauri 2 internal bridge (`__TAURI_INTERNALS__`);
- otherwise, the browser.

This is what the runtime badge uses. It exists for demonstration and diagnostics; it does not change application behavior.

### Data model

```ts
interface Contact {
  id: string;
  shortName: string;
  realName: string;
  mobile: string;
  email: string;
  createdAt: string;
  updatedAt: string;
}
```

Contacts are sorted for display rather than stored in a fixed order. A stable ID is generated for each new contact. Stored data is validated when loaded so malformed records are ignored.

### Persistence

Persistence is implemented in `src/storage.ts` using:

- `simon-contact-list.contacts.v1` — the contact array;
- `simon-contact-list.language` — the selected language.

This makes every target work offline and keeps the web build free of server requirements. The tradeoff is that each browser profile and each desktop app has its own local list — there is no shared database or multi-user sync. A future shared version could keep this frontend and replace the storage adapter with an HTTP API backed by SQLite or PostgreSQL.

### Localization

Translations live in `src/i18n.ts`. The dictionary is typed by a shared `Messages` interface, so adding a new string forces every language to supply it. English, Simplified Chinese, and Traditional Chinese are supported. Language labels are shown in their own script, and the active language is remembered.

### UI structure

- `App.tsx` owns contact state, search, language, modals, and toasts.
- `ContactCard` renders one contact and its edit/delete actions.
- `ContactForm` is used for both create and edit.
- `ConfirmDialog` handles deletion confirmation.
- `Modal` wraps the native `<dialog>` element and handles Escape/backdrop behavior.
- `Icons.tsx` contains the small inline SVG icon set.
- `styles.css` contains the design tokens, layout, responsive rules, and motion rules.

The visual design uses a warm paper background, teal accent, serif display headings, and compact card-based records. The layout keeps contact actions visible without hiding the mobile number or email. Dialogs use native modal behavior, and the CSS respects `prefers-reduced-motion`.

### Validation and accessibility

- Forms use real labels, error descriptions, and `aria-invalid`.
- Dialogs are native `<dialog>` elements with labelled titles and descriptions.
- Buttons have accessible names, including per-contact edit/delete labels.
- The layout works at narrow widths.
- Form validation handles required fields, a 6–15 digit mobile number, and basic email syntax.
- Search normalizes whitespace/separators for phone-number lookups.

### Security decisions

- Electron: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, and a minimal preload bridge.
- Electron Forge applies production fuses at package time.
- Tauri 2: capability permissions are limited to `core:default`, and production CSP is configured.
- The frontend makes no network requests and has no remote code or external font dependencies.
- `mailto:` and `tel:` links use operating-system handlers. Electron routes external navigation through the system shell.

### Build and packaging stack

| Layer | Tooling |
| --- | --- |
| UI | React 19 |
| Language | TypeScript 5.9 |
| Bundler/dev server | Vite 8 |
| Web build | `npm run build` |
| Electron | Electron 45 + Electron Forge 8 + Vite plugin |
| Tauri | Tauri 2.13.1 + Rust |
| Desktop packaging | Forge makers and Tauri bundles |
| Node requirement | Node.js 22.13+ (`.nvmrc`: Node 24) |

## Project layout

```text
GUIApp/
├── index.html                  Vite HTML entry
├── src/                        Shared React frontend
│   ├── App.tsx
│   ├── i18n.ts
│   ├── storage.ts
│   ├── runtime.ts
│   ├── types.ts
│   ├── styles.css
│   └── components/
├── electron/
│   ├── main.ts
│   └── preload.ts
├── src-tauri/                  Tauri 2 Rust shell
│   ├── tauri.conf.json         Tauri app configuration
│   └── ...
├── scripts/
│   ├── setup.sh                Resolve dependencies
│   ├── build.sh                Build targets
│   ├── run.sh                  Run targets locally
│   └── deploy-web.sh           Deploy dist/ to the wiki host
├── DEPLOY.md                   Build, dependency, run, and deployment guide
├── forge.config.mts            Electron Forge configuration
├── tsconfig.json               Shared TypeScript configuration
├── vite.config.mts             Web/Tauri Vite build
└── dist/                       Generated web build
```

## Development and deployment

```bash
cd SimonTechNote/GUIApp
npm ci
./scripts/build.sh web
./scripts/run.sh preview      # http://127.0.0.1:4173/
```

The full dependency, build, desktop, and deployment procedures are in [DEPLOY.md](DEPLOY.md). The web deploy script targets the SSH alias `wiki` and `/var/www/html/GUIApp/`; the main deployed HTML document is `/var/www/html/GUIApp/index.html`.

## Known limitations

- No backend, authentication, or shared contact database.
- Browser/desktop data is local to each profile.
- No automated test suite is committed in this repository.
- Tauri mobile targets are supported by the framework but are not initialized in this project.
- Local desktop bundles are unsigned; public distribution would need platform signing/notarization.
- No import/export or contact sync yet.
