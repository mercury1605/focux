# Look and font: implementation plan (redesign PR 1 of 4)

Status: accepted.

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the launcher and Settings take the Pocket Phone palette, pixel frame and VT323 font.

**Architecture:** mostly CSS. `variables.css` holds every colour value. New `frame.css` draws the pixel frame
for all framed elements from one rule. One class, `reading`, keeps clipboard titles out of the pixel font.

**Spec:** `intent/2026-12-22-pocket-phone-redesign/spec.md`, R1, R2, R3, R7, R8; "Tokens", "Pixel frame",
"Type", "Search bar and rows", "Settings". Compare with `mockup.html`.
**Branch:** `feat/pocket-phone-look`, from `develop` once the docs branch is merged.

## Constraints
- Colours exactly as in the spec's token table. Text reaches 4.5:1. No colour values outside `variables.css`.
- No `border-radius`, blur or soft shadow anywhere.
- Fonts ship with the app; no network request, no new npm dependency.
- No behaviour or keyboard change. Existing tests pass unchanged.
- Every changed string exists in `en` and `vi`.
- Not in this PR: new icons, the icon in the mode tag, keycaps, mascot (PR 2); caller screen, speech bubble,
  centred preview (PR 3); `DESIGN.md` (PR 4); armed row (`launcher-refine`). The preview keeps its present
  layout and only changes colours and font.
- Commits: Conventional Commits, no attribution trailers. Do not stage `src-tauri/Cargo.toml`.

## Decisions (confirmed)
1. **Settings loses its subtitle** ("Configure indexing and shortcuts"), as in the approved mockup.
2. **One extra token, `--window-top`** (`#c3dfff`), the gradient's first colour. The collapsed search bar uses it
   flat; the full gradient squeezed into 56px would show yellow.
3. **Vietnamese tips change now, not in PR 2:** `điều hướng` becomes `chọn`, or the longest tip is cut off as
   soon as the footer uses the pixel font.

## Checked while planning
- `@fontsource/vt323` 5.3.1 (OFL-1.1): Latin 18 KB, Vietnamese 8 KB. They cover every Vietnamese letter and all
  of `i18n.ts` except `↑` and `↓`, which fall back to Segoe UI until PR 2 draws them.
- VT323 is 0.4em wide per character. At 18px the longest tips are 641px (apps), 648px (system, English) and
  641px (system, Vietnamese, after decision 3). About 669px is free beside the credit.
- `--accent` as text on `--window-top` is 4.22:1: never use it for text there.
- Vitest returns an empty string for `*.css?raw`, so the token test reads files with `node:fs`.

## Review focus
- Clipboard titles stay in the reading font in the list and the preview (test in Task 2).
- Names with characters VT323 lacks (Japanese, Cyrillic) fall back to Segoe UI without clipping (manual).
- Longest footer tips show in full in both languages (manual).
- Collapsed bar over a dark and a bright window: opaque, clean corners (manual).
- Blue app icons stay visible on the selected row (manual, VS Code).

---

### Task 1: Palette and pixel frame

**Files:** create `src/styles/frame.css`, `src/tests/contrast.test.ts`; modify `src/styles/*.css`,
`src/main.ts` (import), `src/utils/constants.ts`, `src/views/searchView.ts`, `src/views/settingsView.ts`,
`src/services/i18n.ts`.

**Produces:** the spec's tokens and `--window-top`. An element joins the frame by being listed in `frame.css` and
may set `--frame` to change its colour. Removed: `--bg-color`, `--highlight-title-color`,
`--highlight-selection-bg`, `--path-color`, `--line-soft`, `--accent-tint`, `--accent-line`, all radius tokens.

- [ ] **Step 1: Failing tests** in `contrast.test.ts`; read the CSS with `readFileSync`, compute the WCAG ratio.
  - "text reaches 4.5:1 on its surfaces", as a table:

    | Text | Surfaces |
    |---|---|
    | `--text-color` | `--panel-color`, `--panel-hover`, `--mode-color`, every `--window-bg` stop |
    | `--text-muted` | `--panel-color`, `--panel-hover`, every `--window-bg` stop |
    | `--on-accent` | `--accent`, `--danger` |
    | `--danger` | `--danger-bg`, `--panel-color` |

    A missing token fails the test.
  - "colours live only in variables.css": no other file in `src/styles` matches
    `/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i`.
- [ ] **Step 2:** `npm run test:ui`. Expected: both FAIL.
- [ ] **Step 3: Tokens and frame.** `variables.css` as in the spec; `--window-bg` starts with
  `var(--window-top)`. `frame.css`:

```css
/* One rule, because a var() inside a :root token would not see each element's own --frame. */
#search-bar, .mode-badge, .results-list, .preview-pane, .result-item.active, .preview-box,
.clipboard-delete-btn, .app-toast, .settings-panel, .settings-tab, .settings-action-btn,
.settings-row select, .settings-row input[type="number"], .shortcut-key {
  border: 0;
  box-shadow: 0 -2px 0 var(--frame, var(--line)), 0 2px 0 var(--frame, var(--line)),
    -2px 0 0 var(--frame, var(--line)), 2px 0 0 var(--frame, var(--line));
}
```

  Import it in `main.ts` after the other styles. Framed elements that touch a clipping parent or each
  other need a 2px margin.
- [ ] **Step 4: Surfaces**

  | Element | Background | Text | `--frame` |
  |---|---|---|---|
  | `#app`; `#app.collapsed` | `--window-bg`; `--window-top` | `--text-color` | own 3px edge, `--border-color` |
  | `#search-bar` | `--panel-color` | `--text-color` | `--line`; `--accent` on focus |
  | `.mode-badge` | `--mode-color` | `--text-color` | `--text-color` |
  | list, preview, settings panel | `--panel-color` | | default |
  | `.result-item:hover` | `--panel-hover` | | none |
  | `.result-item.active`, its kind and path | `--accent` | `--on-accent` | `--accent` |
  | `.preview-box`, settings inputs | `--panel-hover` | `--text-color` | default |
  | buttons, tabs, `.shortcut-key` | `--panel-color`; hover `--panel-hover` | `--text-color` | `--border-color` |
  | primary button, active tab (hover too) | `--accent` | `--on-accent` | `--accent` |
  | delete button, error toast | `--danger-bg` | `--danger` | `--danger` |
  | toast | `--panel-color` | `--text-color` | `--accent` |

  - `#app-container` loses its border, radius and padding. `#app` gets a 3px margin and is sized to fit inside it.
  - Selected `.result-icon`: `--panel-color` background with a 2px outline of the same colour. Rows must not shift.
  - Kind pill becomes plain `--text-muted` text. Titles take `--text-color`. Footer is transparent, with no top
    border; the credit loses its `opacity`.
  - `::selection`: `--mode-color` behind `--text-color`. Caret, checkbox and `:focus-visible` outline:
    `--accent`. Scrollbar thumb: `--border-color`. `color-scheme` on selects: `light`. Delete the two
    `outline: none` focus rules in `settings.css`.
- [ ] **Step 5: Search bar.** `SEARCH_BAR_HEIGHT` is 56, the input 36px high. Move `#mode-badge` out of
  `.search-input-wrapper` to follow it in `.search-container`, as a 36px block; drop its absolute positioning
  and the input's extra right padding.
- [ ] **Step 6: Strings.** `search.mode.apps`: `APP` / `ỨNG DỤNG`. Remove `settings.subtitle`: markup, CSS,
  type and both languages.
- [ ] **Step 7:** `npm run test:ui` passes, and this finds nothing:
  `grep -rnE "highlight-|path-color|line-soft|accent-(tint|line)|border-radius|--bg-color" src`
- [ ] **Step 8:** commit `feat(ui): use the pocket phone palette and pixel frame`.

### Task 2: Pixel font

**Files:** create `src/styles/fonts.css`, `src/assets/fonts/vt323-latin.woff2`,
`src/assets/fonts/vt323-vietnamese.woff2`, `src/assets/fonts/OFL-VT323.txt`; modify `src/styles/*.css`,
`src/components/resultList.ts`, `src/views/searchView.ts`, `src/services/i18n.ts`,
`src-tauri/tauri.conf.json`, `src/tests/launcher.test.ts`.

**Produces:** `--font-pixel: "VT323", "Segoe UI", sans-serif`; `--font-mono: "Cascadia Mono", Consolas,
monospace`; class `reading` on clipboard titles.

- [ ] **Step 1: Failing test** in `launcher.test.ts`

```ts
test("clipboard titles use the reading font, app titles do not", async () => {
  await type("@c");
  expect(document.querySelector(".result-title")?.classList.contains("reading")).toBe(true);
  expect(document.querySelector(".preview-title")?.classList.contains("reading")).toBe(true);
  await type("a");
  expect(document.querySelector(".result-title.reading, .preview-title.reading")).toBeNull();
});
```

- [ ] **Step 2:** `npm run test:ui`. Expected: this test FAILS.
- [ ] **Step 3: Font files.** Outside the repo, `npm pack @fontsource/vt323@5.3.1`; copy the `latin` and
  `vietnamese` 400 `woff2` files and `LICENSE` to the names above.
  - `fonts.css`: one `@font-face` per file, `unicode-range` from the package's `400.css`, `font-display: swap`.
    Import it at the top of `main.css`.
  - `tauri.conf.json`, under `bundle`:
    `"resources": { "../src/assets/fonts/OFL-VT323.txt": "licenses/OFL-VT323.txt" }`.
- [ ] **Step 4: Titles.** `renderResultsList` and `renderPreviewPane` add `reading` to the title when
  `app.kind === "Clipboard"`.
- [ ] **Step 5: Type.** `--font-family` becomes `"Segoe UI", sans-serif`. These use `--font-pixel`, weight 400,
  no letter-spacing:

  | Element | Size |
  |---|---|
  | `.preview-title`, `.settings-title` | 32px |
  | `#search-bar` | 24px |
  | `.result-title` | 21px |
  | `.mode-badge` | 20px |
  | buttons and tabs | 19px |
  | `.footer-tips`, `.results-empty` | 18px |

  `.result-title.reading`: `--font-family`, 14px, weight 600. `.preview-title.reading`: `--font-family`, 1.25rem,
  weight 600. `.result-path`, `.preview-path`, `.preview-text`, `.shortcut-key`: `--font-mono`. The rest
  stays Segoe UI. No weight change on the active row or tab: VT323 has no bold.
- [ ] **Step 6: Tips.** In the Vietnamese `search.tips.*`, `điều hướng` becomes `chọn`.
- [ ] **Step 7:** `npm run test:ui` passes. `npm run build` lists both `woff2` files in `dist/assets`.
- [ ] **Step 8:** commit `feat(ui): add the vt323 pixel font`.

### Added during implementation
- The app fallback icon (also used by files, system commands and calculator results) was near-white and vanished
  on the white panel. It takes the `--text-muted` colour until PR 2 replaces it; `contrast.test.ts` covers it.

## Risks
- **Brightness and pixel-font fatigue** (spec concerns 1 and 2). Use the app for a day before merging. Fallback
  for the font: reading font on `.result-title` only.
- **First Vietnamese character** loads the second font file, so text may flash in Segoe UI. It is local and 8 KB.
- **Do not release** until PR 3 is merged.

## Verification
- `npm test` (paste output); `npm run test:e2e` or its CI job.
- `npm run tauri build`: the licence file is in the installed app's `licenses` folder.
- `npm run tauri dev`, both languages: every mode, no results, unavailable preview, copy-failed toast, both
  Settings tabs by keyboard, and the manual lines in Review focus.
