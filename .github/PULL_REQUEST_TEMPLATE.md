## What changed

<!-- One or two sentences. Link issues with "Closes #123". -->

## Rule impact assessment

<!-- Read rules/README.md first. If no rule is affected, say "无". -->

- [ ] I read `rules/README.md` and the affected layer(s).
- Affected rules:
  - <!-- e.g. R-ARCH-002, R-PROD-003；或“无” -->
- New or changed rule:
  - [ ] Yes — includes `rules/registry.yaml`, `rules/changelog.md`, and generated `rules/README.md`
  - [ ] No
- CI/review impact:
  - <!-- 新增/修改了哪些 CI 门或人工评审项？ -->
- Waiver needed:
  - [ ] No
  - [ ] Yes — linked `rules/waivers/W-....md`, with owner and expiry

## Why

<!-- The user problem or engineering risk this addresses. -->

## How

<!-- The approach, important tradeoffs, and alternatives considered. -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pnpm -r --if-present typecheck`
- [ ] `pnpm --filter livehub-web test`
- [ ] `pnpm --filter livehub-web build`
- [ ] `pnpm --filter livehub-web test:e2e`
- [ ] `pnpm rules:check`
- [ ] Manual/API/E2E check described below

<!-- Commands, screenshots, or response snippets. Remove secrets. -->

## Checklist

- [ ] One logical change; refactors split from behavior changes.
- [ ] Tests cover the behavior change.
- [ ] Docs/ADR/CHANGELOG updated if contracts or user behavior changed.
- [ ] No secrets, local vaults, `target/`, `dist/`, or `node_modules/`.
- [ ] Commits signed off (`git commit -s`).
