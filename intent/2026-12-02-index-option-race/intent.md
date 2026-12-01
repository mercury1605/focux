# Intent: Index options must not be overridden by an outdated scan
Author: ThuyNguyen. Status: accepted.

## Problem
Saving settings resets the folder and file indexes (`set_folder_index_options`,
`set_file_index_options`), but a background scan already running is not cancelled or tracked:

1. The old scan finishes, stores results built with the old depth/limit and marks the index ready.
   The new options are then ignored until settings are saved again or the app restarts.
2. The reset also clears the "indexing" flag, so a second scan can start alongside the first.
   Whichever finishes last wins, and disk work is doubled.
3. The old scan clears the "indexing" flag when it ends, even if the newer scan still runs.

All four indexes are affected: folders and files, fast and full (`!`). Full drive scans are slow,
so their window is the widest. Found by code reading; not yet reproduced.

Affected: users who change index depth/limit, or save any setting, while a scan is running.

## Proposed outcome
- After options are saved, results from a scan started earlier never appear as the finished index.
- The next search after saving leads to an index built with the new options.
- An outdated scan finishing does not affect the state of a newer one.
- A regression test reproduces each of the three cases above and fails on the current code.

## Affected areas
`src-tauri/src/system/folders.rs`, `src-tauri/src/system/files.rs`.

## Constraints
- Search stays responsive: no waiting for a running scan, seed results still shown immediately.
- Tests must be deterministic (no sleeps, no scanning real drives).
- No new dependencies, commands or permissions.

## Out of scope
- Bugs 7-10.
- Merging the duplicated folder and file indexing code beyond what the fix needs.
- Refreshing the index when files change on disk.

## Decisions
1. Should an outdated scan stop early, or run to its end and have its result discarded?
   Stopping early avoids doubled disk work. Decided: stop early.
2. Should saving settings keep the index when depth and limit did not change? Today every save,
   even a theme change, throws it away and forces a rescan. Decided: keep it.
