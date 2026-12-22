# Intent: Show only the search bar until the user types
Author: ThuyNguyen. Status: accepted.

## Problem
Opening the launcher shows the search bar plus the full app list and preview pane. macOS Spotlight
shows only the bar and reveals results once the user types. Focux feels heavier than Spotlight on
every open, and users who just want to type a query see a list they did not ask for.

## Proposed outcome
- On open, only the search bar is visible. No results list, no preview pane.
- Results list and preview pane appear on the first typed character.
- Clearing the query back to empty hides the list again.
- A bare prefix (`@d`, `@c`, `@f`, `@s`, `=`) counts as typed: its list or hint shows at once.
- Clicking the transparent area around the launcher hides it.
- Settings stays on top and is hidden only by pressing the global shortcut again.
- Losing focus hides the launcher (search view), and the app no longer shows its window by itself at startup:
  restore the blur `hide()` and remove the temporary `appWindow.show()` in `src/main.ts`.
- Reopening the launcher always starts in the bar-only state, with an empty query.
- The window stays 800x650 and transparent. The list is hidden in the UI (CSS/DOM), not by resizing.

## Affected areas
- `src/views/searchView.ts`: empty-query rendering (`allApps`/`filteredApps` currently drive the list),
  reset on open.
- `src/main.ts`: window show/focus flow.
- CSS for the results and preview containers.
- `src/tests/`: empty query renders no list; first character renders it; clearing hides it.

## Constraints
- No new capability or permission. In particular no `core:window:allow-set-size`
  (consistent with `2026-12-03-startup-resize`).
- Keyboard-first: `Esc` and the global shortcut behave as today.
- Search mode prefixes (`@d`, `@c`, `@f`, `@s`, `=`, `!`) keep working.
- Frontend never calls `invoke()` directly (CLAUDE.md).

## Out of scope
- Resizing the window to fit content.
- Changing ranking (frecency) or search backends.
- New settings toggle to restore the old always-visible list.
- Animations or visual redesign beyond showing/hiding.

## Open questions
For the spec:
- Hiding on blur must not fire while a native dialog is open (for example picking a background
  image or font in Settings, or importing a config).
- Without the startup `show()`, the first launch shows nothing until the global shortcut is pressed.
