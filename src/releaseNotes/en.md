# Focux 0.5.0

## Updates from inside Focux

From this version on, Focux can update itself. When a new version is ready, a message tells you, and you restart when it suits you.

- **Automatic** is the default: Focux looks for a new version when it starts, then about once a day.
- **Manual** only looks when you press "Check for updates" in Settings.
- "Restart to update" is in Settings and in the tray menu.
- The check only contacts GitHub. Nothing about you or your files is sent.

## New

- An icon near the clock shows that Focux is running. Click it to open Focux, or right-click it to exit.
- "Release notes" in Settings shows what changed in your version.
- "Export config" lets you choose where to save the file.
- "Reset config to default" replaces "Save config". It asks for a second press.

## Changed

- **System commands now start with `>` instead of `@s`.**
- Settings apply as soon as you change them, so there is nothing to save.
- Starting Focux again opens the copy that is already running.

## Fixed

- `Alt+Space` brings back a minimized window.
- Importing a file that is not a Focux config is refused, and your settings stay as they were.

## Good to know

- The installers are not signed for Windows, so Windows may show a warning.
- If you used the MSI installer, Windows may ask for permission at each update.
