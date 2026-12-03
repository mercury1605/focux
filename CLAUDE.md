# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Development (starts Vite dev server + Tauri window)
npm run tauri dev

# Production build
npm run build && npm run tauri build

# Fast check: tsc + cargo check (no linking needed)
npm run check

# Full: check + frontend tests (Vitest, `npm run test:ui`) + Rust unit tests (needs MSVC linker; run from a VS Developer shell, not Git Bash)
npm test
```

Rust unit tests live in `#[cfg(test)]` modules next to the code. Frontend tests live in `src/tests/`; only the Tauri API is mocked.

## Verifying your work

- Run `npm run check` before reporting any task done, and paste the result. It must exit 0.
- Run `npm test` when Rust logic changed; if the linker is unavailable, say so — CI runs it on `windows-latest`.
- UI change: launch with `npm run tauri dev` and confirm the behavior, or state it was not checked.
- If a test fails, fix the code, not the test.

## Workflow

Non-trivial changes follow `intent/README.md`: `intent.md` → `spec.md` → `plan.md` (plan mode) → code → PR.
PR review rules: `REVIEW.md`. A hook (`.claude/hooks/protect-paths.mjs`) blocks edits to `src-tauri/gen/`, `target/`, `dist/`, `.env*`.

## Architecture

Focux is a keyboard-first desktop launcher built with **Tauri 2**. It has two layers:

### Rust backend (`src-tauri/src/`)

- `lib.rs` — entry point; registers all Tauri commands and sets up the `Alt+Space` global shortcut and autostart plugin.
- `commands/app_cmd.rs` — thin wrapper layer. Each `#[tauri::command]` function here delegates directly to a `system/` module. Adding a new command requires registering it in both this file and `lib.rs`'s `invoke_handler!`.
- `system/` — six domain modules, plus `index` (shared background-scan state used by `folders` and `files`) and `watch` (file watcher that keeps the fast folder/file indexes current for key user folders; other roots refresh by age on search):
  - `apps` — enumerates installed Windows apps (Start Menu, Desktop, `.lnk` resolution)
  - `folders` — background-indexed folder search with configurable depth/limit
  - `files` — two-tier background file indexing (fast: user dirs at limited depth; full: all drives, triggered by `!` prefix in query)
  - `clipboard` — reads Windows clipboard history
  - `icon` — extracts `.exe`/`.lnk` icons as base64, with in-memory cache
  - `config_store` — reads/writes `config.json` and user assets (background images, fonts) under the Tauri app data directory (`com.nguyen.focux`)

### TypeScript frontend (`src/`)

- `main.ts` — bootstraps the app: sets CSS variables, initializes config, applies folder index options, then renders the first view. Acts as a simple two-state router (`search` | `settings`).
- `views/searchView.ts` — the main view. Holds all search state (`allApps`, `filteredApps`, `selectedIndex`). Dispatches to the correct backend based on query prefix; icon and file-preview hydration happen lazily after render.
- `views/settingsView.ts` — settings UI with three tabs (Appearance, Advanced, Shortcut).
- `services/commands.ts` — typed wrappers around every `invoke()` call. This is the only place that calls Tauri commands. The `AppInfo` interface here mirrors the Rust `AppInfo` struct exactly.
- `services/config.ts` — in-memory config with localStorage persistence; `applyConfigToUI` applies theme/font/etc. to the DOM.
- `services/i18n.ts` — simple key-value i18n for English and Vietnamese.
- `utils/constants.ts` — search mode prefixes (`@d` folders, `@c` clipboard, `@f` files), layout constants, and SVG icon data URIs.

### Data flow

```
User types query
  → searchView.ts detects prefix
  → calls commands.ts invoke wrapper
  → Rust system module returns Vec<AppInfo>
  → renderResultsList() + renderPreviewPane()
  → icon/preview hydration patches the DOM asynchronously
```

All Rust ↔ TS data exchange uses the `AppInfo` shape. When adding fields, update the Rust struct, the `#[serde]` annotations, and the TS `AppInfo` interface in `commands.ts` together.

## Key conventions

- New Rust commands: implement in `system/`, expose via `commands/app_cmd.rs`, register in `lib.rs` `invoke_handler!`.
- The frontend never calls `invoke()` directly — all Tauri calls go through `src/services/commands.ts`.
- User config and uploaded assets live under the Tauri app data directory, not the project directory. Use `AppHandle` to resolve paths via `tauri_plugin_fs` or `app.path()`.
- Language is stored in config; always pass `getCurrentLanguage()` to `t()` calls rather than caching the language at module load time.
