# Intent: Fix launcher bugs and add test coverage
Author: ThuyNguyen. Status: accepted.

## Problem
- Copying long clipboard text from `@c` yields only its first 4,000 characters.
- Copying a clipboard image fails silently (CSP); the stored data is only a thumbnail anyway.
- `Enter` in `@c` does nothing although the tips promise a copy.
- `Esc` is ignored with zero results, and in Settings.
- An imported config with invalid values is persisted and can break the UI on every launch.
- Search, file indexing, config storage and the whole frontend have no tests.

## Proposed outcome
- Copy restores the full original text or full-resolution image.
- `Enter` and `Ctrl+C` copy in `@c`; `Esc` hides the launcher, or leaves Settings.
- Invalid config values fall back to defaults.
- Each fix has a regression test; `npm test` runs Rust and frontend tests.

## Affected areas
`system/{apps,clipboard,config_store,files,folders}.rs`, `commands/app_cmd.rs`, `lib.rs`,
`services/{commands,config}.ts`, `views/searchView.ts`, `main.ts`, `package.json`.

## Constraints
No CSP or Tauri permission widening. Clipboard data stays in memory with bounded size.

## Out of scope
Index option race, startup resize permission, Vietnamese label, clipboard persistence, reset badge.

## Open questions
Coverage threshold in CI: decided 2026-12-05, none. Tests are written per behavior; a percentage
gate is easy to satisfy with empty tests and would need `@vitest/coverage-v8` and `cargo-llvm-cov`.
