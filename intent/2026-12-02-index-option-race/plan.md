# Plan: Index options must not be overridden by an outdated scan

Status: accepted.

## Files

| File | Change |
|---|---|
| `src-tauri/src/system/index.rs` | New: `Index<T>` (`begin`, `is_current`, `publish`, `reset`, `read`) and tests |
| `src-tauri/src/system/mod.rs` | Register `index` |
| `src-tauri/src/system/folders.rs` | Replace 2 caches, 4 flags, 2 option locks; `keep_going` in collecting; tests |
| `src-tauri/src/system/files.rs` | Same |
| `CLAUDE.md` | List the new module |

No changes to commands, `lib.rs`, the frontend, `Cargo.toml` or permissions.

## Order of work

1. **Red, core.** Add `index.rs` with today's semantics behind the new API: `publish` always stores and
   sets ready, `reset` clears the flags without a generation bump. Add spec tests 1, 2, 3 and 6.
   Tests 1 and 2 must fail on their assertions; record the output here.
2. **Green, core.** Generation check under the write lock. All core tests pass.
3. **Red, folders.** Move `folders.rs` to two `Index<FolderEntry>` statics and one `IndexOptions` lock,
   still resetting on every call and ignoring `keep_going`. Add tests 4 and 5; both must fail.
4. **Green, folders.** Stop collecting when `keep_going` is false; skip the reset when the clamped
   options are unchanged.
5. **Files.** Repeat 3 and 4.
6. **Race through the real module code.** For folders and files: begin a scan, change options, publish
   the old result through the same function the thread uses, then assert search does not return it
   and a new scan can begin. Uses a local instance, not the process-wide statics.
7. **Mutation check.** Temporarily remove, one at a time: the generation check in `publish`, the bump
   in `reset`, the `keep_going` check, the unchanged-options check. Each must fail at least one test.

To make 3-6 testable without shared statics, each module groups its state in one struct
(`fast`, `full`, `options`) with a single static instance; tests create their own.

## Existing tests

The two `set_*_index_options_clamps_values` tests read the option locks directly. The locks go away,
so they are adapted to the new options value with the same inputs and expected numbers.
`collect_*` tests gain the `keep_going` argument only. No other test changes.

## Proof

- `npm run check`, `npm test`, `npm run build` exit 0; clippy adds no warning.
- Red output of steps 1, 3 and 5, and mutation results of step 7, reported.
- Live run of the debug app: change depth during a scan, confirm `@d` results follow the new depth;
  save without changing options, confirm results stay. Settings are restored afterwards.
- PR into `develop`, CI green. Merging is a separate decision.

## Risks

- **Deadlock:** the full index seeds from the fast one. The seed is computed before taking the full
  index's write lock, so two index locks are never held together.
- **Double begin:** the seed is computed outside the lock, so `begin` re-checks `Idle` under it.
- **Slower scans:** one atomic load per entry, negligible next to the file system call.
- **Rollback:** revert the fix commit; no stored data or config format changes.

## Commits

1. `docs(intent): index option race spec` (with spec approval)
2. `docs(intent): index option race plan` (with plan approval)
3. `fix(index): discard scans started before an option change`

## Results and departures

- Red: 4 core tests failed on the old flag logic, then 2 per module without the safeguards.
  Mutation: all 6 removed safeguards made at least one test fail.
- Step order: the folder and file red runs came before both fixes, not one module at a time.
- The module-level race test landed with the module moves, so it was never red on its own; the
  `publish` and `reset` mutations make it fail.
- Live run: options were changed through the Tauri command instead of the Settings screen, so the
  user's config was never written. First run was inconclusive (the old build did not show the bug
  either); the second one compared both builds. Depth 20 scan, changed to depth 1 mid-scan:

  | | Old build | Fixed build |
  |---|---|---|
  | Folders: stale deep results | after 1.9 s | none in 60 s |
  | Files: stale deep results | after 2.4 s | none in 60 s |
  | Unchanged options | index dropped | index kept |

  Full (`!`) indexes are covered by unit tests only.
