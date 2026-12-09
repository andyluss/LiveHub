# Security Policy

## Supported versions

LiveHub is pre-1.0. Security fixes target the `main` branch and the latest tagged
release. Older pre-release builds are not supported.

## Reporting a vulnerability

Do **not** open a public issue for a vulnerability.

- Prefer a private GitHub Security Advisory on the hosting repository.
- If advisories are not enabled yet, contact the project maintainer through the
  private channel listed in the repository profile.
- Include: affected version/commit, reproduction steps, impact, and any suggested fix.
- We will acknowledge receipt, investigate, and coordinate disclosure.

Please do not test against other people's deployments or data.

## Scope

In scope:

- `livehubd`, JSON-RPC/HTTP surface, session/auth handling.
- Web UI, XSS/CSRF/CSP, file and URL handling.
- SQLite event/journal integrity, migrations, import/export.
- WASM plugin host, capability enforcement, network broker (when implemented).
- Sync relay and E2EE protocol (when implemented).
- Supply chain and release artifacts.

Out of scope:

- Vulnerabilities in third-party dependencies without a LiveHub-specific impact.
- Issues requiring a fully compromised local account/OS.
- Social engineering, physical access, denial of service from a local admin.

## Current P0 security boundary

The P0 skeleton is **loopback-only**. It has no authentication and must not be
exposed to a network interface or the public internet. See the README for the
current boundary; P1 adds session auth and CSRF protection.

## Disclosure

We aim to:

1. Acknowledge within 3 business days.
2. Provide an initial assessment within 10 business days.
3. Ship a fix and advisory as soon as practical, with credit if desired.

Thank you for helping keep LiveHub users safe.
