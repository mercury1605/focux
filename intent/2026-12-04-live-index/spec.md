# Spec: Keep the folder and file index up to date

Source: `intent.md` in this folder (accepted 2026-12-04).

## Current behavior (for reference)
- `folders.rs` and `files.rs` each hold a `fast` and a `full` `Index<T>` (`index.rs`).
- `ensure_indexing` runs on every `@d`/`@f` search. It starts a scan only when the index is
  `Idle`; once `Ready` it never scans again. Only `reset` (index option change) returns it to `Idle`.
- Entries are sorted newest first (`modified_unix` desc) and capped at `max_entries`; the fast
  scan is limited to `max_depth` below each root.
- `rank_entries` filters and ranks entries; `search_*` returns up to 200 results.

## Requirements
- R1. **Live tier.** Changes under the live roots (below) reach both fast indexes (folders and
  files) within about 2 seconds of the change, while that index is `Ready`.
- R2. Live roots: Desktop, Documents, Downloads, Pictures, Videos, Music (from `UserDirs`), and
  `OneDrive`, `Dev`, `Projects`, `Workspace`, `Source` under the home directory if they exist.
  Not the home directory itself, not whole drives.
- R3. Changes are ignored when any path component below the live root is in
  `EXCLUDED_DIR_NAMES`, or when the item is deeper than `max_depth` below its live root.
- R4. **Stale tier.** On a search, a `Ready` index older than 10 minutes (fast) or 30 minutes
  (full) starts a background rescan. Results keep coming from the old entries until the rescan
  publishes. At most one scan per index at a time.
- R5. **Deleted items.** `search_folders` and `search_files` drop results whose path no longer
  exists, after ranking and before returning.
- R6. If live updates are missed (watcher overflow, too many changes, watcher error), the fast
  indexes are marked stale so the next search rescans them (R4).
- R7. Index option changes keep resetting both indexes, as today.
- R8. If the watcher cannot start, the app still works: indexes behave as in R4 and R5 only.

## Design

### 1. `index.rs`: refresh and live edits
Add a scan timestamp to `State`, and three methods:

```rust
struct State<T> {
    status: Status,
    entries: Vec<T>,
    scanned_at: Option<Instant>, // set by publish; None = stale
}

/// Like `begin`, but also claims a rescan of a `Ready` index older than `max_age`.
/// A rescan keeps the current entries visible until it publishes.
pub fn begin_or_refresh(&self, max_age: Duration, seed: impl FnOnce() -> Vec<T>) -> Option<u64>;

/// Edits the entries of a `Ready` index; does nothing otherwise. Returns whether it ran.
pub fn update(&self, f: impl FnOnce(&mut Vec<T>)) -> bool;

/// Makes the next `begin_or_refresh` rescan a `Ready` index regardless of its age.
pub fn mark_stale(&self);
```

- `begin_or_refresh`: `Idle` behaves like `begin` today. `Ready` with `scanned_at` missing or
  older than `max_age` moves to `Building` without touching entries or the generation, and
  returns the current generation. `Building` returns `None`.
- `publish` sets `scanned_at = Some(Instant::now())`. `reset` clears it.
- `begin` is replaced by `begin_or_refresh` in both callers; existing tests move to the new name.
- `update` runs only in `Ready`. During `Building` the coming publish replaces the entries anyway.
- Shared by both modules (added during implementation, so the edit logic is written once):
  `Entry` trait (key and modified time), `Change { path, created }`, `live_depth` (R3 checks) and
  `merge_changes` (remove with children, replace, insert newest-first, cap).

### 2. `folders.rs` and `files.rs`
- `ensure_indexing(full)` calls `begin_or_refresh(max_age, seed)` with
  `FAST_MAX_AGE = 10 min` / `FULL_MAX_AGE = 30 min`.
- New `pub fn apply_changes(paths: &[PathBuf])` per module, and `pub fn mark_stale()` (fast index
  only). For each path, after the R3 checks, it reconciles that path with the disk:
  - Path exists and is of this module's kind (dir for folders, file for files): insert or replace
    its entry.
  - Path exists and is a directory (new or renamed-in folder): also walk it with the existing
    `collect_*_entries` (remaining depth, excluded names) and insert what it finds.
  - Path does not exist: remove the entry with that `path_lower` and every entry under
    `path_lower + "\\"` (a deleted or renamed-away folder takes its contents with it).
- Insert keeps the newest-first order (`partition_point` on `modified_unix`) and truncates to
  `max_entries`, dropping the oldest. A live item is new, so it lands near the front.
- R5: after `rank_entries`, `retain(|r| Path::new(&r.path).exists())`. Up to 200 metadata calls
  per keystroke on local disks; ranking already takes longer on a 25k index.

### 3. New `system/watch.rs`
```rust
pub fn start_index_watcher(); // called from lib.rs setup, next to start_clipboard_watcher()
```
- Uses `notify` directly (`recommended_watcher`, `ReadDirectoryChangesW` on Windows) and batches
  events itself: after the first event it collects for 1 second, then applies the batch. Each
  live root is watched with `RecursiveMode::Recursive`; a root that fails to watch is logged and
  skipped. Nested roots (Documents inside OneDrive) keep only the outer one.
- *Changed during implementation:* the spec first named `notify-debouncer-mini`, which reports
  only paths. Telling a new folder (walk its contents) from a modified one (do not walk) needs the
  event kind: `Create`, or rename `To`/`Both` target, marks a path as created. Checked on Windows:
  creating, renaming and deleting a folder yield `Create(Folder)`, `Modify(Name(From))` +
  `Modify(Name(To))` and `Remove(Any)`; a folder whose child changes yields `Modify(Any)`.
- Batch handling:
  - Events: dedupe paths; if more than 2 000 in one batch, call `mark_stale()` on both
    modules instead of applying (a build or unzip; one rescan is cheaper than thousands of edits).
    Otherwise `folders::apply_changes` and `files::apply_changes`.
  - An event with the rescan flag, or an error: `mark_stale()` on both modules, log the error.
- The watcher is moved into the batching thread, which lives as long as the app.
- Live roots come from a shared helper. Today `folders.rs` and `files.rs` each have their own
  `user_relevant_roots`; the live root list goes in `watch.rs` only, built from `UserDirs` the
  same way. No merge of the duplicated module code (out of scope).

### 4. Dependencies
- `notify = "9"` (on Windows it uses `ReadDirectoryChangesW`).
- No new `windows` crate features.

### 5. Docs
`CLAUDE.md` architecture list: add `watch` next to `index` (keeps the fast folder/file indexes
current).

## Areas of concern
1. **Events during a scan are lost until the next refresh.** `update` ignores `Building`. A file
   created after the scan walked past its folder but before `publish` is missing for up to
   10 minutes (or until the next live event touches it). Accepted: the window is the scan
   duration (seconds on the fast index), and R5 still hides deletions. Applying events to the
   in-progress scan would need a second buffer; not worth it now.
2. **Depth is measured from the live root,** while the scan measures it from whichever fast root
   reached the item first (the home directory is also a fast root). An item can be just within
   depth for one and just outside for the other. Effect: rare, an item a few levels deep appears
   live but disappears after a refresh, or the reverse. Accepted.
3. **Truncating to `max_entries` on insert** can drop an old entry the scan had kept. With the
   default 25 000 that entry is the oldest one, the least likely to be searched.
4. **Existence checks on slow drives.** R5 calls `exists()` on up to 200 paths; on a network or
   sleeping USB drive this can stall a search. Full-index results can include such drives. If this
   shows up, cap the check to the results the UI renders. Measured during manual testing.
5. **Burst threshold (2 000 paths/batch)** is a guess; logged when hit so it can be tuned.
6. **New dependency.** `notify` is the de facto Rust file-watching crate (used by cargo-watch,
   rust-analyzer, Tauri's own dev server). Writing `ReadDirectoryChangesW` by hand would mean
   overlapped I/O, buffer parsing and overflow handling ourselves.

## Proof
- Rust unit tests (`index.rs`): refresh claims a stale `Ready` index and keeps entries until
  publish; a fresh `Ready` index is not refreshed; `mark_stale` forces a refresh; `update` is a
  no-op while `Building`/`Idle`; `reset` still outdates a refresh in progress.
- Rust unit tests (`folders.rs`, `files.rs`, temp dirs): `apply_changes` inserts a new file/folder,
  removes a deleted one with its children, picks up the contents of a folder moved in, ignores
  excluded and too-deep paths, keeps newest-first order and the cap. The R5 existence filter is a
  one-line `retain` on the global index and is checked manually, not unit tested.
- Rust unit tests (`watch.rs`): event kinds map to created/not created, rescan flag and errors
  mark the batch missed, collection stops past the limit.
- `npm run check` and `npm test` (Rust tests need the MSVC shell; otherwise CI).
- Manual, `npm run tauri dev`: create, rename and delete a file and a folder on the Desktop and in
  Downloads; each shows in `@f`/`@d` within about 2 s. Delete a file on `D:\`: it disappears from
  results at once (R5). Run `npm install` in a project under a live root: CPU settles, no freeze.
