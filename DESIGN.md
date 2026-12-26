---
name: Focux
description: A keyboard-first Windows launcher drawn as a pocket phone from around 2000.
colors:
  ink: "#1c2c6e"
  ink-soft: "#4a5b94"
  cobalt: "#2b57e8"
  paper: "#ffffff"
  ice: "#eaf4ff"
  casing: "#5f8bee"
  outline: "#a9c8f7"
  butter: "#ffe95c"
  rose: "#c2185b"
  rose-wash: "#ffe1ec"
  morning-sky: "#c3dfff"
  high-sky: "#7fb9ff"
typography:
  headline:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "32px"
    fontWeight: 400
    lineHeight: 1
  message:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "26px"
    fontWeight: 400
  input:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "24px"
    fontWeight: 400
  title:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "21px"
    fontWeight: 400
    lineHeight: 1.1
  badge:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "20px"
    fontWeight: 400
  button:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "19px"
    fontWeight: 400
    lineHeight: 1
  hint:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "18px"
    fontWeight: 400
  key:
    fontFamily: "VT323, Segoe UI, sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1
  reading:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.3
  label:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "0.72rem"
    fontWeight: 400
    lineHeight: 1.4
  form:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "0.83rem"
    fontWeight: 400
  credit:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "11px"
    fontWeight: 400
  mono:
    fontFamily: "Cascadia Mono, Consolas, monospace"
    fontSize: "0.78rem"
    fontWeight: 400
    lineHeight: 1.5
rounded:
  none: "0"
spacing:
  frame: "2px"
  hint: "12px"
  pane-gap: "14px"
  edge: "15px"
  footer: "34px"
  search-bar: "56px"
components:
  search-input:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.input}"
    rounded: "{rounded.none}"
    height: "36px"
    padding: "0 12px"
  mode-tag:
    backgroundColor: "{colors.butter}"
    textColor: "{colors.ink}"
    typography: "{typography.badge}"
    rounded: "{rounded.none}"
    height: "36px"
    padding: "0 12px"
  result-row:
    textColor: "{colors.ink}"
    typography: "{typography.title}"
    rounded: "{rounded.none}"
    padding: "7px 10px"
  result-row-hover:
    backgroundColor: "{colors.ice}"
  result-row-active:
    backgroundColor: "{colors.cobalt}"
    textColor: "{colors.paper}"
  button-secondary:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.button}"
    rounded: "{rounded.none}"
    padding: "8px 12px"
  button-danger:
    backgroundColor: "{colors.rose-wash}"
    textColor: "{colors.rose}"
    typography: "{typography.button}"
    rounded: "{rounded.none}"
    padding: "5px 10px"
  speech-bubble:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.mono}"
    rounded: "{rounded.none}"
    padding: "14px 16px"
  key-cap:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.key}"
    rounded: "{rounded.none}"
    padding: "2px 5px"
---

# Design System: Focux

## Overview

**Creative North Star: "The Pocket Phone"**

Focux looks like a small phone from around 2000: a pale sky, chunky pixel lettering and hard square edges. The item you select is calling you. A clipboard entry is a text message. When nothing is found, a flip phone looks sad about it.

The mood is playful, the layout is not. Focux is a dense, fixed-size tool (800×650, frameless) that opens as a single search bar; typing unfolds a result list, a preview and one line of key hints. The play lives in the preview, the icons and the empty state, where it costs no time. The search bar and the list stay plain, because that is where people work.

There is one look: light, opaque, with no themes and no appearance settings.

**Key Characteristics:**
- Icy blue and white, with a soft gradient behind the panels
- Pixel lettering for names and controls, a normal font for anything longer
- Square elements with a hard 2px frame and empty corner pixels
- Original pixel art, drawn as text grids in the code
- Solid blue means "selected" or "the main action"

## Colors

Pale blues and white, navy ink, one strong blue, and two small accents. All values live in `src/styles/variables.css`; the names below map to its variables.

### Primary
- **Cobalt** (`--accent`): the selected row, the active tab, the focused search bar, focus outlines, the caret, the speech bubble's frame. Text on it is Paper (`--on-accent`).

### Secondary
- **Butter** (`--mode-color`): the mode tag and selected text. Nothing else.
- **Rose** on **Rose Wash** (`--danger`, `--danger-bg`): delete buttons, error messages and a command waiting for its second Enter only.

### Neutral
- **Ink** (`--text-color`): text, and the outline of the pixel art (clouds are plain white).
- **Soft Ink** (`--text-muted`): kinds, sizes, paths, placeholder, credit.
- **Paper** (`--panel-color`): list, preview, inputs, buttons, keycaps.
- **Ice** (`--panel-hover`): hover, file content, Settings inputs.
- **Casing** (`--border-color`): the window edge, buttons, keycaps, scrollbars.
- **Outline** (`--line`): frames of panes, dividers.

### Gradients
- **Window** (`--window-bg`): Morning Sky (`--window-top`) at the top, through white, to a hint of butter at the bottom. With only the search bar showing, the window is flat Morning Sky.
- **Sky** (`--sky-bg`): High Sky at the top, fading out downwards. Only behind the caller screen and the speech bubble. No text sits directly on it.

### Named Rules
**The One File Rule.** Colour values live in `variables.css`, and in the `PALETTE` of `pixelArt.ts` for the drawings. A test fails if one appears in any other stylesheet.

**The 4.5 Rule.** Every text colour reaches 4.5:1 on every surface it sits on. A new pair goes into `contrast.test.ts` before it ships.

**The Solid Blue Rule.** A solid Cobalt fill means selected, active or the main action. Nothing decorative is filled with it. The one exception is the small icon tile in the success toast.

## Typography

**Pixel Font:** VT323, bundled with the app (SIL OFL 1.1), Latin and Vietnamese. Falls back to Segoe UI.
**Reading Font:** Segoe UI.
**Mono Font:** Cascadia Mono, falling back to Consolas.

**Character:** names and controls speak like a phone display. Anything a person reads as content does not.

### Hierarchy
- **Headline** (32px): the item name in the preview, clamped to two lines, and the Settings title.
- **Message** (26px): the line under the phone when nothing is found, and the release notes title.
- **Input** (24px): the search bar.
- **Title** (21px): row titles, on one line, and release notes headings.
- **Badge** (20px): the mode tag, in capitals.
- **Button** (19px): buttons and tabs.
- **Hint** (18px) and **Key** (17px): the footer.
- **Reading** (600, 14px): clipboard titles in the list.
- **Label** (0.72rem): the kind in list rows; the preview's kind, size and character count, and the toast, are 12px. **Form** (0.83rem): Settings labels and release notes text, in the reading font. **Credit** (11px): the footer credit.
- **Mono** (0.72–0.78rem): paths, file contents, clipboard text.

### Named Rules
**The Names, Not Content Rule.** VT323 is for names, buttons and hints. Paths, file contents and anything copied stay in a normal font.

**The No Bold Rule.** VT323 has one weight. Emphasis comes from size or a filled background, never from `font-weight`.

**The Accent Room Rule.** Stacked Vietnamese accents (Ế, Ỗ) rise above the line. Pixel text that `overflow: hidden` would clip needs `margin-top: -0.3em; padding-top: 0.3em`. The footer hints are the exception: their line has room, so 2px for the keycap frames is enough.

## Layout

Top to bottom: search bar (56px), content, footer (34px). The content splits 40% list, 60% preview, with a 14px gap. The side padding is 15px. The window stays 800×650 and transparent; the app is aligned to the top, so the search bar does not move when the panel opens.

With nothing typed, only the search bar shows. With nothing found, the phone replaces both panes. While files are still being scanned, a line of text stands there instead, without the phone. An unfinished sum or a lone `@` keeps the panes, or the phone would flash while typing.

Long text never breaks the layout. Row titles and folder paths end in an ellipsis, preview names stop at two lines, and paths and long words wrap anywhere. File and clipboard text scroll inside their box beyond 240px. A file's content shrinks first, so its path stays in view.

The footer is nearly full: the longest hint has 8px to spare. A longer one needs a shorter word, not a smaller font.

## Elevation & Depth

Flat. There are no blurs, soft shadows or transparency. Layers are told apart by a frame and a fill: gradient window, white panel, pale blue box.

### Named Rules
**The Hard Edge Rule.** `box-shadow` draws pixel frames and nothing else.

## Shapes

Everything is square. The signature shape is the **pixel frame**: four hard 2px edges with the corner pixels left empty. It is one shared rule in `frame.css`; an element joins by being listed there, and sets `--frame` for its colour. The window has its own 3px version in `main.css`.

The frame is drawn outside the element, so leave 2px around it, also inside anything with `overflow: hidden`.

### Pixel art
Icons, arrows, clouds, ringing marks and the phone are text grids in `src/utils/pixelArt.ts`, with a six-colour palette. Icons are 12×12, outlined in Ink. Show them at whole multiples of the grid: 24px in rows, 60px or 72px in the preview. App icons from Windows are kept as they are, at 32px in rows and doubled to 64px in the preview.

All art is original. Do not add third-party characters, logos or icons.

## Components

### Search bar
- White, 36px tall inside the 56px bar. The frame turns Cobalt on focus; there is no extra outline.
- **Mode tag:** to its right, Butter with an Ink frame, with the mode's pixel icon and name.

### Result rows
- 32px icon area, title, and the kind below; folders add their location.
- **Hover:** Ice. **Selected:** solid Cobalt with white text, and the icon on a white tile so blue icons stay visible.
- **Armed:** a system command waiting for its second Enter is solid Rose with white text, and says so in place of its kind, in the row and in the preview, for as long as the Enter counts.
- Rows never change size when the selection moves.

### Caller screen (signature)
- For apps, folders, system commands and calculations: 206px of sky with two clouds, and the icon between ringing marks. Below it: name, kind and size, then the path under a dotted line. System commands and calculations have no size, and an empty path is left out.
- **Files:** 124px, without clouds; the content comes before the path.
- **Motion:** the marks step in once per selection, within 0.64s. They carry on when a file preview loads, and do not move under reduced motion.

### Speech bubble (signature)
- A clipboard entry, as text or image, in a white bubble with a Cobalt frame and a stepped tail, on the sky.
- Below: the number of characters on the left (none for an image), Delete on the right. The name is not repeated.

### Buttons and tabs
- **Secondary:** Paper with a Casing frame; Ice on hover. **Active tab:** solid Cobalt.
- **Confirm:** Reset config changes its own label to ask for a second press and goes back after 3 seconds.
- **Danger:** Rose on Rose Wash with a Rose frame.
- **Focus:** a 2px Cobalt outline, 4px out, so it clears the frame.

### Keycaps
- Paper with a Casing frame. In `i18n.ts` a key is written in square brackets; `renderTips` does the rest.
- Arrow keys are pixel art with a text alternative. The Shortcut tab uses the mono font.

### Nothing found
- The sad flip phone with one line below it, centred, without panes. Its image has an empty `alt`; the text carries the message.

### Toast
- Bottom right above the footer, or right under the search bar while nothing is typed: Paper with a Cobalt frame, or Rose on Rose Wash for errors. A small filled tile holds a line-drawn tick or cross, not pixel art. Fades in and rises 6px in 0.2s. An update that is ready stays 5 seconds, everything else 1.6.

### High contrast
- Windows high-contrast mode removes box shadows, so frames become real borders and the selection an outline. Pixel art keeps a light backing, and the caller screen keeps its colours because it holds no text.

## Do's and Don'ts

### Do:
- **Do** put new colours in `variables.css` and new text pairs in `contrast.test.ts`.
- **Do** list a new framed element in `frame.css` and leave 2px around it.
- **Do** check new text in Vietnamese, with stacked accents, at 800px.
- **Do** give decorative art an empty `alt`, and images that are content a real one. A file's image preview counts as decorative, because its name is right above it.
- **Do** escape every name, path and clipboard text before it reaches `innerHTML`.
- **Do** swap a late picture in place instead of redrawing the list.

### Don't:
- **Don't** use `border-radius`, blurs, soft shadows or see-through panels.
- **Don't** set paths, file contents or copied text in the pixel font.
- **Don't** add decoration to the search bar or the result list.
- **Don't** use emoji or Unicode symbols as icons; draw a grid.
- **Don't** let an animation delay a result, repeat by itself or ignore reduced motion.
- **Don't** add theme or appearance settings.
