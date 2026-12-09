#!/usr/bin/env bash
set -euo pipefail

# Sign/notarize a built .app. Requires Apple Developer credentials in env:
# APPLE_SIGNING_IDENTITY, APPLE_ID, APPLE_PASSWORD, APPLE_TEAM_ID.
#
# Usage: scripts/sign-macos.sh path/to/LiveHub.app

APP="${1:?usage: sign-macos.sh path/to/LiveHub.app}"
: "${APPLE_SIGNING_IDENTITY:?missing APPLE_SIGNING_IDENTITY}"
: "${APPLE_ID:?missing APPLE_ID}"
: "${APPLE_PASSWORD:?missing APPLE_PASSWORD}"
: "${APPLE_TEAM_ID:?missing APPLE_TEAM_ID}"

ZIP="${APP%.app}.zip"

codesign --deep --force --options runtime --timestamp \
  --sign "$APPLE_SIGNING_IDENTITY" "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

ditto -c -k --keepParent "$APP" "$ZIP"
xcrun notarytool submit "$ZIP" \
  --apple-id "$APPLE_ID" \
  --password "$APPLE_PASSWORD" \
  --team-id "$APPLE_TEAM_ID" \
  --wait
xcrun stapler staple "$APP"

echo "signed + notarized: $APP"
