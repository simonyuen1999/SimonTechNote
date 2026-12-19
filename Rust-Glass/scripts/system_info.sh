#!/usr/bin/env bash
# Collect a small system report and open it in the default browser.
set -euo pipefail

report="${TMPDIR:-/tmp}/rust-glass-system-report.html"

{
  cat <<'HTML'
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rust Glass - System Report</title>
  <style>
    :root { color-scheme: dark; }
    body {
      margin: 0;
      min-height: 100vh;
      display: grid;
      place-items: center;
      background: radial-gradient(circle at 20% 20%, #3d5afe55, transparent 55%),
                  radial-gradient(circle at 85% 80%, #ff7a5944, transparent 50%),
                  #071324;
      color: #f4f7ff;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    }
    main {
      width: min(760px, calc(100% - 48px));
      padding: 36px;
      border: 1px solid #ffffff2e;
      border-radius: 24px;
      background: #ffffff12;
      box-shadow: 0 24px 70px #00000066;
      backdrop-filter: blur(20px);
    }
    h1 { margin: 0 0 6px; font-size: 28px; letter-spacing: -0.02em; }
    p.lead { margin: 0 0 24px; color: #a9bde1; }
    pre {
      margin: 0;
      padding: 20px;
      overflow: auto;
      border-radius: 14px;
      background: #020817a8;
      color: #b9d4ff;
      font: 14px/1.6 ui-monospace, SFMono-Regular, Menlo, monospace;
      white-space: pre-wrap;
    }
  </style>
</head>
<body>
  <main>
    <h1>System Report</h1>
    <p class="lead">Started by Rust Glass Launcher as a detached shell application.</p>
    <pre>
HTML
  printf 'Generated: %s\n' "$(date '+%Y-%m-%d %H:%M:%S %Z')"
  if command -v sw_vers >/dev/null 2>&1; then
    sw_vers
  fi
  uname -a
  printf 'Shell: %s\n' "${SHELL:-unknown}"
  cat <<'HTML'
</pre>
  </main>
</body>
</html>
HTML
} > "$report"

if command -v open >/dev/null 2>&1; then
  open "$report"
elif command -v xdg-open >/dev/null 2>&1; then
  xdg-open "$report" >/dev/null 2>&1
else
  printf 'Report written to %s\n' "$report"
fi
