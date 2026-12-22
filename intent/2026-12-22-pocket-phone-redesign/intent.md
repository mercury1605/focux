# Intent: Pocket Phone redesign
Author: ThuyNguyen. Status: accepted.

Replaces the look in `2026-12-22-quiet-graphite-redesign`. PR 1 of that work (customisation removed) is
merged and stays.

## Problem
Quiet Graphite was planned but is no longer the look the owner wants. The app still wears the old dark
glass and phosphor green.

## Proposed outcome
- Focux feels like a cute gadget from 2001: playful minimalism, Y2K nostalgia, Newtro, 90s and 2000s
  pop culture. NewJeans' visual world is the mood reference.
- One fixed, light look: icy blue to white to butter yellow, cobalt for selection, pixel font and icons.
- The preview reads like an incoming call; a clipboard entry reads like a text message.
- Approved mockup: `mockup.html` in this folder (open it in a browser, it is interactive).

## Affected areas
`styles/`, `views/`, `components/resultList.ts`, `services/i18n.ts`, `utils/constants.ts`, bundled font,
`tauri.conf.json` (font licence), `src/tests/`, `DESIGN.md`, `.impeccable/design.json`.

## Constraints
- Mood, not merchandise: no NewJeans name, logo, bunny or photos in the app. All art is original.
- Same structure and keyboard flow: one input, list on the left, preview on the right.
- Nothing delays showing the window or results.
- Paths, file contents and clipboard text stay in a readable font. Text reaches 4.5:1.
- English and Vietnamese are both complete.

## Out of scope
- A dark variant, theme settings, sounds.
- Launcher behaviour (`launcher-refine`), new search modes, new shortcuts.

## Open questions
None.
