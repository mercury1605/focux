# Intent: Quiet Graphite redesign
Author: ThuyNguyen. Status: superseded by `2026-12-22-pocket-phone-redesign` after PR 1.

## Problem
The current look (dark glass, phosphor green) has no character the owner wants. The launcher should
feel Japanese, manga and pixel-art, with soft, smooth colour.

## Proposed outcome
- One fixed look: soft graphite ground, pastel blue, mauve and sage used for state, hairline seams.
  Chosen mockup: `mockup.html` in this folder.
- Light Japanese and pixel touches: pixel font for headings and the mode tag, one kanji per mode,
  pixel icons.
- A small original pixel mascot, only in empty states and errors.
- Same layout habits: one input, list on the left, preview on the right.
- Settings loses the Appearance tab; Advanced and Shortcut remain.

## Affected areas
`styles/`, `views/`, `components/resultList.ts`, `services/config.ts`, `services/i18n.ts`,
`utils/constants.ts` (icons), `utils/html.ts` (toast icon), bundled font and image assets,
`commands/app_cmd.rs`, `system/config_store.rs` and `lib.rs` (asset commands), `config.test.ts`,
`i18n.test.ts`, `DESIGN.md`, `.impeccable/design.json`, `PRODUCT.md`, `README.md`, `CLAUDE.md`.

## Constraints
- The launcher panel is opaque. The window itself stays transparent, so that only the search bar
  shows while nothing is typed.
- The saved background image and font data in `config.json` are dropped on the next save. The
  uploaded files stay on disk.
- Nothing delays showing the window or results; no decorative animation.
- File paths and clipboard contents, including `@c` row titles, stay in a readable font, not pixel.
- Pixel font must cover Vietnamese (VT323, Tiny5 or Handjet) and be bundled, since the CSP blocks
  remote fonts.
- Text reaches 4.5:1.
- Not childish or cutesy. All art original.

## Out of scope
- Launcher behaviour (the `launcher-refine` intent, shipped first).
- Settings save model, new shortcuts, new search modes.

## Removed for users
Themes (default, sky, aurora), text colour and opacity, custom background image with blur and
opacity, custom app font. Saved values are ignored after the update. `PRODUCT.md` lists these as
features to preserve and must be updated.

## Open questions
None.
