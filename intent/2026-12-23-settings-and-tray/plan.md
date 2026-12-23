# Plan: settings, tray icon and `>` commands
Intent: `intent.md`. No separate spec: the design is the list below. One branch, one PR into
`develop`, with items that touch the same files sharing a commit. Tests are written first.

## Work
1. **`>` replaces `@s`.** `SYSTEM_SEARCH_PREFIX = ">"` in `constants.ts`; footer hint `[>]` in both languages;
   existing `@s` tests, comments, `README.md`, `AGENTS.md` and `PRODUCT.md` follow. The space stays optional.
   `@s` becomes ordinary app-search text.

2. **Settings apply on change.** `settingsView.ts`:
   - One `applyConfig(config)`: save, index options, launch with Windows. Used by every control, by import and by
     reset, so an imported file also takes effect at once (today it needs Save).
   - Number fields apply on `change` (Enter or leaving the field), not per key, because a new limit starts a new
     scan. The field then shows the value after limits are applied.
   - `Esc` leaves the focused field first, so a number still being typed is not lost.
   - The launch checkbox shows what Windows accepted. No toast on success; "Could not save" when saving fails.
   - "Save config" and its strings are removed.

3. **Reset config to default.** In the place of Save, as a secondary button. The first press changes the label to
   "Press again to reset" for 3 seconds, as the system commands do; a held Enter does not confirm. It resets
   every setting, so the language returns to English and launch with Windows turns off. Clipboard history and app
   ranking are not settings and are kept.

4. **Export dialog.** `tauri-plugin-dialog`, called from Rust only (no new webview permission). New command
   `export_config_cmd(json) -> bool`, false when cancelled:
   - `async`, because the blocking dialog must not run on the main thread.
   - The main window is its parent; otherwise the always-on-top window would cover it.
   - Suggested name `focux.config.json`, filter JSON. Toast "Config exported" or "Could not export".
   - A file that cannot be imported gives "Could not import" instead of nothing. JSON without any part of a Focux
     config is refused too: it would reset every setting.
   - "Import config" becomes a real button: as a label it could not be reached with the keyboard.

5. **Tray icon.** Tauri feature `tray-icon`, new `system/tray.rs`:
   - The app icon with tooltip "Focux"; left-click shows and focuses the window; right-click opens the menu with
     Open and Exit (`app.exit(0)`).
   - One `show_main_window` in `tray.rs`, shared by the shortcut, the tray and item 6.
   - A minimized window is restored. Windows reports short focus losses while that happens, so `main.ts` asks
     whether the focus is really gone before it hides the launcher.
   - Built in Rust, so Exit works even if the page fails to load. The texts live in `i18n.ts` like all others and
     are sent with `set_tray_labels_cmd` at startup and when the language changes.

6. **One running copy.** `tauri-plugin-single-instance`, registered first; a second start shows the running
   window. Release builds only: `tauri dev` has the same identifier as the installed app and would otherwise
   close at once while that is running.

7. **Release notes tab.** `src/releaseNotes/en.md` and `vi.md` hold the current version only, starting with
   `# Focux X.Y.Z`. This change fills them with the 0.4.0 notes and a Vietnamese translation.
   - Third tab, "Release notes" / "Có gì mới", scrollable by keyboard.
   - A small renderer for headings, bullets, bold and code, on top of `escapeHtml`. No Markdown dependency.
   - `release.yml` uses `en.md` without its title as the release body, instead of generated notes.
   - A test fails if either title differs from the version in `package.json`, so a release cannot ship old notes.

8. **Docs.** `README.md`, `AGENTS.md`, `PRODUCT.md`, `DESIGN.md` (three tabs, reset button, note styles).

New dependencies: `tauri-plugin-dialog`, `tauri-plugin-single-instance` (both official Tauri plugins).

## Risks
- The `release.yml` change only runs for real at the next tag. The body step is run locally before that, and the
  release stays a draft, so wrong notes can be corrected before publishing.
- Closing the process from the tray must not leave a dead icon behind. Checked in the real app.
- `Cargo.lock` changes, so the first CI run builds without a cache (about 14 minutes).

## Proof
- UI tests: `>` with and without a space; `@s` no longer lists commands; each control saves and applies; a number
  survives `Esc`; reset needs two presses, expires, and ignores a held Enter; import applies; failed save, export
  and import say so; cancelled export stays silent; tray texts follow the language; notes render, are escaped and
  match the version.
- No Rust test for the export: apart from the dialog it is one `fs::write`. Checked by hand.
- `npm run check`, `npm test`, `npm run test:e2e`, the `verifier` agent.
- By hand in a release build: Save dialog above the window, tray clicks and Exit, second start, launch with
  Windows, keyboard-only pass through Settings.
