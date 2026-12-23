# AGENTS.md

Guidance for AI coding agents working in this repository. This is the single source: `CLAUDE.md` imports it and
`.github/copilot-instructions.md` points to it.

Related: `PRODUCT.md` (users, principles, constraints), `DESIGN.md` (visual system; read it before UI changes), `REVIEW.md` (PR review rules).

## Commands

```bash
# Development (starts Vite dev server + Tauri window)
npm run tauri dev

# Production build
npm run tauri build

# Fast check: tsc + cargo check (no linking needed)
npm run check

# Full: check + frontend tests (Vitest, `npm run test:ui`) + Rust unit tests (needs the MSVC build tools)
npm test

# E2E smoke test against the real app (also the `e2e` CI job; needs `cargo install tauri-driver --version 2.2.0 --locked`; run from a non-elevated shell)
npm run test:e2e
```

Rust unit tests live in `#[cfg(test)]` modules next to the code. Frontend tests live in `src/tests/`; only the Tauri API is mocked.

## Verifying your work

- Run `npm run check` before reporting any task done, and paste the result. It must exit 0.
- Run `npm test` when Rust logic changed; if the linker is unavailable, say so — CI runs it on `windows-latest`.
- UI change: launch with `npm run tauri dev` and confirm the behavior, or state it was not checked.
- If a test fails, fix the code, not the test.

## Workflow

Non-trivial changes follow `intent/README.md`: `intent.md` → `spec.md` → `plan.md` → code → PR into `develop`.

Never edit `src-tauri/gen/`, `src-tauri/target/` or `dist/` (generated), or `.env*` files (secrets; `.env.example` is fine).

## Architecture

Focux is a keyboard-first desktop launcher for Windows, built with **Tauri 2** and vanilla TypeScript (no UI framework). It has two layers:

### Rust backend (`src-tauri/src/`)

- `lib.rs` — entry point; registers all Tauri commands and sets up the `Alt+Space` global shortcut and autostart plugin.
- `commands/app_cmd.rs` — thin wrapper layer. Most `#[tauri::command]` functions here delegate directly to a `system/` module; launching an app and launch-with-Windows are inline. Adding a new command requires registering it in both this file and `lib.rs`'s `invoke_handler!`.
- `system/` — nine domain modules, plus `index` (shared background-scan state used by `folders` and `files`) and `watch` (file watcher that keeps the fast folder/file indexes current for key user folders; other roots refresh by age on search):
  - `apps` — enumerates Start Menu and Desktop entries
  - `folders` — background-indexed folder search with configurable depth/limit
  - `files` — two-tier background file indexing (fast: user dirs at limited depth; full: all drives, triggered by `!` prefix in query)
  - `clipboard` — polls the system clipboard and keeps its own in-memory history (100 entries; content marked sensitive is skipped)
  - `icon` — extracts `.exe`/`.lnk` icons as base64, with in-memory cache
  - `config_store` — reads/writes `config.json` under the Tauri app data directory (`com.nguyen.focux`)
  - `power` — runs the `>` system commands (fixed list of ids)
  - `tray` — the notification area icon with Open, Exit and, when an update is ready, Restart to update; also `show_main_window`
  - `updates` — finds and downloads a new version from GitHub Releases and starts its installer; does nothing in debug builds

### TypeScript frontend (`src/`)

- `main.ts` — bootstraps the app: sets CSS variables, renders the search view first so the window is never blank, then initializes config and applies folder index options. Acts as a simple two-state router (`search` | `settings`).
- `views/searchView.ts` — the main view. Holds all search state (`allApps`, `filteredApps`, `selectedIndex`). Dispatches by query prefix (backend, or frontend-only for `=` and `>` listing); icon and file-preview hydration happen lazily after render.
- `views/settingsView.ts` — settings UI with three tabs (Advanced, Shortcut, Release notes). There is no Save button: every control applies on change through `save` and `applyConfig`.
- `services/commands.ts` — typed wrappers around `invoke()` calls. The `AppInfo` interface here mirrors the Rust `AppInfo` struct exactly.
- `services/config.ts` — in-memory config persisted to `config.json` in the app data directory, with a localStorage copy as fallback. The look is fixed: there are no theme, colour, background or font settings.
- `services/i18n.ts` — simple key-value i18n for English and Vietnamese.
- `services/systemCommands.ts` — the `>` command list and which ones need a confirming Enter.
- `services/updates.ts` — when to check for updates and what to say about them.
- `services/usage.ts` — app launch history (localStorage) used to rank apps.
- `releaseNotes/` — `en.md` and `vi.md`, the notes of the current version only. Rewrite both when bumping the version: a test compares their title with `package.json`, and `release.yml` uses `en.md` as the GitHub release text.
- `../src-tauri/tauri.release.conf.json` — extra settings for `release.yml` only: signing needs a key that is not in the repository.
- `components/` — search input wiring and result list rendering.
- `utils/constants.ts` — search mode prefixes (`@d` folders, `@c` clipboard, `@f` files, `>` system, `=` calculator), layout constants.
- `utils/pixelArt.ts` — the original pixel icons, arrows and mascot as text grids, turned into SVG data URIs.
- `utils/calc.ts` — expression parser for `=` mode (no `eval`).

### Data flow

```
User types query
  → searchView.ts detects prefix
  → calls commands.ts invoke wrapper
  → Rust system module returns Vec<AppInfo>; file and folder search return SearchResults (items + scanning)
  → renderResultsList() + renderPreviewPane()
  → icon/preview hydration patches the DOM asynchronously
```

Search results use the `AppInfo` shape; file previews use `FilePreview`, mirrored the same way. When adding fields to `AppInfo`, update the Rust struct, the `#[serde]` annotations, and the TS `AppInfo` interface in `commands.ts` together.

## Key conventions

- New Rust commands: implement in `system/`, expose via `commands/app_cmd.rs`, register in `lib.rs` `invoke_handler!`.
- New `invoke()` calls go in `src/services/commands.ts`, not in views or components.
- User config lives under the Tauri app data directory, not the project directory. Use `AppHandle` and `app.path()` to resolve paths.
- Language is stored in config; always pass `getCurrentLanguage()` to `t()` calls rather than caching the language at module load time.
- Every user-facing string exists in both English and Vietnamese (`src/services/i18n.ts`).
