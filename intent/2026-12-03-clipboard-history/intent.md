# Intent: Reliable clipboard history
Author: ThuyNguyen. Status: accepted.

## Problem
`@c` shows a clipboard history that Focux records itself, by polling the system clipboard.
Three things go wrong today:

1. **Late start.** Polling starts at the first `@c` search, so anything copied after launch but
   before that search is never recorded.
2. **Deleted entry returns.** Deleting the entry that is still on the clipboard brings it back on
   the next poll (within 0.45 s), because the poller only compares with the newest entry in history.
3. **Secrets are recorded.** Password managers mark copied secrets so that clipboard tools skip
   them. Windows' own history (Win+V) respects these markers; Focux records the secrets anyway
   and shows them in `@c`.

Affected: anyone who uses `@c`.

## Proposed outcome
- History records from app launch, with or without an `@c` search.
- A deleted entry stays deleted until different content is copied. Copying the same content again
  later records it again.
- Content carrying the Windows "exclude from monitoring" or "do not add to history" markers is
  never recorded.
- History stays in memory only and clears on restart, as today.

## Affected areas
- `src-tauri/src/system/clipboard.rs`: polling start, change detection, marker check.
- `src-tauri/src/lib.rs`: start polling in `setup`.
- `src-tauri/Cargo.toml`: possibly extra `windows` crate features for the clipboard format API.

## Constraints
- Windows only. No new crates.
- Nothing from the clipboard is written to disk.
- Polling interval, history size (100) and the 64 MB image budget stay as they are.
- `@c` search, copy and delete commands keep their API.

## Out of scope
- Saving history across restarts (decided 2026-12-03: memory only).
- Copying an older entry adds it again at the top as a new entry instead of moving it. Existing
  behavior, unchanged.
- Event-based clipboard listening instead of polling.

## Open questions
None. Decided 2026-12-03: memory only; skip content with the Windows markers.
