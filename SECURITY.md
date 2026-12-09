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

## Current P1.1 security boundary

The P1.1 slice is **loopback-only** and uses local session authentication:

- bearer token in `vault/session-token` (`0600`) for CLI/scripts;
- HttpOnly/SameSite=Strict cookie for the web UI;
- custom `X-LiveHub-Request` header for cookie-authenticated mutations;
- constant-time token comparison; token is not logged.

There is **no TLS, OIDC, multi-user ACL, rate limiting, or CSP yet**. Do not
expose the daemon to a network interface or the public internet. A local
same-user process can still read the token file; that is the local trust boundary.

`audit.verify` recomputes the local hash chain and reports internal consistency.
It is **not** an authenticity proof: an attacker with database write access can
rewrite the whole chain. Anchor the reported head hash externally for stronger
tamper evidence.

## Disclosure

We aim to:

1. Acknowledge within 3 business days.
2. Provide an initial assessment within 10 business days.
3. Ship a fix and advisory as soon as practical, with credit if desired.

Thank you for helping keep LiveHub users safe.
