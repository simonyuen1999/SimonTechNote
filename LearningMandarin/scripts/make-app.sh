#!/usr/bin/env bash
# Build a release binary and package it as a local macOS app bundle.
set -euo pipefail
cd "$(dirname "$0")/.."

# The icon is generated locally and is not tracked (see .gitignore).
if [[ ! -f assets/AppIcon.icns ]]; then
    if ! python3 -c 'import PIL' >/dev/null 2>&1; then
        echo "assets/AppIcon.icns is missing. Install Python 3 with Pillow to regenerate it:" >&2
        echo "  python3 -m pip install --user Pillow" >&2
        echo "then rerun ./scripts/make-app.sh" >&2
        exit 1
    fi
    python3 scripts/make_icon.py
fi

cargo build --release

APP="$PWD/dist/LearningMandarin.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/LearningMandarin "$APP/Contents/MacOS/LearningMandarin"
cp Info.plist "$APP/Contents/Info.plist"
cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
chmod +x "$APP/Contents/MacOS/LearningMandarin"

# A local ad-hoc signature is enough to run on this Mac. For distribution, use a
# Developer ID signature and notarisation; for microphone permission in a later
# version, keep the signing identity stable so macOS remembers the consent.
if command -v codesign >/dev/null 2>&1; then
    codesign --force --sign - "$APP" >/dev/null
fi

echo "Built: $APP"
echo "Open it with: open \"$APP\""
