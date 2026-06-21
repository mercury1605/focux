# Focux AI coding guide

## Big picture
- Tauri 2 desktop launcher: Rust backend exposes commands to the TS frontend via `invoke`.
- Frontend entry is [../src/main.ts](../src/main.ts). It renders either search or settings view and wires global window focus + shortcut handling.
- Backend entry is [../src-tauri/src/lib.rs](../src-tauri/src/lib.rs). It registers all Tauri commands and the Alt+Space global shortcut.

## Core data flow (frontend ⇄ backend)
- TS calls Tauri commands via [../src/services/commands.ts](../src/services/commands.ts) (`invoke("fetch_apps")`, `search_folders_cmd`, `search_clipboard_cmd`, etc.).
- Rust command handlers live in [../src-tauri/src/commands/app_cmd.rs](../src-tauri/src/commands/app_cmd.rs) and delegate to `system/*` modules.
- Shared payload shape is `AppInfo` (Rust struct + TS interface). See [../src-tauri/src/system/apps.rs](../src-tauri/src/system/apps.rs) and [../src/services/commands.ts](../src/services/commands.ts).

## Search behavior & modes
- Search UI/logic is in [../src/views/searchView.ts](../src/views/searchView.ts) with Fuse.js for fuzzy app search.
- Prefix routing: `@d` → folder search, `@c` → clipboard search. See [../src/utils/constants.ts](../src/utils/constants.ts).
- Icons are initially partial; additional icons are fetched lazily via `get_app_icon_cmd` and cached in Rust. See [../src-tauri/src/system/icon.rs](../src-tauri/src/system/icon.rs).

## Settings & config storage
- Config is normalized and cached in TS; persisted to app data via Rust file I/O commands. See [../src/services/config.ts](../src/services/config.ts) and [../src-tauri/src/system/config_store.rs](../src-tauri/src/system/config_store.rs).
- Settings UI is generated in TS string templates and events are bound in [../src/views/settingsView.ts](../src/views/settingsView.ts).
- i18n strings live in [../src/services/i18n.ts](../src/services/i18n.ts) (English/Vietnamese). Use `t()` for labels.

## Backend system modules
- App discovery on Windows lives in [../src-tauri/src/system/apps.rs](../src-tauri/src/system/apps.rs); it scans Start Menu/Desktop and returns `AppInfo` with partial icons.
- Folder indexing/search is in [../src-tauri/src/system/folders.rs](../src-tauri/src/system/folders.rs); indexing depth/limit are set via `set_folder_index_options_cmd`.
- Clipboard history/search is in [../src-tauri/src/system/clipboard.rs](../src-tauri/src/system/clipboard.rs) (background polling + in-memory history).

## Developer workflows
- Dev: `npm install` then `npm run tauri dev` (Tauri app + Vite).
- Build: `npm run build` then `npm run tauri build`.

## Conventions & patterns
- UI is vanilla TS + template strings, no framework. Components render HTML into containers (see [../src/components/resultList.ts](../src/components/resultList.ts)).
- Styling uses CSS variables set at runtime (see [../src/main.ts](../src/main.ts) and [../src/styles](../src/styles)).
- Window behavior uses Tauri window API directly (`getCurrentWindow()` in TS and global shortcut in Rust).
