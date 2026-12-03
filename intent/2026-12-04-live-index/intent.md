# Intent: Keep the folder and file index up to date
Author: ThuyNguyen. Status: accepted.

## Problem
`@d` and `@f` search an index that is scanned once, at the first search in each mode, and then
never refreshed until the app restarts or the index options change. Two things go wrong:

1. **New items are missing.** A folder or file created after the scan, for example a download or
   a new project folder, cannot be found.
2. **Deleted items still show.** Results can point to folders or files that no longer exist;
   opening one fails.

Focux starts with Windows and stays running, so the index can be hours or days old.

Affected: anyone who uses `@d` or `@f`.

## Proposed outcome
Three tiers, by how often the user creates things in a place:

1. **Live: key user folders.** Desktop, Documents, Downloads, Pictures, Videos, Music, and the
   existing extra home folders (OneDrive, Dev, Projects, Workspace, Source). A folder or file
   created, renamed or deleted there shows up correctly in search within a few seconds.
2. **Refresh when stale: everything else.** The rest of the fast index (the home directory itself,
   non-system drives such as `D:\`) and the full-drive index (`!`). When the user searches and the
   index is older than 10 minutes (fast) or 30 minutes (full), it is rescanned in the background.
   Old results stay visible until the new scan is done. Nothing is rescanned while nobody searches.
3. **Deleted items never show.** In every index, a result whose path no longer exists is hidden
   before it is displayed, even if the index has not caught up yet.

Search stays as fast as today: the window and the first results never wait for a scan.

## Affected areas
- `src-tauri/src/system/index.rs`: shared index state (refresh without clearing, scan age).
- `src-tauri/src/system/folders.rs`, `src-tauri/src/system/files.rs`: roots, scans, search.
- `src-tauri/src/lib.rs`: possibly starting the watcher in `setup`.
- `src-tauri/Cargo.toml`: a file-watching dependency (`notify`) or extra `windows` crate features.

## Constraints
- Windows only. Runs as a normal user: no admin rights, no service.
- Idle cost matters: Focux runs all day in the background. Watching must not keep a CPU core busy
  or grow memory without bound, even during builds or package installs in watched folders.
- Changes inside folders the scan already skips (`EXCLUDED_DIR_NAMES`) are ignored.
- The index options (depth, entry limit) still apply to items added by watching.
- An option change still resets the index (existing behavior from the index option race fix).
- Local only: nothing leaves the machine.

## Out of scope
- Live watching of whole drives or the home directory root.
- NTFS USN change journal (needs admin rights) and Windows Search index (COM, may be disabled,
  does not cover other drives).
- Persisting the index across restarts.
- Merging the duplicated folder and file indexing code, unless the change needs it.
- Apps search (Start Menu and Desktop shortcuts).

## Decisions
Decided 2026-12-04:
- Three tiers as above, instead of watching every fast-index root.
- Staleness limits: 10 minutes for the fast index, 30 minutes for the full index.
- Deleted items: hidden at display time.

## Open questions
None.
