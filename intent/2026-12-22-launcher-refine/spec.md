# Spec: Launcher refine (broken behaviour)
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
   and `made by mercury` excepted, as are the native background image and font inputs, which the
   redesign removes).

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
almost nothing can fail. Return an error before the spawn when `Path::new(&path).try_exists()` is
`Ok(false)`; a path that cannot be inspected still launches. Every launchable item is a file or folder
path, so the check applies to all modes.

### Armed command (`views/searchView.ts`, `components/resultList.ts`, `styles/content.css`)
- One `disarm()` clears `armedCommand`, its timer and the marking. Arming starts a
  `CONFIRM_WINDOW_MS` timer that calls it. All places that now set `armedCommand = null` use it.
- `renderResultsList` takes the armed id: that row gets class `armed`, ember border and fill, and
  `system.confirmAgain` in place of the kind line. The preview shows the same line (the pane is
  `aria-live`, so it is also announced).
- The confirm toast is removed.

### Keyboard access (`views/settingsView.ts`, `styles/settings.css`)
Import config becomes a real `<button>` that calls `click()` on its hidden file input. The background
image and font inputs are native and already keyboard accessible; the redesign removes them.

### Vietnamese labels (`services/i18n.ts`, `resultList.ts`, `searchView.ts`)
- `AppInfo.kind` stays an English identifier. Display goes through `t("kind.<Kind>")`:
  Ứng dụng, Thư mục, Tệp, Hệ thống, Phép tính, Clipboard.
- Vietnamese `bytes` becomes `byte`.
- Reword `settings.subtitle` ("indexing" to "lập chỉ mục") and `settings.back`
  ("Quay lại launcher" to "Quay lại tìm kiếm").

## Tests
- `launcher.test.ts`: copy hides (clipboard, calc); failed copy and failed launch stay open and show
  an error; failed launch records no usage; armed row appears and clears on timeout, typing and
  arrow keys; kind label is Vietnamese. Existing tests that assert the success or confirm toast
  change to the new behaviour.
- Rust: `launch_app` rejects a missing absolute path. Needs `npm test` with the MSVC linker.

## Order (one PR each)
1. Copy and launch (R1, R2). 2. Armed command (R3). 3. Keyboard and labels (R4, R5).

## Concerns
1. **No "Copied" confirmation** once the window hides. Recommended: accept; hiding is the signal.
2. **Launch check is shallow.** A shortcut whose target was removed still exists; Windows shows its
   own dialog for that.
3. **"Clipboard"** stays as a loanword in Vietnamese, matching the current mode badge.

## Manual verification
In `npm run tauri dev`: copy from `@c` and `=`, then paste elsewhere; open a deleted file from `@f`;
arm Restart and wait 3 s (do not confirm); tab through Settings and import a config.
