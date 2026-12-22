# Icons, keycaps and mascot: implementation plan (redesign PR 2 of 4)

Status: accepted.

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** pixel icons for everything Windows gives no icon for, footer hints with keycaps, and the sad flip
phone when a search finds nothing. Also closes the two notes from the PR 1 review.

**Architecture:** the art is text grids in one new file, turned into SVG data URIs once at load, so every
existing `<img>` keeps working. Keycaps come from square brackets in the `i18n.ts` tips through one helper.

**Spec:** `intent/2026-12-22-pocket-phone-redesign/spec.md`, R5, R6, R8; "Footer", "Art", and the mode icon in
"Search bar and rows". Compare with `mockup.html`. `plan.md` in this folder is PR 1, merged.
**Branch:** `feat/pocket-phone-art`, from `develop`.

## Constraints
- All art is original. App icons from Windows stay as they are.
- No behaviour or keyboard change, no new dependency, nothing that delays results.
- Every changed string exists in `en` and `vi`. Text outside brackets is always escaped.
- Existing tests pass unchanged, except the footer comparison in Task 2 and the icon test from PR 1.
- Not in this PR: caller screen, clouds, ringing marks, speech bubble, 64px preview icon (PR 3); `DESIGN.md`
  (PR 4); armed row, kind labels, Import config by keyboard (`launcher-refine`).
- Commits: Conventional Commits, no attribution trailers. Do not stage `src-tauri/Cargo.toml`.

## Decisions (confirmed)
1. **No mascot in calculator mode.** `= 1999 +` has no result until the sum is complete, so the phone would
   flash while typing. The calculator keeps today's plain message and both panes.
2. **The art gets its own file, `src/utils/pixelArt.ts`.** The spec says `utils/constants.ts`, which would become
   mostly drawings.
3. **The `•` separators go.** Keycaps and spacing separate the hints; with both, the longest ones do not fit.

## Checked while planning
- The mockup's grids are complete and rectangular: six 12×12 icons, two 5×5 arrows, one 16×24 phone.
- Estimated footer widths with keycaps and a 9px gap: 654px (system, English), 652px (apps, English), 647px
  (system, Vietnamese). About 669px is free. Tight, so Task 2 measures it.
- `iconFor` gives files, system commands and calculator results the app fallback icon today.

## Review focus
- App names or tips containing `<`, `&` or brackets are shown as text (test in Task 2).
- An empty search that then finds something brings both panes back (test in Task 3).
- Longest footer tips show in full in both languages (measured, Task 2).
- Icons are even at 100% Windows scaling; at 125% and 150% they may be slightly uneven (manual).
- A folder or file search made while the index is still building may show the phone, where it shows "No results
  found" today (manual).

---

### Task 1: Pixel icons

**Files:** create `src/utils/pixelArt.ts`, `src/tests/pixelArt.test.ts`; modify `src/utils/constants.ts`,
`src/components/resultList.ts`, `src/views/searchView.ts`, `src/styles/content.css`, `src/styles/search.css`,
`src/tests/contrast.test.ts`, `src/tests/launcher.test.ts`.

**Produces:** `PIXEL_ART: Record<PixelArtName, string>`, data URIs, where `PixelArtName` is
`"app" | "folder" | "file" | "clipboard" | "system" | "calc" | "up" | "down" | "phone"`. The three
`*_ICON_DATA_URI` constants are removed.

- [ ] **Step 1: Failing tests**
  - `pixelArt.test.ts`, for exported `GRIDS`: "every grid is rectangular and uses only palette letters"; "icons
    are 12 by 12" for the first six names.
  - `launcher.test.ts`, "each kind without its own icon gets its pixel icon": for `@c`, `@s` and `= 1 + 1`, the
    first `.result-icon` `src` equals `PIXEL_ART.clipboard`, `.system`, `.calc`.
  - `launcher.test.ts`, "the mode tag shows the icon of the mode": `#mode-icon` `src` is `PIXEL_ART.app` for
    `a` and `PIXEL_ART.system` for `@s`; its `alt` is empty.
- [ ] **Step 2:** `npm run test:ui`. Expected: these FAIL.
- [ ] **Step 3: `pixelArt.ts`.** Copy the grids from `G` in `mockup.html` (`clip` becomes `clipboard`, `sys`
  becomes `system`). Palette from `P`: `k #1c2c6e`,
  `w #ffffff`, `b #2b57e8`, `s #9ccbff`, `y #ffe95c`, `p #ff8fb8`, `.` empty. Each run of equal letters becomes
  one `<rect>`; `shape-rendering="crispEdges"`; the whole SVG goes through `encodeURIComponent`. Natural size
  is 2px per pixel, 6px for `phone`.
- [ ] **Step 4: Use them**
  - `iconFor`: `app.icon` first, then `Folder`, `File`, `Clipboard`, `System`, `Calc`, else `app`.
  - `MODE_KEYS` gains `icon: PixelArtName`. The tag becomes
    `<span id="mode-badge" …><img id="mode-icon" alt="" /><span id="mode-name">…</span></span>` with no
    whitespace between tags; `updateSearchModeUI` sets `#mode-icon` `src` and `#mode-name` text. Gap 8px.
  - `.result-icon`: 32px, `object-fit: scale-down`, so Windows icons fill it and pixel icons stay at 24px.
    `.preview-icon`: 48px, `contain`, four times the grid.
- [ ] **Step 5:** delete the three constants and the icon test in `contrast.test.ts` they fed.
- [ ] **Step 6:** `npm run test:ui` passes; `grep -rn "ICON_DATA_URI" src` finds nothing.
- [ ] **Step 7:** commit `feat(ui): draw pixel icons for items and modes`.

### Task 2: Keycaps in the footer

**Files:** `src/utils/html.ts`, `src/services/i18n.ts`, `src/views/searchView.ts`, `src/styles/footer.css`,
`src/styles/frame.css`, `src/tests/launcher.test.ts`; create `src/tests/html.test.ts`.

**Consumes:** `PIXEL_ART.up`, `PIXEL_ART.down`. **Produces:** `renderTips(tips: string): string`, HTML.

- [ ] **Step 1: Failing tests** in `html.test.ts`

```ts
test("brackets become keycaps and everything else is escaped", () => {
  expect(renderTips("[Enter] open  [@c] <b>&")).toBe(
    "<span><kbd>Enter</kbd> open</span><span><kbd>@c</kbd> &lt;b&gt;&amp;</span>",
  );
  expect(renderTips("[<i>] x")).toBe("<span><kbd>&lt;i&gt;</kbd> x</span>");
});

test("arrow keys are drawn and keep a text alternative", () => {
  const html = renderTips("[↑↓] navigate");
  expect(html).toContain(`alt="↑"`);
  expect(html).toContain(`alt="↓"`);
});
```

  In `launcher.test.ts`, "Esc resets the mode badge, tips and placeholder": compare `#footer-tips` `innerHTML`
  with a detached element whose `innerHTML` is `renderTips(t("search.tips.apps", "en"))`.
- [ ] **Step 2:** `npm run test:ui`. Expected: these FAIL.
- [ ] **Step 3:** `renderTips`: two or more spaces separate hints, each hint becomes a `<span>`. Escape first,
  then replace brackets. Use it in both places that write `#footer-tips`.
- [ ] **Step 4: Strings**

  | Key `search.tips.*` | English | Vietnamese |
  |---|---|---|
  | `apps` | `[↑↓] navigate  [Enter] open  [@c] clipboard  [@d] folders  [@f] files  [@s] system  [=] calculate` | `[↑↓] chọn  [Enter] mở  [@c] clipboard  [@d] thư mục  [@f] tệp  [@s] hệ thống  [=] tính toán` |
  | `clipboard` | `[↑↓] navigate  [Enter] [Ctrl+C] copy  [Ctrl+D] delete` | `[↑↓] chọn  [Enter] [Ctrl+C] sao chép  [Ctrl+D] xóa` |
  | `folders` | `[↑↓] navigate  [Enter] open folder` | `[↑↓] chọn  [Enter] mở thư mục` |
  | `files` | `[↑↓] navigate  [Enter] open  [!] prefix for full drive scan` | `[↑↓] chọn  [Enter] mở  [!] để quét toàn bộ ổ đĩa` |
  | `calc` | `[Enter] copy result  [%] remainder  [^] power` | `[Enter] sao chép kết quả  [%] chia lấy dư  [^] lũy thừa` |
  | `system` | `[↑↓] navigate  [Enter] run  Restart, Shut down, Sign out, Empty Recycle Bin need Enter twice` | `[↑↓] chọn  [Enter] chạy  Khởi động lại, Tắt máy, Đăng xuất, Dọn thùng rác cần Enter hai lần` |

- [ ] **Step 5: Style.** `.footer-tips`: flex, 9px gap, 2px vertical room so its `overflow: hidden` does not cut
  the frames, text in `--text-color`. `.footer-tips kbd`: added to `frame.css` with `--frame:
  var(--border-color)`; `--panel-color`, `--font-pixel` 17px, padding `2px 5px`, margin 2px.
- [ ] **Step 6:** `npm run test:ui` passes. In a browser at 800px, `#footer-tips` has `scrollWidth` equal to
  `clientWidth` for every mode in both languages. If one is too wide, reduce the gap to 7px, not the font.
- [ ] **Step 7:** commit `feat(ui): show footer keys as keycaps`.

### Task 3: The phone when nothing is found

**Files:** `src/components/resultList.ts`, `src/views/searchView.ts`, `src/styles/content.css`,
`src/tests/launcher.test.ts`.

**Consumes:** `PIXEL_ART.phone`. **Produces:** class `no-results` on `#app`.

- [ ] **Step 1: Failing tests** in `launcher.test.ts`
  - "nothing found shows the phone, and results bring the panes back": after `zzzz`, `.mascot` exists with empty
    `alt`, `#app` has `no-results`, and `#results-list` text is `No results found`; after `a`, there is no
    `.mascot` and no `no-results`.
  - "an unfinished sum shows no phone": after `= 1 +`, no `.mascot`, no `no-results`.
- [ ] **Step 2:** `npm run test:ui`. Expected: the first FAILS.
- [ ] **Step 3:** `renderSearchResultsAndPreview` works out `noResults` (text typed, no results, mode is not
  `calc`), toggles the class and passes it to `renderResultsList` as a fourth argument, `mascot = false`, which
  adds `<img class="mascot" …>` before the message. The loading message never has it.
- [ ] **Step 4: Style.** Under `.no-results` the preview is hidden; the list fills the width without background or
  frame, its content centred both ways, message at 26px in `--text-color`, 18px below the phone.
- [ ] **Step 5:** `npm run test:ui` passes.
- [ ] **Step 6:** commit `feat(ui): show a sad flip phone when nothing is found`.

### Task 4: Notes from the PR 1 review

**Files:** `src/styles/frame.css`, `src/styles/main.css`, `src/tests/contrast.test.ts`.

- [ ] **Step 1:** the "colours live only in variables.css" test also rejects `hwb(`, `lab(`, `lch(`, `oklab(`,
  `oklch(`, `color(`, `color-mix(`, and the words `white` and `black` when not part of a property such as
  `white-space`. Check it by adding `color: white` to a stylesheet, watching it FAIL, and removing it.
- [ ] **Step 2: High contrast.** Windows high-contrast mode removes box shadows. In `frame.css`, under
  `@media (forced-colors: active)`: every framed element gets `border: 2px solid CanvasText`; the active row,
  the active tab and the focused search bar get `border-color: Highlight`. In `main.css`, `#app` gets the same
  `CanvasText` border.
- [ ] **Step 3:** `npm run test:ui` passes. With forced colours emulated in a browser, the search bar, panes,
  buttons, active row and focus are all visible.
- [ ] **Step 4:** commit `fix(ui): keep frames visible in high contrast mode`.

### Changed during implementation
- Each hint is a small flex row with a 3px gap, and hints are 12px apart, not 9px: otherwise a label sat closer to
  the next key than to its own.
- High contrast: `#app` gets an outline instead of a border, and keycaps lose their margin, so the real borders
  take no width from the footer hints. Pixel art gets a light backing, since it is dark ink and most of these
  themes are black.
- A lone `@` shows no phone either: it flashed before `@c` was complete.

## Risks
- **The footer is nearly full.** A longer hint later will be cut off; Task 2 measures the present ones.
- **Smooth Windows icons beside pixel icons** (spec concern 3). Accepted.
- **Do not release** until PR 3 is merged.

## Verification
- `npm run check` and `npm test` (paste output); `npm run test:e2e` or its CI job.
- Rendered with a fake backend in both languages: every mode, no results, unfinished sum, forced colours.
- `npm run tauri dev`: the manual lines in Review focus.
