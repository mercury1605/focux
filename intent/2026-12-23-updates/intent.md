# Intent: Updates from inside Focux
Author: ThuyNguyen. Status: accepted.

## Problem
A new version has to be found, downloaded and installed by hand from GitHub, so people stay on old ones.

## Proposed outcome
- Settings has "Updates": Automatic (default) or Manual, and a "Check for updates" button.
- Automatic: Focux looks for a new version when it starts and once a day while it runs, and downloads it in the
  background. The next time the window is open it says "Focux 0.6.0 is ready. Restart to update."
- Manual: nothing happens until "Check for updates" is pressed.
- When an update is ready, "Restart to update" is in Settings and in the tray menu. Focux closes, updates and starts
  again. It never restarts by itself.
- After the update, the release notes tab shows what changed.

## Affected areas
A new `system/updates.rs`, `tray.rs`, `app_cmd.rs`, `lib.rs`, a new `services/updates.ts`, `config.ts`,
`settingsView.ts`, `main.ts`, `commands.ts`, `i18n.ts`, `tauri.conf.json`, `release.yml`, `PRODUCT.md`, `README.md`.

## Constraints
- The repository becomes public: installed copies must be able to download releases without a login.
- Only updates signed with the project's own key are installed.
- No user data is sent. GitHub sees an ordinary download request.
- A check never delays the window or a search, and a failed automatic check stays silent.
- English and Vietnamese. Everything can be done with the keyboard.

## Out of scope
- Windows code signing (the "unknown publisher" warning on a manual install).
- Beta versions, going back to an older version, progress bars.
