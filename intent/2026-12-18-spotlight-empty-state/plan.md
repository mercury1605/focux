# Plan: Spotlight-style empty state

## Context
Opening Focux shows the full app list and preview. Target behaviour (accepted
`intent/2026-12-18-spotlight-empty-state/{intent,spec}.md`): only the search bar until the user types;
hide on focus loss or outside click in the search view; Settings hides only via `Alt+Space`.
Branch: `feat/spotlight-empty-state` (from `develop`).

## Order of work
1. Save this plan as `intent/2026-12-18-spotlight-empty-state/plan.md`; commit `docs(plan): ...`.
2. Tests first (`src/tests/setup.ts`, `src/tests/launcher.test.ts`), see them fail.
3. Code (below), tests pass.
4. Verify, then commit `feat(search): show only the search bar until typing`. No push or PR unless asked.

## Code changes
**`src/views/searchView.ts`**
- `searchApps`: `if (!q) return [];` (so hidden items cannot be launched; key handler already returns on 0 results).
- `renderSearchResultsAndPreview`: one line,
  `#app.classList.toggle("collapsed", !searchInput.value.trim())`.
- `getSearchView`: `<div id="app" class="collapsed">`.
- `input` listener: if the value is empty, set `filteredApps = []`, `selectedIndex = 0` and render at once.
- `resetSearchUI`: module-level `export let resetSearchUI: () => void = () => {}`, assigned in
  `initSearchLogic` **before** `await fetchAppsFromSystem()`.
- After the fetch, use `await searchWithPrefix(searchInput.value.trim())` and
  `updateSearchModeUI(searchInput.value)`, so text typed during load is honoured.

**`src/main.ts`**
- Delete `appWindow.show()`.
- Add `dismiss()`: only when `currentView === "search"`, call `resetSearchUI()` then `appWindow.hide()`.
- Call it from `onFocusChanged` (not focused; replaces the commented-out code) and from a `document`
  `mousedown` whose target has no `closest("#app-container")`.

**`src/styles/main.css`**
- `html, body`: `background: transparent`, `align-items: flex-start`.
- `#app-container:has(#app.collapsed)`, `#app.collapsed` → `height: auto`.
- `#app.collapsed > .content-container`, `#app.collapsed > .footer` → `display: none`.

**`src-tauri/tauri.conf.json`**: add `"shadow": false` to the window.

## Tests
- `setup.ts`: export a shared `onFocusChanged = vi.fn()`; the test captures the handler once after import.
- Update tests that relied on the default list:
  - Esc (zero results, running search, not-yet-started search): expect `[]` and `collapsed`.
  - Esc with results, arrows/Tab, Enter launches: `type("a")` first (matches all three apps).
  - "launched app moves to the top of the default list": delete; the short-query ranking test covers it.
- New: empty query is collapsed and `Enter` launches nothing; typing expands and clearing collapses;
  bare `@c` expands; blur hides in search but not in settings; `mousedown` on `body` hides, inside does not.

## Risks
- WebView2 may report a blur right after `show()`, hiding the launcher at once. Only manual testing
  catches this. If it happens, stop and discuss the fix.
- CSS behaviour (layout, `:has`, shadow) is not covered by jsdom.

## Verification
- `npm run check` (exit 0, paste output) and `npm run test:ui`.
- `npm run tauri dev`: starts hidden; `Alt+Space` shows the bar only with no outline around the empty
  area; type and clear; click below the bar; click another app; reopen is empty; Settings stays open
  when clicking elsewhere, file picker works, `Alt+Space` hides it.
- Rust untouched, so no Rust unit tests needed.
