# Spec: Show only the search bar until the user types
Intent: `intent.md` (accepted). Status: accepted.

## Requirements
1. R1. With an empty (or whitespace-only) query only the search bar is visible: no results, preview
   or footer. The bar sits at the same screen position whether collapsed or expanded.
2. R2. A non-empty query, including a bare prefix (`@c`, `@d`, `@f`, `@s`, `=`), shows results,
   preview and footer.
3. R3. In the collapsed state `Enter`, arrows and `Tab` do nothing. A hidden item must never launch.
4. R4. Losing focus hides the launcher and resets the query (search view). Settings stays on top
   (`alwaysOnTop` is already set) and is hidden only by `Alt+Space`.
5. R5. Clicking outside the visible launcher, inside the transparent window, hides it.
6. R6. The app starts hidden; `Alt+Space` shows it with the search bar focused.

## Design

### Empty query yields no results (`views/searchView.ts`)
- `searchApps("")` returns `[]`. This one change covers startup, reset and clearing, and gives R3,
  because keyboard handling already returns when `filteredApps` is empty.
- `getSearchView()` renders `#app` with class `collapsed`, without the "loading" placeholder visible.
- `renderSearchResultsAndPreview()` removes `collapsed` when the input is non-empty, so the panel
  opens together with its results and never shows a stale or "no results" frame first.
- The `input` listener adds `collapsed` and clears the list at once when the input becomes empty
  (no 35 ms debounce on closing).
- After `fetchAppsFromSystem()` resolves, search with the current input value instead of `""`.
- Usage ranking still applies to non-empty queries. The "most used first" default list goes away.

### Layout (`styles/main.css`, `styles/search.css`)
- `html, body`: transparent background (drop `rgba(0,0,0,0.2)`), `align-items: flex-start`.
- `#app.collapsed > .content-container, #app.collapsed > .footer { display: none }`.
- `#app-container:has(#app.collapsed)` and `#app.collapsed`: `height: auto`.
- Settings replaces `#app` without the class, so it stays full height.

### Window behaviour (`main.ts`)
- Remove `appWindow.show()` (R6; `tauri.conf.json` already has `visible: false`).
- On blur, when `currentView === "search"`: reset the search UI, then `hide()`.
  `resetSearchUI` must be exported from `searchView.ts`.
- On `mousedown` outside `#app-container`: same reset and hide (R5).

### Window shadow (`tauri.conf.json`)
- Add `"shadow": false`. The default (`true`) draws a 1px white border around an undecorated window
  on Windows, which would outline the whole 800x650 area around a lone search bar
  (Tauri config schema, `shadow`).

No Rust code, command, capability or config field changes.

## Tests (`src/tests/launcher.test.ts`)
This change replaces behaviour that existing tests assert: the default list on an empty query
(Esc restores the list, stale search after Esc, launched app moves to the top of the default list).
Update those to the new behaviour; frecency stays covered through non-empty queries.

New:
- Empty query: `collapsed`, no result items, `Enter` calls no `launch_app`.
- First character expands; clearing collapses.
- Bare `@c` expands and lists clipboard entries.
- Blur in search view calls `hide`; blur in settings does not.
- `mousedown` on `body` hides; inside the launcher does not.

`setup.ts` must capture the `onFocusChanged` handler so tests can fire blur.

## Concerns
1. **Settings does not hide on blur** (decided). Only `Alt+Space` hides it; this also keeps its
   three file dialogs safe.
2. **Reopening from Settings stays on Settings** (decided), so a half-edited form is not lost.
3. **Spurious blur on Windows.** WebView2 focus changes may report a blur right after `show()`.
   Tests cannot catch this; verify by hand with `npm run tauri dev`.
4. **Transparent area.** Clicking it hides the launcher but the click does not reach the window
   behind; a second click is needed. Accepted by keeping the window at 800x650.
5. **Bare `@d` / `@f`** show whatever the backend returns for an empty term today; unchanged.
6. **Discoverability.** Footer tips and the most-used list are no longer visible on open. The
   placeholder text is the only hint.

## Manual verification
Open with `Alt+Space` (bar only, no outline around the empty area), type, clear, click outside the
bar, click another app, open Settings and pick a background image.
