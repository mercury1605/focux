# Intent: System commands mode (`@s`)
Author: ThuyNguyen. Status: accepted.

## Problem
Locking the PC, sleeping, restarting or emptying the Recycle Bin needs the Start menu, a key
combination the user has to remember, or the mouse. A keyboard-first launcher should do these from
the same input (Product Principles 1 and 3).

Affected: everyone.

## Proposed outcome
- `@s` lists system commands, filtered as the user types (by the name in the current language, and
  by the English name in both languages):
  Lock, Sleep, Restart, Shut down, Sign out, Empty Recycle Bin.
- Lock and Sleep run on Enter and hide the launcher.
- Restart, Shut down, Sign out and Empty Recycle Bin need a second Enter within 3 seconds. After the
  first Enter the row and the preview say "Press Enter again to confirm". Moving the selection,
  typing, Esc, or waiting cancels it.
- If a command fails, a toast says so and the launcher stays open.
- Mode badge, placeholder, tips and command names exist in English and Vietnamese.

## Affected areas
- Rust: new `system/power.rs` (run one command by id), `commands/app_cmd.rs`, `lib.rs`,
  `Cargo.toml` (`windows` crate features).
- Frontend: `views/searchView.ts`, `services/commands.ts`, `services/i18n.ts`, `utils/constants.ts`.

## Constraints
- The backend accepts only a fixed set of command ids, never a program name or arguments.
- No Tauri capability is widened, no admin rights, no new dependency.
- Restart, Shut down and Sign out close other apps; the confirmation must not be skippable by a
  held or repeated Enter key.

## Out of scope
- Hibernate, switch user, scheduled shutdown, custom user commands.
- A setting to turn the confirmation off.

## Decisions
Decided 2026-12-05: prefix `@s`; confirmation by a second Enter within 3 seconds for the four
commands that close apps or delete data.
