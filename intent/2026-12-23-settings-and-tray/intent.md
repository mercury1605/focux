# Intent: Settings, tray icon and `>` commands
Author: ThuyNguyen. Status: accepted.

## Problem
- "Export config" saves the file without asking where.
- Changes in Settings are lost unless "Save config" is pressed, and there is no way back to the defaults.
- Focux keeps running after it hides, but nothing shows that it runs. Ending it takes Task Manager.
- `@s` for system commands has to be remembered. `>` is already familiar from the VS Code command palette.
- After an update, the app does not say what changed.

## Proposed outcome
- "Export config" opens the Windows "Save as" dialog.
- Every setting applies as soon as it is changed. "Reset config to default" takes the place of "Save config".
- While Focux runs, its icon is in the notification area. Left-click opens Focux; right-click offers Open and
  Exit, and Exit ends the process.
- Starting Focux while it already runs shows the running one, so there is never a second icon.
- `>` lists the system commands, and `>lock` finds Lock. `@s` is gone.
- Settings has a tab with the release notes of the installed version. It works offline.

## Affected areas
`settingsView.ts`, `config.ts`, `searchView.ts`, `main.ts`, `i18n.ts`, `commands.ts`, `lib.rs`, `app_cmd.rs`, a new
`system/tray.rs`, `release.yml`.

## Constraints
- English and Vietnamese, including the release notes and the tray menu.
- Keyboard first: everything in Settings can be reached and used without a mouse.
- No network calls.

## Out of scope
- Updates (automatic and manual): the next change. It needs the repository to be public first.
- Release notes of older versions: they stay on GitHub.
- Making Windows 11 show the icon outside the `^` overflow: only the user can pin it.
