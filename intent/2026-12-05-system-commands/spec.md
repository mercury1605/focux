# Spec: System commands mode (`@s`)

Source: `intent.md` in this folder (accepted 2026-12-05).

## Requirements
- R1. Query starting with `@s` lists the six commands, in a fixed order, filtered by the rest of
  the query (case-insensitive substring of the localized name or the English name).
- R2. Lock and Sleep run on Enter. The launcher hides **before** the command runs (Sleep blocks
  until the PC wakes).
- R3. Restart, Shut down, Sign out, Empty Recycle Bin: the first Enter arms the selected command
  and shows the toast "Press Enter again to confirm". A second Enter on the same command within
  3 s runs it. Arrow/Tab, typing, Esc or the 3 s timeout disarm it. Repeated keydown events from a
  held Enter (`e.repeat`) never confirm.
- R4. Failure: toast "Command failed", launcher stays open. Success of a destructive command:
  launcher hides and resets (as after launching an app).
- R5. Backend accepts exactly the ids `lock`, `sleep`, `restart`, `shutdown`, `signout`,
  `empty-recycle-bin`; anything else is an error and runs nothing.
- R6. All new strings in English and Vietnamese.

## Design

### Rust: `src-tauri/src/system/power.rs` (new)
```rust
pub fn run_system_command(id: &str) -> Result<(), String>
```
| id | Implementation |
| --- | --- |
| `lock` | `LockWorkStation()` (`Win32_System_Shutdown`) |
| `sleep` | `SetSuspendState(false, false, false)` (`Win32_System_Power`); false = sleep, not hibernate |
| `restart` | `%SystemRoot%\System32\shutdown.exe /r /t 0` |
| `shutdown` | `%SystemRoot%\System32\shutdown.exe /s /t 0` |
| `signout` | `%SystemRoot%\System32\shutdown.exe /l` |
| `empty-recycle-bin` | `SHEmptyRecycleBinW(None, None, NOCONFIRMATION \| NOPROGRESSUI \| NOSOUND)` (`Win32_UI_Shell`, already enabled) |

- `shutdown.exe` by full path (from `SystemRoot`, default `C:\Windows`), not `PATH` lookup, and
  its exit status is checked. It needs no privilege adjustment, unlike `ExitWindowsEx`.
- Unknown id: `Err("unknown system command")` before anything runs.
- Exposed as `run_system_command_cmd(id: String)` in `commands/app_cmd.rs`, registered in
  `lib.rs`. App commands need no capability entry; `capabilities/default.json` is unchanged.
- `Cargo.toml`: add `Win32_System_Power`, `Win32_System_Shutdown` to the `windows` features.

### Frontend
- `utils/constants.ts`: `SYSTEM_SEARCH_PREFIX = "@s"`.
- `services/systemCommands.ts` (new): the list `{ id, key, english, confirm }` and
  `searchSystemCommands(query, lang): AppInfo[]`, each item
  `{ name: t(key), path: "", kind: "System", entryId: id }`. `entryId` already means "id of the
  item within its mode" for clipboard entries; no new `AppInfo` field (it mirrors the Rust struct).
- `services/commands.ts`: `runSystemCommand(id)`; unlike `launchApp` it rethrows, so the view can
  report failure.
- `views/searchView.ts`:
  - `system` mode in `detectMode`, `MODE_KEYS`, `searchWithPrefix`.
  - `armed: { id: string; timer: number } | null`. `disarm()` clears it and its timer; called on
    input, Arrow/Tab, Esc/reset, and by the 3 s timer.
  - In `openSelected`, for `kind === "System"`: no confirmation needed, or `armed?.id` equals the
    selected id: disarm, hide (lock/sleep) or run then hide (others), reset. Otherwise arm and
    toast.
  - Keydown: an `Enter` with `e.repeat` on a `System` item is ignored.
- `services/i18n.ts`: placeholder, tips, badge for the mode; six command names;
  `system.confirmAgain`, `system.failed`. Apps tips mention `@s`.

## Areas of concern
1. **Commands cannot be run in tests.** Rust tests cover only the id check; the Win32 calls and
   `shutdown.exe` are verified by hand (Lock, Sleep, Empty Recycle Bin on the dev machine; Restart,
   Shut down, Sign out only by checking the arguments, or at the user's choice).
2. **Empty Recycle Bin when already empty** returns an error HRESULT on some Windows versions.
   Treated as failure for now; if seen in testing, map it to success.
3. **Sleep with hibernation enabled:** `SetSuspendState(false, …)` sleeps; with hybrid sleep the
   system decides. Accepted.
4. **Hide before Sleep/Lock** means a failure toast for them shows only when the launcher is
   opened again; acceptable since both rarely fail.

## Proof
- Rust unit test: unknown and empty ids return the error and run nothing.
- Vitest (launcher): `@s` lists six commands; `@s lo` finds Lock; Vietnamese name filter; Lock runs
  on one Enter and hides; Restart needs two Enters; a held (repeat) Enter does not confirm; Arrow
  disarms; 3 s timeout disarms; backend failure shows the toast and keeps the window.
- `npm run check`, `npm test`.
- Manual: Lock and Empty Recycle Bin from `npm run tauri dev`.
