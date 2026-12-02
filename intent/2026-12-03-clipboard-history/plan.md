# Plan: Reliable clipboard history

Status: accepted.

## Files

| File | Change |
|---|---|
| `src-tauri/Cargo.toml` | `windows` features `Win32_System_DataExchange`, `Win32_System_Memory` |
| `src-tauri/src/system/clipboard.rs` | `Read`, `observe`, `last_sequence`, marker check, `start_clipboard_watcher`; tests |
| `src-tauri/src/lib.rs` | Call `start_clipboard_watcher()` in `setup` |

No changes to commands, the frontend, capabilities or other modules.

## Order of work

1. **Features.** Add the two `windows` features; `npm run check` passes.
2. **Red.** Add `enum Read` and `observe` with today's behavior: it ignores the sequence and calls
   `read` on every poll. `refresh_from_system_clipboard` reads through it (arboard only, no markers
   yet). Add spec tests 1-6. Tests 1 and 4 must fail on their assertions; record the output here.
3. **Green.** `last_sequence` in `ClipboardState`; `observe` returns early on an unchanged sequence
   and stores it unless `Busy`. All tests pass.
4. **Markers.** `read_system`: format ids registered once in a `OnceLock`; exclude check with
   `IsClipboardFormatAvailable`; `CanIncludeInClipboardHistory` read under `OpenClipboard`, closed
   by a drop guard so no error path leaves the clipboard open. `Busy` when open fails.
5. **Start at launch.** `ensure_clipboard_watcher` becomes `pub fn start_clipboard_watcher`, called
   from `setup`; `search_clipboard` keeps its single poll but no longer starts the watcher.
6. **Mutation check.** One at a time: remove the unchanged-sequence return; store the sequence on
   `Busy`; skip nothing on `Excluded`. Each must fail at least one test.

## Existing tests

None change. `push_history` and `push_image` keep their content dedup, which covers R3.

## Proof

- `npm run check`, `npm test`, `npm run build` exit 0; clippy adds no warning.
- Red output of step 2 and mutation results of step 6 reported.
- Live run of the debug build, as listed in the spec (launch, delete, both markers).
  Before it, the user's current clipboard text is saved; afterwards it is put back. If the clipboard
  holds something other than text, I stop and ask before the live run.
- PR into `develop`, CI green. Merging is a separate decision.

## Risks

- **Clipboard left open.** An early return between `OpenClipboard` and `CloseClipboard` would block
  every app's clipboard. A drop guard closes it on all paths.
- **Unsafe code.** `GlobalLock` pointer read only after `GlobalSize >= 4`, unaligned read of 4 bytes,
  unlocked before the guard closes the clipboard.
- **Polling from launch.** If the poller misbehaves, it now affects every session. Rollback: revert
  the fix commit; no stored data or config changes.

## Commits

1. `docs(intent): reliable clipboard history plan` (with plan approval)
2. `fix(clipboard): record from launch, skip deleted and marked entries`

## Results and departures

- Red: tests 1 and 4 failed on their assertions (`assertion failed: texts(&state).is_empty()`);
  the other four passed, as expected.
- Mutation: removing the unchanged-sequence return fails tests 1 and 4; storing the sequence on
  `Busy` fails test 5; recording on `Excluded` fails test 4.
- Not in the spec: a `CanIncludeInClipboardHistory` marker whose value cannot be read is treated as
  "do not record". arboard's `ClipboardOccupied` also maps to `Busy`.
- Live, debug build against the pre-fix build, same script:

  | | Pre-fix | Fixed |
  |---|---|---|
  | A and B copied before the first `@c` | only B | B, A |
  | Delete current B, 2 s later | B back | gone |
  | Copy B again | (B) | B back |
  | Exclude marker / CanInclude=0 | recorded | skipped |
  | CanInclude=1 | recorded | recorded |

  The user's clipboard text was saved and put back (verified equal); its extra browser URL format
  was not restored.
