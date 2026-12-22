# Spec: Pocket Phone redesign
Intent: `intent.md` (accepted). Mockup: `mockup.html`. Status: accepted.

Where this spec and the mockup differ, the spec wins.

**As built:** the art is in `utils/pixelArt.ts`, not `utils/constants.ts`. The mascot does not appear for an
unfinished sum or a lone `@`. Hints have no `•` separators. The caller screen keeps the size beside the kind and has
no "Path" label. A copied image shows no character count. The reasons are in `plan-pr2.md` and `plan-pr3.md`; the current system is in `DESIGN.md`.

## Requirements
1. R1. One fixed light look, opaque. The window itself stays transparent, so only the search bar shows when
   nothing is typed.
2. R2. All text reaches 4.5:1 on every surface it sits on.
3. R3. Names, buttons and hints use the pixel font, Vietnamese included. Paths, file contents, and clipboard
   text and titles do not.
4. R4. The preview shows the selected item as an incoming call; a clipboard entry as a text message.
5. R5. Footer hints show their keys as keycaps.
6. R6. The mascot appears only when a search has no results.
7. R7. Font and art ship with the app: no network request, no new npm dependency.
8. R8. Behaviour and keyboard handling do not change.

## Approaches considered
- **Pocket phone (chosen):** light, gradient, pixel. Closest to the reference; bright at night.
- **Desktop 2001:** title bar, bevels, denim on silver. Stronger nostalgia, but busier.
- **Sticker page:** white, bold type, one hot colour. Most minimal, least retro.

## Design

### Tokens (`styles/variables.css`)
| Token | Value | Use |
|---|---|---|
| `--text-color` | `#1c2c6e` | text, pixel outlines |
| `--text-muted` | `#4a5b94` | secondary text, paths, placeholder, credit |
| `--accent` | `#2b57e8` | selected row, primary button, focus, caret |
| `--on-accent` | `#ffffff` | text on accent and danger |
| `--panel-color` | `#ffffff` | list, preview, inputs, buttons, keycaps |
| `--panel-hover` | `#eaf4ff` | hover, file content box, settings inputs |
| `--border-color` | `#5f8bee` | window edge, buttons, keycaps |
| `--line` | `#a9c8f7` | panes, separators |
| `--mode-color` | `#ffe95c` | mode tag, text selection |
| `--danger` | `#c2185b` | delete, errors, armed command |
| `--danger-bg` | `#ffe1ec` | delete button, error toast |
| `--window-bg` | `#c3dfff`, `#e8f3ff` 38%, `#fdfeff` 72%, `#fff7cf` | window gradient, top to bottom |
| `--sky-bg` | `#7fb9ff`, `#c9e5ff` 75%, `#eef7ff` | caller screen gradient |

Other files in `styles/` hold no colour values. Lowest text pair used: danger on its background, 4.82:1.

### Pixel frame
Square elements with a hard 2px frame and empty corner pixels, drawn with four `box-shadow` edges. The window
edge is 3px. No blur, soft shadow or `border-radius`. Focus: the search input's frame turns `--accent`; other
controls get a 2px `--accent` outline.

### Type
- VT323, bundled `woff2`, Latin and Vietnamese subsets (26 KB together), with its OFL licence file installed
  beside the app. It covers every Vietnamese letter. Characters it lacks fall back to Segoe UI.
- Sizes: names in the preview and Settings title 32px, search input 24px, row titles 21px, mode tag 20px,
  buttons 19px, footer 18px, keycaps 17px. Weight 400 only; VT323 has no bold.
- Reading font Segoe UI: kind lines, form labels, clipboard titles, credit. Mono (Cascadia Mono, Consolas):
  paths, file contents, clipboard text.

### Search bar and rows
- Search bar height 45px becomes 56px (`SEARCH_BAR_HEIGHT`). The mode tag moves out of the input to its right:
  yellow, with the mode's pixel icon. The apps mode reads `APP` / `ỨNG DỤNG` instead of `NORMAL` / `THƯỜNG`.
- Selected row: solid `--accent`, white text. Its icon sits on a white tile, so blue app icons stay visible.
- `launcher-refine` R3 later uses `--danger` with white text for an armed row.

### Preview
- **App, folder, system, calculation:** caller screen, 206px high, with two pixel clouds; the icon at centre
  between ringing marks; name and kind line centred below; path under a dotted line.
- **File:** the same at 124px without clouds, then the content box, then the path. Loading and unavailable
  previews are plain text in the box.
- **Clipboard:** text or image in a speech bubble on the sky; size and the Delete button below. The name is not
  repeated. The bubble's content scrolls beyond 240px.
- Windows icons arrive at 32px and show at 64px with `image-rendering: pixelated`, an exact doubling.
- **Motion:** the ringing marks step in once, within 0.64s, when the selection changes. They do not replay when
  icons or previews load, and not at all under reduced motion.

### Footer
Tips keep their wording in `i18n.ts`, with keys in square brackets: `[Enter] open  [@c] clipboard`. One helper
turns brackets into `<kbd>` and escapes the rest. Vietnamese `điều hướng` becomes `chọn` to fit. Arrow keys are
pixel SVGs with a text alternative, since VT323 has no arrows. The credit stays, small, in the reading font.

### Art (`utils/constants.ts`)
Original pixel icons on a 12×12 grid: folder, file, clipboard, system, calculator, app fallback. Cloud, ringing
marks and a sad flip-phone mascot. The mascot replaces both panes when there are no results, above the existing
message.

### Settings
Same fields and order. Buttons, tabs and inputs take the pixel frame; the active tab is solid `--accent`.

## Tests
- `contrast.test.ts` (new): each text and surface pair above reaches 4.5:1; no colour values outside
  `variables.css`.
- `launcher.test.ts`: reading font on clipboard titles only; mascot with no results and not otherwise; mode icon
  and name per mode; ringing marks do not replay when an icon loads.
- Tips helper: brackets become keycaps, other text is escaped. The one existing test that compares the footer
  with the raw string changes with it. Other existing tests pass unchanged.

## Order (one PR each)
1. Tokens, pixel frame, font, search bar, rows, Settings (R1, R2, R3, R7).
2. Pixel icons, keycaps, mascot (R5, R6).
3. Caller screen and text message (R4).
4. `DESIGN.md` and `.impeccable/design.json`.

Then `launcher-refine` R3 to R5 in the new style.

## Concerns
1. **Brightness.** A light window over a dark editor at night can glare, and there is no dark variant. Judge in
   the running app after PR 1.
2. **Pixel font in long lists** may tire. Fallback: reading font for row titles only.
3. **Smooth Windows icons beside pixel art** will not fully match. Accepted: users recognise apps by them.
4. **Release.** Users lose their customisation settings and get a new look at once. Release as `0.4.0` after
   PR 3, not before, and say so in the notes.

## Manual verification
In `npm run tauri dev`, in both languages: every mode, long names, long clipboard text and an image, no results,
unavailable preview, both Settings tabs by keyboard, and the collapsed bar over a dark and a bright window.
