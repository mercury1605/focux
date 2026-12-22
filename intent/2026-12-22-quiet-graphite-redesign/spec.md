# Spec: Quiet Graphite redesign
Intent: `intent.md` (accepted). Mockup: `mockup.html`. Status: superseded by `2026-12-22-pocket-phone-redesign` after PR 1.

## Requirements
1. R1. One fixed look; no theme, text colour, background image or font settings.
2. R2. The panel is opaque; the window stays transparent, so only the search bar shows when empty.
3. R3. All text reaches 4.5:1 on every surface it can sit on.
4. R4. Each mode shows its own kanji beside the translated mode name.
5. R5. A pixel mascot appears in the no-results state and in an unavailable preview, nowhere else.
6. R6. Vietnamese renders fully in the pixel font. Paths, preview text, and the row and preview
   titles of clipboard entries do not use it.
7. R7. Fonts and art ship with the app. No network request, no added delay before first results.
8. R8. Behaviour and keyboard handling do not change.

## Design

### Tokens (`styles/variables.css`)
| Token | Value | Use |
|---|---|---|
| `--bg-color` | `#25262f` | panel ground |
| `--panel-color` | `#2a2c36` | list, preview, settings panel |
| `--field-color` | `#2e303b` | inputs, buttons, mode tag |
| `--panel-hover` | `#31333f` | hovered row, button and tab |
| `--highlight-selection-bg` | `#383b4a` | selected row, active tab |
| `--border-color`, `--line` | `#454857` | hairlines, window edge |
| `--text-color` | `#dddde6` | body |
| `--text-muted` | `#a3a6b8` | secondary text, paths, footer |
| `--accent` | `#9fb8d8` | focus ring, selected-row edge, caret |
| `--accent-line` | 45% `--accent`, mixed with transparent | focused and selected borders |
| `--accent-tint` | 16% `--accent`, mixed with transparent | primary button, pill, text selection |
| `--mode-color` | `#c7a9c9` | mode tag |
| `--highlight-title-color` | `#a8c7ae` | preview and settings titles |
| `--danger` | `#e4a8a8` | delete, errors, armed command |

`--accent-tint` and `--accent-line` now derive from `--accent`, not the title colour. `--path-color`
is removed (its users take `--text-muted`, shortcut keys included) and so is `--line-soft` (`--line`).

Lowest computed ratio: muted text on the selection, 4.60:1. Panels are separated by tint and 1px
hairline: no glow, gradient, blur or window shadow inside the panel. Every colour comes from a
token, including the hard-coded `rgba()` values now in `content.css` and `settings.css`.

### Type
- Pixel: VT323, bundled `woff2` in `src/assets/fonts/` (Latin and Vietnamese subsets). Search input,
  mode tag, row titles, preview and settings titles, footer. Clipboard row and preview titles use
  the reading font.
- Kanji: DotGothic16 subset holding only the glyphs below. VT323 has no kanji.
- Reading text: `"Segoe UI"`. Paths and preview content: `"Cascadia Mono", Consolas`.
- Pixel text is never below 18px.
- Both fonts are SIL OFL; ship the licence files.

### Mode tag
| Mode | apps | folders | files | clipboard | system | calc | settings title |
|---|---|---|---|---|---|---|---|
| Kanji | 起 | 箱 | 書 | 写 | 電 | 算 | 設 |

The kanji is decoration (`aria-hidden`); the translated name stays beside it. The table wins over
the `静` shown in the mockup. The apps mode name
changes from `NORMAL` / `THƯỜNG` to `APP` / `ỨNG DỤNG`.

### Layout
Unchanged: 800×650, search bar, list 40% and preview 60%, footer. Collapsed state keeps only the
search bar. `made by mercury` stays.

### Icons and mascot
- App icons from Windows stay as extracted.
- New original pixel SVGs (`utils/constants.ts`): folder, file, clipboard, calculator, system, app
  fallback. Today file, system and calculator share the app fallback.
- Mascot: an original pixel owl, static SVG, 64px, `alt=""`, shown above the existing message.

### Removing customisation
- `services/config.ts`: drop `appearance` and the background and font fields; delete `applyTheme`,
  `applyConfigToUI`, `saveBackgroundImageFile`, `saveAppFontFile`. `normalizeConfig` already ignores
  unknown keys, so old and imported configs still load.
- `views/settingsView.ts`: drop the Appearance tab, sliders, theme select and both file inputs.
  Advanced is the default tab; the tab strip has two columns.
- Rust: remove `save_background_image_asset_cmd`, `save_font_asset_cmd`, their helpers and tests,
  and the registrations in `lib.rs`. Files already uploaded stay on disk.
- `services/i18n.ts`: remove the keys that lose their last user.

### Docs
Replace `DESIGN.md` and `.impeccable/design.json` with the new system. Update `PRODUCT.md`
(personalisation is no longer a feature), `README.md` and `CLAUDE.md`.

## Tests
- `config.test.ts`: an old config with theme and background fields loads and saves without them.
- `launcher.test.ts`: kanji and name per mode; mascot present on no results and absent with results;
  Settings opens on Advanced.
- New `contrast.test.ts`: reads the tokens from `variables.css` and asserts 4.5:1 for each text
  token on each surface.
- Existing behaviour tests pass unchanged.
- `npm test`, since Rust changes.

## Order (one PR each)
1. Remove customisation (R1). The old default look remains.
2. Tokens, fonts, layout styling (R2, R3, R6, R7).
3. Kanji, icons, mascot (R4, R5).
4. Docs.

Then `launcher-refine` R3 to R5 (armed command, keyboard access, Vietnamese labels) in the new
style. Its R5 exception for the native file inputs lapses, since they are gone.

## Concerns
1. **Users lose settings on update** with no notice in the app. Recommended: release as `0.4.0` and
   say so in the release notes; do not release between PR 1 and PR 3.
2. **Pixel font readability** for long lists. Fallback if it tires: keep VT323 for headings and the
   mode tag only. Judge in the running app after PR 2.
3. **No custom font** also removes a workaround for anyone who needed a larger or clearer face.
4. **VT323 is narrow and small** for its point size, hence the 18px floor.

## Manual verification
In `npm run tauri dev`: every mode, no results, unavailable preview, settings, in both languages;
collapsed bar over a bright window; an old `config.json` with a background image.
