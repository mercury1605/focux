# Plan: Keep the folder and file index up to date

Source: `intent.md` and `spec.md` in this folder. Spec approved 2026-12-04.

## Files that change
1. `src-tauri/src/system/index.rs`: `scanned_at`, `begin_or_refresh`, `update`, `mark_stale`; tests.
2. `src-tauri/src/system/folders.rs`: max ages, `apply_changes`, `mark_stale`, existence filter; tests.
3. `src-tauri/src/system/files.rs`: same as folders; tests.
4. `src-tauri/src/system/watch.rs` (new): live roots, watcher, 1-second batching.
5. `src-tauri/src/system/mod.rs`: `pub mod watch;`.
6. `src-tauri/src/lib.rs`: call `system::watch::start_index_watcher()` in `setup`.
7. `src-tauri/Cargo.toml`, `Cargo.lock`: `notify = "9"` (changed from `notify-debouncer-mini`,
   see spec section 3).
8. `CLAUDE.md`: mention `watch` in the architecture list.

## Order of work
1. Commit `spec.md` and this plan.
2. `index.rs` with tests (TDD: tests for refresh, stale, update first).
3. `folders.rs`: switch to `begin_or_refresh`, add `apply_changes`, existence filter, tests.
4. `files.rs`: same, mirroring `folders.rs`.
5. Dependency, `watch.rs`, `mod.rs`, `lib.rs`.
6. `CLAUDE.md`.
7. `npm run check`; `npm test` from a VS Developer shell if available, else say so.
8. Manual check with `npm run tauri dev` per spec Proof, or state it was not done.
9. PR `feat/live-index` into `develop`.

## Risks
- Rust tests need the MSVC linker; if unavailable locally, CI is the first run.
- Spec concerns 1-6 apply unchanged.

## Proof
See spec.md "Proof".
