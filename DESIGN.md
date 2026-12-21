---
name: Focux
description: A keyboard-first Windows launcher drawn as a smoked-glass console over the desktop.
colors:
  smoked-glass: "rgba(0, 0, 0, 0.68)"
  phosphor-frame: "rgba(157, 255, 124, 0.71)"
  phosphor-green: "#8fe46a"
  phosphor-wash: "rgba(180, 255, 120, 0.13)"
  lamplight-amber: "#d4ae6f"
  lichen-text: "#d7e8cc"
  sage-muted: "#8aa47a"
  glass-panel: "rgba(255, 255, 255, 0.04)"
  glass-panel-hover: "rgba(255, 255, 255, 0.07)"
  hairline: "rgba(255, 255, 255, 0.12)"
  hairline-soft: "rgba(255, 255, 255, 0.07)"
  ember-text: "#ffc7c7"
  ember-fill: "rgba(120, 10, 10, 0.22)"
typography:
  headline:
    fontFamily: "Segoe UI, -apple-system, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.35rem"
    fontWeight: 700
  title:
    fontFamily: "Segoe UI, -apple-system, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 650
    lineHeight: 1.25
  body:
    fontFamily: "Segoe UI, -apple-system, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.92rem"
    fontWeight: 500
    lineHeight: 1.3
  label:
    fontFamily: "Segoe UI, -apple-system, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.72rem"
    fontWeight: 400
    lineHeight: 1.4
  badge:
    fontFamily: "Segoe UI, -apple-system, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "10px"
    fontWeight: 600
    letterSpacing: "0.06em"
  mono:
    fontFamily: "Cascadia Mono, Consolas, monospace"
    fontSize: "0.76rem"
    fontWeight: 400
    lineHeight: 1.5
rounded:
  window: "15px"
  pane: "14px"
  row: "12px"
  box: "10px"
  control: "8px"
  badge: "6px"
  pill: "999px"
spacing:
  sm: "10px"
  md: "15px"
  footer: "34px"
  search-bar: "45px"
components:
  search-input:
    backgroundColor: "{colors.glass-panel}"
    textColor: "{colors.lichen-text}"
    rounded: "{rounded.pane}"
    height: "34px"
    padding: "0 88px 0 12px"
  result-row:
    textColor: "{colors.lichen-text}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    padding: "7px 10px"
  result-row-hover:
    backgroundColor: "{colors.glass-panel-hover}"
  result-row-active:
    backgroundColor: "{colors.phosphor-wash}"
    textColor: "{colors.phosphor-green}"
  kind-pill:
    textColor: "{colors.phosphor-green}"
    rounded: "{rounded.pill}"
    padding: "1px 9px"
  button-secondary:
    backgroundColor: "{colors.glass-panel}"
    textColor: "{colors.lichen-text}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
  button-primary:
    textColor: "{colors.phosphor-green}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
  button-danger:
    backgroundColor: "{colors.ember-fill}"
    textColor: "{colors.ember-text}"
    rounded: "{rounded.control}"
    padding: "5px 10px"
  key-cap:
    textColor: "{colors.lamplight-amber}"
    typography: "{typography.mono}"
    rounded: "{rounded.badge}"
    padding: "2px 8px"
---

# Design System: Focux

## Overview

**Creative North Star: "The Glass Console"**

Focux is a smoked-glass instrument panel that appears over whatever the user is doing. The desktop shows faintly through it; the readout glows. One phosphor-green frame marks the edge of the console, and inside it everything is quiet: dark translucent panes, hairline borders and pale text, with colour reserved for the thing the user is about to act on.

The surface is dense and fixed-size (800×650, frameless and transparent). It is an operating surface, not a showcase: it opens as a single search bar, and typing unfolds a result list and a preview pane below, with a single line of key hints at the bottom. Hierarchy comes from tint and weight, never from size jumps or decoration. Every visual decision serves the summon, find, act, vanish loop.

The look is user-adjustable by design: three themes (default, sky, aurora), user text colour and opacity, a background image with blur and opacity, and a custom font. The system is built so those overrides re-skin it without breaking hierarchy, because every surface reads its colour from a small set of variables.

**Key Characteristics:**
- Dark, translucent, layered glass with a single bright frame
- Colour means "selected" or "act here"; everything else is neutral
- Hairline borders and tonal steps instead of shadows
- Keyboard state (selection, focus) is always visible
- Themeable through CSS variables, never hard-coded colours

## Colors

A near-black glass palette with one luminous green and one warm amber, both used sparingly.

### Primary
- **Phosphor Green** (`phosphor-green`): the active result's title, the preview title, the mode badge, the primary button, the kind pill, selection highlights and the caret. It marks the one thing the user is about to act on.
- **Phosphor Frame** (`phosphor-frame`): the 2px window border. The only place the accent runs at full strength around a shape.
- **Phosphor Wash** (`phosphor-wash`): fill behind the selected result row and the active settings tab.

### Secondary
- **Lamplight Amber** (`lamplight-amber`): location and key information: folder paths in result rows and keyboard key caps in settings. Never used for actions or selection.

### Neutral
- **Smoked Glass** (`smoked-glass`): the window body, under a faint top-down white gradient and a 10px backdrop blur.
- **Glass Panel / Hover** (`glass-panel`, `glass-panel-hover`): input and control fills, and the hover step for rows and buttons.
- **Lichen Text** (`lichen-text`): default text. Overridable per user via the text-colour sliders.
- **Sage Muted** (`sage-muted`): secondary text: kinds, labels, hints, placeholders, file paths in the preview.
- **Hairline / Hairline Soft** (`hairline`, `hairline-soft`): 1px borders on panes, inputs and boxes; the soft one for dividers inside a pane.
- **Ember** (`ember-text` on `ember-fill`): destructive actions only (delete clipboard item).

### Theme variants
Themes override the same variables on `:root` (`src/services/config.ts`). Sky swaps to a navy glass (`rgba(7, 21, 44, 0.72)`) with ice-blue accent `#b9e6ff`; Aurora to a teal-black glass (`rgba(10, 18, 22, 0.75)`) with mint accent `#8cf6bf`. Tints (`--accent-tint`, `--accent-line`) are derived from the accent with `color-mix`, so they follow the theme automatically.

### Named Rules
**The One Glow Rule.** Only the current selection, the active mode and the primary action glow green. If two unrelated things on screen are green, one of them is wrong.

**The Variable-Only Rule.** Components read colour from CSS variables, never from literal values, so themes and user overrides re-skin everything. A new colour is a new variable plus a value in every theme.

## Typography

**Body Font:** the system UI stack (Segoe UI on Windows), user-replaceable with an uploaded font.
**Mono Font:** Cascadia Mono, falling back to Consolas.

**Character:** native Windows text for everything readable; monospace only for real data: file paths, file and clipboard contents, and key names.

### Hierarchy
- **Headline** (700, 1.35rem): the settings screen title only.
- **Title** (650, 1.25rem, 1.25): the preview pane's item name, clamped to two lines.
- **Body** (500, 0.92rem, 1.3): result row titles; 600 and green when selected. Search input text is 1rem.
- **Label** (400, 0.72–0.85rem): kinds, metadata, settings labels, footer hints (12px).
- **Badge** (600, 10px, 0.06em, uppercase): the mode badge inside the search bar.
- **Mono** (400, 0.76–0.78rem, 1.5): paths, previews, key caps.

### Named Rules
**The Weight-Not-Size Rule.** Selection is shown with weight and colour, never with a size change; rows never shift when the selection moves.

## Layout

A fixed, flex-column window: search bar (45px) on top, content in the middle filling the remaining height, footer (34px) at the bottom. The content row splits 40% result list / 60% preview with a 10px gap. Outer padding is 15px; inner pane padding is 6px (list) and 16px (preview). Spacing steps are 10px and 15px; rows sit 2px apart.

With nothing typed, only the search bar shows: the frame shrinks to fit it, and the content row and footer are hidden. The window itself stays 800×650 and transparent, and the console is top-aligned so the search bar does not move when the panel opens.

Long text never breaks layout: row titles and paths truncate with an ellipsis, the preview title clamps to two lines, long paths wrap anywhere. Panes scroll internally with a thin, theme-tinted scrollbar.

## Elevation & Depth

Depth is tonal, not shadowed. The window carries the only structural shadow (`0 16px 50px rgba(0, 0, 0, 0.58)`) to lift the console off the desktop. Inside, layers are told apart by a step of white tint (0.02 to 0.08) plus a 1px hairline.

The copy/saved toast is the one exception: it floats above the panes and keeps a small offset shadow (`0 8px 20px rgba(0, 0, 0, 0.35)`).

### Named Rules
**The Hairline Rule.** A layer inside the window is separated by a tint step and a 1px hairline, never by a shadow or glow.

## Shapes

Soft, consistent rounding that tightens as elements get smaller: window 15px, panes and the search input 14px, rows 12px, preview boxes 10px, controls 8px, key caps and the mode badge 6px, pills fully round. Borders are always 1px (the window frame is 2px). Key caps carry a 2px bottom border to read as physical keys.

## Components

### Search input
- **Shape:** 14px radius, 34px tall, `glass-panel` fill, hairline border.
- **Focus:** border shifts to the accent line (45% accent) and the fill lightens; no outline ring.
- **Mode badge:** right-aligned inside the input; accent text on an accent tint with an accent-line border.

### Result rows (signature)
- **Default:** icon (28px), title in body type, kind or folder path beneath in label type (path in Lamplight Amber).
- **Hover:** `glass-panel-hover` fill.
- **Selected:** Phosphor Wash fill, accent-line border, title 600 in Phosphor Green.
- **Behavior:** arrow keys or Tab move the selection; click selects, double-click opens. The input keeps focus.

### Preview pane
- **Header:** 44px icon, title, then a kind pill and a size or character count (tabular numerals).
- **Body:** a path row in mono over a soft hairline divider; file and clipboard content in a 10px-radius box on a darker fill (`rgba(0, 0, 0, 0.18)`).

### Buttons
- **Secondary:** `glass-panel` fill, white hairline (0.2), 8–9px radius; hover lightens the fill and border.
- **Primary:** accent tint fill, accent-line border, Phosphor Green text, 600 weight.
- **Danger:** Ember text on Ember fill with a red hairline; only for deleting clipboard items.
- **Focus:** a 2px accent-line outline with a 2px offset (`:focus-visible`).

### Settings tabs
- **Style:** three equal-width tab buttons; the active one gets Phosphor Wash, accent-line border and accent text.

### Key caps
- **Style:** mono, Lamplight Amber, hairline border with a 2px bottom edge, faint fill.

### Toast
- **Style:** bottom-right above the footer, dark fill (0.92), accent-line border, check icon in an accent circle; slides up 6px and fades in with an exponential ease-out (0.2s).

## Do's and Don'ts

### Do:
- **Do** read every colour from a CSS variable and add new ones to all three themes.
- **Do** keep the selected row and keyboard focus visible at all times.
- **Do** separate layers with a tint step and a 1px hairline.
- **Do** escape every user- or system-provided string before it reaches `innerHTML`.
- **Do** use monospace only for paths, file and clipboard contents, and key names.
- **Do** truncate or clamp long names instead of letting them resize rows.

### Don't:
- **Don't** hard-code accent colours in components; the themes can't reach them.
- **Don't** add shadows or glows inside the window (the toast is the only exception).
- **Don't** use green for anything that isn't the selection, the active mode or the primary action.
- **Don't** use emoji or Unicode glyphs as icons; draw SVG.
- **Don't** hide scrollbars; keep them thin and theme-tinted.
