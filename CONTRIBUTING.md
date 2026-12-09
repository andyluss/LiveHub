# Contributing to LiveHub

Thanks for helping build a local-first, auditable information hub.

## Before you start

- Read [the architecture proposal](docs/00-LiveHub-总体方案.md) and the [ADRs](docs/adr/README.md).
- For a non-trivial change, open an issue or draft RFC first. Do not surprise-maintain large architectural changes in a PR.
- Security issues must not be filed publicly. See [SECURITY.md](SECURITY.md).

## Development setup

Requirements: Rust 1.85+, Node.js 20+, pnpm.

```bash
pnpm --dir apps/web install
pnpm --dir apps/web build

cargo test --workspace
cargo run -p lh-server --bin livehubd
```

Useful checks before opening a PR:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm --dir apps/web build
```

## Commit convention

Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<scope>): <summary>

<body>

<footer>
```

Common types: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `build`, `ci`, `chore`.
Scopes: `domain`, `ports`, `app`, `store`, `api`, `server`, `web`, `docs`, `ci`.

Examples:

```text
feat(api): add local session authentication
fix(store): keep item projection atomic with event append
docs(adr): record SQLite and search storage decision
```

Rules:

- One logical change per commit.
- Use imperative, lower-case summaries; no trailing period.
- Reference issues in the footer (`Closes #12`).
- Sign off every commit with `git commit -s` (DCO). By signing off you certify the
  [Developer Certificate of Origin 1.1](https://developercertificate.org/).

## Pull requests

- Keep PRs focused; split refactors from behavior changes.
- Describe the problem, the approach, and the verification performed.
- Add tests for behavior changes. Domain changes need pure-function tests;
  storage changes need a temporary-vault test.
- Update docs, ADRs, and `CHANGELOG.md` when behavior or contracts change.
- Do not commit secrets, local vaults, build artifacts, or generated `dist/`.

## Architecture rules

- `lh-domain` is pure: no clock, filesystem, network, database, or async runtime.
- Dependencies point inward: `server → api → app → ports → domain`.
- Adapters implement ports; they do not leak database types into the application.
- New architecture decisions go into `docs/adr/` as a new ADR (do not rewrite history).
- Public API/event schema changes need a versioning/migration note.

## Code style

- Rust: `cargo fmt`, `clippy -D warnings`, `thiserror` in libraries, `anyhow` in binaries.
- TypeScript: strict mode, no `any` at boundaries, generated/shared DTOs over duplication.
- Prefer small pure functions and explicit data over hidden global state.
- Comments explain *why*, not *what* the code already says.

## License

Core contributions are accepted under MPL-2.0. SDK/examples are planned as Apache-2.0.
By contributing you agree that your contribution is licensed under the applicable
project license and that you have the right to submit it.
