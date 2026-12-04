# Plan: System commands mode (`@s`)

Source: `intent.md` and `spec.md` in this folder.

## Files that change
1. `src-tauri/src/system/power.rs` (new), `src-tauri/src/system/mod.rs`.
2. `src-tauri/src/commands/app_cmd.rs`, `src-tauri/src/lib.rs`: `run_system_command_cmd`.
3. `src-tauri/Cargo.toml`: `Win32_System_Power`, `Win32_System_Shutdown`.
4. `src/services/systemCommands.ts` (new), `src/services/commands.ts`.
5. `src/views/searchView.ts`, `src/utils/constants.ts`, `src/services/i18n.ts`.
6. `src/tests/launcher.test.ts`.

## Order of work
1. Commit intent, spec, plan.
2. Rust: `power.rs` with the id-check test, command wrapper, registration, features.
3. Frontend: list and search, `runSystemCommand`, mode wiring, arming logic, i18n.
4. Tests (Vitest) for the cases in spec "Proof".
5. `npm run check`, `npm test`; manual Lock and Empty Recycle Bin.
6. PR into `develop`. Branch is stacked on `feat/calculator` (#19) since both add a prefix mode to
   the same code; the PR targets `feat/calculator` until #19 merges.

## Risks
- Spec concerns 1-4.

## Proof
See spec.md "Proof".
