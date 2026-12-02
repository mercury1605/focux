# Spec: Index options must not be overridden by an outdated scan

Status: accepted.

## Requirements

R1. A scan started before an option change never publishes its result.
R2. An outdated scan ending never changes the state of a newer scan.
R3. At most one current scan per index. An outdated scan stops at the next directory entry it visits,
    so overlap with the newer scan is brief.
R4. A search after an option change starts a scan that uses the new depth and limit.
R5. Setting options equal to the current ones (after clamping) keeps the indexes and running scans.
R6. Search never waits for a scan; seed results are shown until the scan publishes.
R7. Ranking, limits, exclusions, the seed and the command API stay as they are.

## Design

New module `system/index.rs`, used by all four indexes instead of one cache and two atomic flags each:

    pub struct Index<T> { generation: AtomicU64, state: RwLock<State<T>> }
    struct State<T> { status: Idle | Building | Ready, entries: Vec<T> }

| Operation | Behavior |
|---|---|
| `begin(seed)` | If `Idle`: set `Building`, fill with the seed if empty, return the generation. Else `None`. |
| `is_current(generation)` | Lock-free check, called by the scan for every entry. |
| `publish(generation, entries)` | Under the write lock: if still current, store and set `Ready`; else do nothing. |
| `reset()` | Under the write lock: bump the generation, clear entries, set `Idle`. |

- The generation check and the store share one write lock, so no reset can slip between them (R1, R2).
- `collect_*_entries` takes a `keep_going: impl Fn() -> bool` and returns when it is false (R3).
- Depth and limit become one `RwLock<IndexOptions>` per module, so a scan never sees a mixed pair.
  They are stored before `reset()`. A scan reads them after `begin()`, so one that saw old options
  always holds an old generation (R4).
- The seed is computed outside the write lock.

## Tests

Deterministic, no sleeps, no real drives; scan steps are called directly instead of on threads.

1. `begin`, `reset`, `publish` with the old generation: nothing stored, index not ready (R1).
2. `begin`, `reset`, `begin`, old `publish`: the new scan is still building and can publish (R2).
3. Second `begin` while building returns `None`; after `reset` it returns a new generation (R3, R4).
4. `collect_*_entries` returns early once `keep_going` is false (R3).
5. Options: changed values reset, equal and equal-after-clamping values do not (R5).
6. Entries stay readable while building (R6).

Tests 1, 2 and 5 are first written against an `Index` that mirrors today's flag logic, and must fail.

## Concerns

- **Shared module:** the intent excludes merging duplicated indexing code beyond what the fix needs.
  Only the scan state is shared; folder and file collecting, seeding and ranking stay separate.
  The alternative is repeating the same subtle locking four times.
- **Manual refresh lost:** with R5, Save no longer rebuilds the index. Only a restart or an actual
  option change does. Accepted with the intent.
- **Early stop is per entry:** a scan blocked inside one slow directory read (network drive) stops
  only after that read returns. Its result is discarded either way.
- **Scan panic:** a panicking scan leaves its index in `Building` until options change or restart.
  Existing behavior, unchanged.
- **Depth does not affect full scans**, yet changing it resets them, as today. Kept for simplicity.
