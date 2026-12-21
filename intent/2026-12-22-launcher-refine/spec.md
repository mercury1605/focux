# Spec: Launcher refine (broken behaviour and readability)
Intent: `intent.md` (accepted). Status: accepted.

## Requirements
1. R1. A successful copy (clipboard entry by `Enter` or `Ctrl+C`, calculator result by `Enter`)
   resets the search and hides the window.
2. R2. A failed copy or launch keeps the window and query as they are and shows an error toast. A
   failed launch does not count towards usage ranking.
3. R3. An armed system command is marked on its row and in the preview for exactly as long as a
   second `Enter` would run it.
4. R4. Every Settings control can be reached and used by keyboard.
5. R5. With Vietnamese selected, no English UI label remains (product names, key names, file formats
   and `made by mercury` excepted).
6. R6. All text in the built-in themes reaches 4.5:1 over a white and a black desktop.
7. R7. Sky and aurora use their own selection fill and path colour.

## Design

### Copy and launch (`views/searchView.ts`, `services/commands.ts`, `utils/html.ts`)
- `copyClipboardEntry` and `copyCalcResult`: on success `resetSearchUI()` then `appWindow.hide()`;
  the success toast goes (the window is gone). On failure, error toast. `search.copyFailed` exists.
- `copyClipboardItem` already returns `false` on error, so R2 needs no change to it.
- `launchApp` rethrows, like `runSystemCommand`. `openSelected` catches it, shows
  `search.launchFailed` (new) and returns before `recordLaunch`, reset and hide.
- `showToast(message, kind = "success" | "error")`: error uses a cross icon and the ember colour.
  Existing error callers (`system.failed`) pass `"error"`.

### Launch failure detection (`commands/app_cmd.rs`)
`launch_app` spawns `explorer`, which starts successfully even when the target is gone, so today
almost nothing can fail. Add `if !Path::new(&path).exists() { return Err(..) }` before the spawn.
Every launchable item is a file or folder path, so the check applies to all modes.

### Armed command (`views/searchView.ts`, `components/resultList.ts`, `styles/content.css`)
- One `disarm()` clears `armedCommand`, its timer and the marking. Arming starts a
  `CONFIRM_WINDOW_MS` timer that calls it. All places that now set `armedCommand = null` use it.
- `renderResultsList` takes the armed id: that row gets class `armed`, ember border and fill, and
  `system.confirmAgain` in place of the kind line. The preview shows the same line (the pane is
  `aria-live`, so it is also announced).
- The confirm toast is removed.

### Keyboard access (`views/settingsView.ts`, `styles/settings.css`)
Import config, background image and app font each become a real `<button>` that calls `click()` on
a hidden file input. Image and font show the chosen file name beside the button. This also removes
the native "Choose File / No file chosen" text (R5).

### Vietnamese labels (`services/i18n.ts`, `resultList.ts`, `searchView.ts`)
- `AppInfo.kind` stays an English identifier. Display goes through `t("kind.<Kind>")`:
  Ứng dụng, Thư mục, Tệp, Hệ thống, Phép tính, Clipboard.
- New keys for the file buttons. Vietnamese `bytes` becomes `byte`.
- Reword `settings.subtitle` ("indexing" to "lập chỉ mục") and `settings.back`
  ("Quay lại launcher" to "Quay lại tìm kiếm").

### Contrast (`styles/variables.css`, `services/config.ts`, `styles/footer.css`)
Brighter text alone cannot reach R6: over white, today's default base gives muted text 1.8:1. The
base gets more opaque and muted text gets lighter.

| Token | default | sky | aurora |
|---|---|---|---|
| `--bg-color` alpha (now .68 / .72 / .75) | .90 | .90 | .90 |
| `--text-muted` | `#a4b897` | `#afcadd` | `#a2ccb7` |
| `--path-color` | `#d4ae6f` (same) | `#ddc08f` | `#dcbd89` |
| Worst computed text ratio | 4.86 | 4.50 | 4.57 |

- `--highlight-selection-bg` becomes
  `color-mix(in srgb, var(--highlight-title-color) 13%, transparent)`, giving R7 with no theme code.
- `applyTheme` sets and clears `--path-color`.
- Remove `opacity: 0.6` from `.footer-credit`.
- Update `DESIGN.md` and its sidecar with the new values.

Computed by compositing the CSS layers over pure white and black; not measured on screen.

## Tests
- `launcher.test.ts`: copy hides (clipboard, calc); failed copy and failed launch stay open and show
  an error; failed launch records no usage; armed row appears and clears on timeout, typing and
  arrow keys; kind label is Vietnamese. Existing tests that assert the success or confirm toast
  change to the new behaviour.
- New `contrast.test.ts`: composites each theme's tokens over white and black and asserts 4.5:1.
- Rust: `launch_app` rejects a missing absolute path. Needs `npm test` with the MSVC linker.

## Order (one PR each)
1. Copy and launch (R1, R2). 2. Armed command (R3). 3. Keyboard and labels (R4, R5).
4. Contrast (R6, R7).

## Concerns
1. **Less glass.** Alpha .90 leaves little of the desktop visible. The alternative, .85, needs muted
   text `#b4c5aa` or lighter, close to body text, which flattens hierarchy. Recommended: .90.
2. **No "Copied" confirmation** once the window hides. Recommended: accept; hiding is the signal.
3. **R6 does not cover** custom text colour or a background image; both are the user's choice.
4. **Launch check is shallow.** A shortcut whose target was removed still exists; Windows shows its
   own dialog for that.
5. **"Clipboard"** stays as a loanword in Vietnamese, matching the current mode badge.
6. **Borders** stay below 3:1 non-text contrast; the intent covers text only.

## Manual verification
In `npm run tauri dev`: copy from `@c` and `=`, then paste elsewhere; open a deleted file from `@f`;
arm Restart and wait 3 s (do not confirm); tab through Settings and import a config; view all three
themes over a white window.
