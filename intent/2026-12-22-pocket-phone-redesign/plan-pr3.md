# Caller screen and text message: implementation plan (redesign PR 3 of 4)

Status: accepted.

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the preview shows the selected item as an incoming call, and a clipboard entry as a text message.

**Architecture:** only the markup built by `renderPreviewPane` and its styles change. Loading, caching, copying
and deleting stay as they are. Clouds and ringing marks join the existing grids in `pixelArt.ts`.

**Spec:** `intent/2026-12-22-pocket-phone-redesign/spec.md`, R4 and R8; "Preview", `--sky-bg` in "Tokens".
Compare with `mockup.html`. `plan.md` (PR 1) and `plan-pr2.md` (PR 2) are merged.
**Branch:** `feat/pocket-phone-preview`, from `develop`.

## Constraints
- No behaviour or keyboard change, no Rust change, no new dependency, nothing that delays results.
- Names, paths, file contents and clipboard text are always escaped. All art has an empty `alt`.
- Colour values only in `variables.css`. No text sits directly on the sky, so no new contrast pair is needed.
- Existing tests pass unchanged, except the one `.preview-title` line named in Task 2.
- Not in this PR: `DESIGN.md` (PR 4); armed row, kind labels in Vietnamese (`launcher-refine`); the message for
  an index that is still building.
- Commits: Conventional Commits, no attribution trailers. Do not stage `src-tauri/Cargo.toml`.

## Decisions (confirmed)
1. **The size stays beside the kind** (`App  2 KB`). The mockup shows only the kind; the spec does not say to
   remove the size, and R8 keeps behaviour.
2. **The "Path" label goes.** A path under a dotted line explains itself. Its two strings are deleted.
3. **Image entries show no character count.** Today they say "0 chars".
4. **The ringing continues when an icon loads, instead of stopping.** Each icon arrives moments after the first
   selection and rebuilds the preview. Restarting is ruled out by the spec, and simply not replaying would cut
   the motion short almost every first time. So the markup carries the time already elapsed.

## Checked while planning
- Mockup grids are rectangular: cloud 22×6, small mark 4×8, large mark 6×12. They use only palette letters.
- The pane is about 540px high. A message at its tallest needs about 400px. A file with a two-line name, full
  content box and two-line path needs about 585px, so the pane scrolls, as it can today.
- Clipboard thumbnails are at most 360px wide and fit the bubble.
- The content security policy allows inline `style` attributes.
- `icon.rs` asks Windows for its "large" icon and keeps the size it gets: 32px at 100% scaling. At other
  scalings the size was not checked.

## Review focus
- Moving quickly through rows, then an icon or preview arriving late: the marks neither restart nor stick
  (tests in Task 1).
- Markup in a name, path or clipboard text is shown as text (test in Task 2).
- An entry with one long unbroken word, or more than 240px of text, stays inside the bubble, and the tail and
  Delete button stay visible (rendered).
- Closing and searching again for the same item rings again (test in Task 1).
- High contrast: the caller art is visible, and message text is readable, on black themes (rendered).

---

### Task 1: Caller screen

**Files:** `src/utils/pixelArt.ts`, `src/views/searchView.ts`, `src/services/i18n.ts`, `src/styles/variables.css`,
`src/styles/content.css`, `src/styles/frame.css`, `src/tests/launcher.test.ts`.

**Produces:** `PIXEL_ART.cloud`, `.ringSmall`, `.ringLarge`; class `.caller` (and `.caller.small` for files) with
the inline property `--since`; `.preview-info`, which holds everything below the sky; token `--sky-bg`.

- [ ] **Step 1: Failing tests** in `launcher.test.ts`
  - "the preview shows the selected item as a call": after `a`, `.caller` exists without `small`, has two
    `.cloud` and four `.ring`, every `img` in it has an empty `alt`, and `.preview-title` is `Alpha`. After `@c`
    there is no `.caller`.
  - "a file gets the small caller screen, then its content, then its path": with `search_files_cmd` returning one
    file and `get_file_preview_cmd` returning text, after `@f`, `.caller.small` has no `.cloud`, and
    `.preview-box` comes before `.preview-path` in the document.
  - "ringing continues when an icon loads and restarts on a new selection": the backend returns two apps without
    icons, and `get_app_icon_cmd` returns a promise the test resolves. After typing, `--since` on `.caller` is
    `0ms`. Advance 200ms and resolve: `.preview-icon` has the new `src`, and `--since` is `-200ms` or lower.
    After `ArrowDown` it is `0ms`.
  - "searching again for the same item rings again": `a`, 1000ms, `Escape`, `a`: `--since` is `0ms`.
- [ ] **Step 2:** `npm run test:ui`. Expected: these FAIL.
- [ ] **Step 3: Art.** Copy `cloud`, `arc` (as `ringSmall`) and `arc2` (as `ringLarge`) from `G` in
  `mockup.html`. Their size on screen is set in CSS.
- [ ] **Step 4: Markup** for every kind except Clipboard

```html
<div class="caller" style="--since:0ms">
  <!-- two .cloud images, not for files -->
  <span class="rings left"><!-- .ring small, .ring large --></span>
  <img class="preview-icon" alt="" /><!-- plus class "art" when app.icon is empty -->
  <span class="rings"><!-- the same two --></span>
</div>
<div class="preview-info"><!-- title, meta, file preview, path --></div>
```

  `--since` is minus the milliseconds since the selection changed. An item is the same when its kind, path and
  name are the same. The remembered item is cleared when the pane is empty or `#app` is `collapsed`. Use
  `performance.now()`.
- [ ] **Step 5: Style**
  - `--sky-bg: linear-gradient(180deg, #7fb9ff, #c9e5ff 75%, #eef7ff)`.
  - `.preview-pane`: no padding or gap. `.caller`: 206px high (`small`: 124px), fixed height, `--sky-bg`, content
    centred, 20px between icon and marks.
  - Icon: 64px, `image-rendering: pixelated`; pixel art 72px, or 60px in the small screen.
  - Clouds: 66px wide at left 22px, top 24px; 88px wide at right 18px, bottom 22px. Marks: 12×24px and 18×36px,
    8px apart; the left pair is mirrored.
  - Motion: opacity `0.15` to `1`, `0.5s steps(2, jump-none) backwards`, delay `var(--since)`, and
    `calc(var(--since) + 0.14s)` for the large mark. No animation under `prefers-reduced-motion: reduce`.
  - `.preview-info`: padding `16px 20px`, 12px gap; title and meta centred. Path: 2px dotted `--line` above it,
    12px padding.
  - High contrast: `.caller` gets `forced-color-adjust: none`, which is safe because it holds no text. Remove
    `.preview-icon` from the white-backing list in `frame.css`.
- [ ] **Step 6:** delete `search.path` from `i18n.ts` and the styles nothing uses any more: `.preview-header`,
  `.preview-heading`, `.preview-grid`, `.preview-label`, `.preview-value`.
- [ ] **Step 7:** `npm run test:ui` and `npx tsc --noEmit` pass.
- [ ] **Step 8:** commit `feat(ui): show the selected item as an incoming call`.

### Task 2: Text message

**Files:** `src/views/searchView.ts`, `src/styles/content.css`, `src/styles/frame.css`,
`src/tests/launcher.test.ts`.

**Consumes:** `--sky-bg`, `.preview-info`. **Produces:** `.message` (the sky) and `.bubble`.

- [ ] **Step 1: Failing tests** in `launcher.test.ts`
  - "a clipboard entry is a text message": with text `<b>hi</b>` and `charCount: 9`, after `@c`, `.bubble` text is
    exactly `<b>hi</b>` and it contains no `b` element; there is no `.preview-title`; `.preview-info` contains
    `9 chars` and `#clipboard-delete-btn`.
  - "an image entry shows the picture and no character count": `clipboardType: "image"` with a data URL: `.bubble
    img` has that `src`, and `.preview-info` does not contain `chars`.
  - In "clipboard titles use the reading font", remove the line that expects `.preview-title` for `@c`: the name
    is no longer repeated.
- [ ] **Step 2:** `npm run test:ui`. Expected: the new tests FAIL.
- [ ] **Step 3:** build the markup. Delete keeps its id, title and handler. The scrolling element sits inside
  `.bubble`, so scrolling does not cut the frame or tail. Remove the `reading` branch from the preview title, and
  `.preview-title.reading` from the styles.
- [ ] **Step 4: Style**
  - `.message`: `--sky-bg`, at least 206px high, bubble centred vertically, padding `26px 26px 38px`.
  - `.bubble`: full width, `--panel-color`, frame in `--accent` (added to `frame.css`), padding `14px 16px`; the
    stepped tail from `.sms::before` and `::after` in the mockup, in `--panel-color` and `--accent`. Text keeps
    the mono font and its 240px limit.
  - Below: size on the left, Delete on the right.
- [ ] **Step 5:** `npm run test:ui` and `npx tsc --noEmit` pass.
- [ ] **Step 6:** commit `feat(ui): show clipboard entries as text messages`.

### Task 3: Look at it

- [ ] **Step 1:** render at 800×650 with a fake backend, in both languages: app with a Windows icon and without,
  folder, system, calculation; file as text, image, loading and unavailable; clipboard short, long, one unbroken
  word, and image; a two-line name with stacked accents (`Ế`, `Ỗ`).
- [ ] **Step 2:** the same for forced colours, light and dark, and at 125% and 150% scale. Under reduced motion,
  `.ring` has no animation.
- [ ] **Step 3:** compare with the mockup side by side, fix differences, and note any departure in this plan.

### Changed during implementation
- App icons that loaded late were never drawn until the next key press, and went missing after a visit to
  Settings. Both bugs are older than the redesign, but decision 4 depends on that redraw, so they are fixed here in
  their own commit.
- A late icon swaps only the pictures, so the ringing simply carries on. A redraw pulled the list back to the
  selection and could lose a click. `--since` is still needed when a file preview loads.
- A failed file preview is remembered. It was asked for again without end, also before this PR.
- All visible apps get icons, not only the first ten. Image entries have a text alternative, and Delete gives focus
  back to the search bar.
- A long file preview shrinks so the path below it stays in view, instead of the whole pane scrolling.
- High contrast: the bubble has no tail, which would only cut a gap in the border.

## Risks
- **Enlarged Windows icons** look blocky on purpose. If one looks bad rather than retro, the fallback is showing
  it at its own size.
- **Uneven icon pixels at other Windows scalings**, if Windows returns a size that does not double. Manual check.
- **Release.** Once this is merged, `0.4.0` is no longer held back by the redesign.

## Verification
- `npm run check` and `npm test` (paste output); `npm run test:e2e` or its CI job.
- `npm run tauri dev`: arrow quickly through real apps, open a file, and copy text and an image, then find them
  with `@c`.
