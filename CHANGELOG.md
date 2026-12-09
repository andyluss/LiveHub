# Changelog

All notable changes to LiveHub are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Local session authentication: loopback-only bearer token + HttpOnly/SameSite cookie,
  CSRF custom-header check, token persisted with `0600` permissions.
- Item lifecycle: update, archive, trash, restore; lifecycle-aware list/search.
- React UI: edit, filter by active/archived/trash, lifecycle actions, auth bootstrap.
- Audit chain verification: `audit.verify` RPC + `GET /api/audit/verify`, with
  `prev_hash_mismatch` / `hash_mismatch` issues and head hash.
- Snapshot schema v2 with lifecycle; v1 snapshots remain importable.
- ADR-0007, P1/P1.1 task breakdowns, and UI screenshots.

### Changed

- JSON-RPC lifecycle methods and item payloads include `lifecycle`.
- `/rpc` and `/api/*` require authentication; `/health` remains public.

## [0.1.0] - 2026-12-09

### Added

- Rust workspace: domain / ports / app / SQLite adapter / API / server.
- Pure `decide/evolve` domain functions with validation and replay tests.
- SQLite append-only event journal, item projection, BLAKE3 hash chain.
- JSON-RPC: create/list/search/get, events, stats, export, import.
- React + TypeScript P0 web shell with create/search/activity/import/export/theme.
- Fast snapshot export and empty-vault restore with 409 on non-empty target.
- Architecture proposal v0.3, ADR-0001~0006, P0 task breakdown, UI screenshot.
- Repository standards: CI, contributing, security policy, changelog, editorconfig.
