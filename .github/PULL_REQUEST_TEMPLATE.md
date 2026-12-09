## What changed

<!-- One or two sentences. Link issues with "Closes #123". -->

## Why

<!-- The user problem or engineering risk this addresses. -->

## How

<!-- The approach, important tradeoffs, and alternatives considered. -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pnpm --dir apps/web build`
- [ ] Manual/API/E2E check described below

<!-- Commands, screenshots, or response snippets. Remove secrets. -->

## Checklist

- [ ] One logical change; refactors split from behavior changes.
- [ ] Tests cover the behavior change.
- [ ] Docs/ADR/CHANGELOG updated if contracts or user behavior changed.
- [ ] No secrets, local vaults, `target/`, `dist/`, or `node_modules/`.
- [ ] Commits signed off (`git commit -s`).
