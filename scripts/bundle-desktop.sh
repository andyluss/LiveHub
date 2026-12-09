#!/usr/bin/env bash
set -euo pipefail

# Dev/bundle helper for the Tauri shell:
# 1. build a release daemon;
# 2. build the web UI;
# 3. place livehubd + web assets next to the desktop binary.
#
# Distribution signing/notarization is intentionally out of scope.

cargo build -p lh-server --release --bin livehubd
pnpm --dir apps/web build

mkdir -p target/release/web
cp -R apps/web/dist/. target/release/web/

echo "desktop sidecar ready: target/release/livehubd + target/release/web"
