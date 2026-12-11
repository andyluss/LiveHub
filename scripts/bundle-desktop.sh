#!/usr/bin/env bash
set -euo pipefail

# Prepare the Tauri bundle resources:
# - release daemon;
# - web assets;
# - both under src-tauri/resources so Tauri includes them.
#
# Signing/notarization/updater are separate steps.

cargo build -p lh-server --release --bin livehubd
pnpm --filter livehub-web build

RESOURCES="apps/desktop/src-tauri/resources"
DAEMON="target/release/livehubd"
if [ ! -f "$DAEMON" ] && [ -f "target/release/livehubd.exe" ]; then
  DAEMON="target/release/livehubd.exe"
fi

mkdir -p "$RESOURCES/binaries" "$RESOURCES/web" target/release/web
cp "$DAEMON" "$RESOURCES/binaries/"
cp -R apps/web/dist/. "$RESOURCES/web/"
cp -R apps/web/dist/. target/release/web/

echo "desktop resources ready: $RESOURCES/binaries + $RESOURCES/web"
