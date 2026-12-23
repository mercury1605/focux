# Focux

A keyboard-first desktop launcher for Windows, built with Tauri 2, Rust, TypeScript and Vite.

Press `Alt + Space`, type, press `Enter`.

## Install

Download the installer (`-setup.exe` or `.msi`) from the [latest release](https://github.com/mercury1605/focux/releases/latest).

## Search Modes

| Input | Mode | `Enter` |
| --- | --- | --- |
| *(text)* | Apps | Launches the app |
| `@f` | Files, with text and image preview | Opens the file |
| `@d` | Folders | Opens the folder |
| `@c` | Clipboard history (text and images) | Copies the entry again |
| `>` | System commands | Runs the command |
| `=` | Calculator | Copies the result |

- **Apps:** fuzzy matching. Apps you launch often and recently rank higher.
- **Files and folders:** common user folders are indexed by default. Add `!` to search all drives, e.g. `@f !report`.
- **Clipboard:** keeps up to 100 entries, in memory only. Content marked as sensitive by the source app is not recorded.
- **System:** Lock, Sleep, Restart, Shut down, Sign out, Empty Recycle Bin. All except Lock and Sleep need a second `Enter` within 3 seconds.
- **Calculator:** `+ - * / % ^` and parentheses, e.g. `=2+3*4`.

## Keyboard Shortcuts

| Keys | Action |
| --- | --- |
| `Alt + Space` | Show or hide the launcher |
| `↑` `↓`, `Tab` / `Shift + Tab` | Move selection |
| `Enter` | Run the selected item |
| `Ctrl + C` | Copy the selected clipboard entry |
| `Ctrl + D` | Delete the selected clipboard entry |
| `Ctrl + S` | Open settings (also `Alt + S` or `Ctrl + ,`, chosen in Settings) |
| `Esc` | Hide the launcher, or leave Settings |

## Settings

- **Advanced:** config import/export, index depth and limit, language (English / Vietnamese), launch with Windows, updates, settings shortcut.
- **Shortcut:** key guide.
- **Release notes:** what changed in this version.

Changes apply at once. "Reset config to default" restores every setting; clipboard history and app ranking are kept.

Config is stored in the app data directory (`com.nguyen.focux`).

## Updates

By default Focux looks for a new version when it starts and once a day, and downloads it in the background. It installs only when you choose "Restart to update", in Settings or in the notification area menu. With "Updates" set to Manual, it looks only when you press "Check for updates".

The check is an ordinary request to GitHub and the only time Focux uses the network. No user data is sent. Versions up to 0.4.0 have to be updated by hand.

## Notification Area

Focux keeps running after it hides. Left-click its icon to open it; right-click for Open, Exit and, when an update is ready, Restart to update. Windows 11 may put the icon behind `^`; drag it out to keep it visible.

## Development

Prerequisites: Node.js 22.12+, Rust stable, and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev     # run the app
npm run check         # type-check TypeScript and Rust
npm test              # check, frontend tests, Rust tests (needs the MSVC linker)
npm run tauri build   # build installers
```

```text
src/                 TypeScript frontend
  views/             search and settings screens
  components/        search bar, result list
  services/          Tauri calls, config, i18n, usage ranking
  utils/             calculator, constants, helpers
  releaseNotes/      notes of the current version, English and Vietnamese
  tests/             Vitest tests
src-tauri/src/       Rust backend
  commands/          Tauri command layer
  system/            apps, files, folders, clipboard, icons, power, config, tray icon, updates, file watcher
```

See [AGENTS.md](AGENTS.md) for architecture and conventions, and [intent/](intent/README.md) for the change workflow.

## License

[MIT](LICENSE). The bundled VT323 font has its own license, the [SIL Open Font License](src/assets/fonts/OFL-VT323.txt).
