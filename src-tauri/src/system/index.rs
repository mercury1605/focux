use icu_normalizer::ComposingNormalizer;
use std::cmp::Reverse;
use std::collections::{HashSet, VecDeque};
use std::fs::{self, DirEntry, ReadDir};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IndexOptions {
    pub max_depth: usize,
    pub max_entries: usize,
}

impl IndexOptions {
    const MAX_ENTRIES: usize = 200_000;
    pub const DEFAULT: Self = Self {
        max_depth: 6,
        max_entries: 25_000,
    };

    pub fn clamped(max_depth: usize, max_entries: usize) -> Self {
        Self {
            max_depth: max_depth.clamp(1, 20),
            max_entries: max_entries.clamp(2_000, Self::MAX_ENTRIES),
        }
    }

    /// Limit of the full scan. It covers far more than the fast one, and with the same limit it
    /// would miss files that the fast scan finds.
    pub fn full_max_entries(&self) -> usize {
        (self.max_entries * 4).min(Self::MAX_ENTRIES)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Building,
    Ready,
}

struct State<T> {
    status: Status,
    entries: Vec<T>,
    /// Set by `publish`; `None` makes a `Ready` index due for a rescan.
    scanned_at: Option<Instant>,
}

/// Most matches a search checks for deleted items: each check is a disk access, and on a drive that
/// does not answer it is slow. If more than this many better matches are gone, the rest is missed.
pub const MAX_CHECKED: usize = 2_000;

/// The form in which names, paths and queries are compared: lowercase, with accents composed. The
/// same accented letter can be stored as one character or as a letter and separate accents.
pub fn search_key(text: &str) -> String {
    let lower = text.to_lowercase();
    ComposingNormalizer::new_nfc().normalize(&lower).into_owned()
}

/// An index entry that live changes can find by path and keep in newest-first order.
pub trait Entry {
    /// `search_key` of the full path.
    fn key(&self) -> &str;
    fn modified_unix(&self) -> u64;
}

/// Entries produced by a background scan. Each scan holds the generation it started with;
/// `reset` bumps it, so a scan started earlier can neither publish nor affect a newer one.
pub struct Index<T> {
    /// Only changes under the `state` write lock.
    generation: AtomicU64,
    state: RwLock<State<T>>,
}

impl<T> Index<T> {
    pub const fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
            state: RwLock::new(State {
                status: Status::Idle,
                entries: Vec::new(),
                scanned_at: None,
            }),
        }
    }

    /// Claims the next scan, or returns `None` if one is running or the index is fresh.
    /// An `Idle` index gets a first scan: `seed` runs without the lock held and provides the
    /// entries shown until it publishes. A `Ready` index older than `max_age` (or marked stale)
    /// gets a rescan that keeps the current entries visible until it publishes.
    pub fn begin_or_refresh(
        &self,
        max_age: Duration,
        seed: impl FnOnce() -> Vec<T>,
    ) -> Option<u64> {
        let due = |state: &State<T>| match state.status {
            Status::Idle => true,
            Status::Building => false,
            Status::Ready => state.scanned_at.is_none_or(|at| at.elapsed() >= max_age),
        };
        let first = {
            let state = self.state.read().ok()?;
            if !due(&state) {
                return None;
            }
            state.status == Status::Idle
        };
        let seed = if first { seed() } else { Vec::new() };

        let mut state = self.state.write().ok()?;
        if !due(&state) {
            return None;
        }
        if state.status == Status::Idle && state.entries.is_empty() {
            state.entries = seed;
        }
        state.status = Status::Building;
        Some(self.generation.load(Ordering::Acquire))
    }

    pub fn is_current(&self, generation: u64) -> bool {
        self.generation.load(Ordering::Acquire) == generation
    }

    /// Stores the result of a scan unless a reset has outdated it.
    pub fn publish(&self, generation: u64, entries: Vec<T>) -> bool {
        let Ok(mut state) = self.state.write() else {
            return false;
        };
        if !self.is_current(generation) {
            return false;
        }
        state.entries = entries;
        state.status = Status::Ready;
        state.scanned_at = Some(Instant::now());
        true
    }

    /// Edits the entries of a `Ready` index. Does nothing while `Idle` or `Building`: the coming
    /// scan publishes newer entries anyway. Returns whether `f` ran.
    pub fn update(&self, f: impl FnOnce(&mut Vec<T>)) -> bool {
        let Ok(mut state) = self.state.write() else {
            return false;
        };
        if state.status != Status::Ready {
            return false;
        }
        f(&mut state.entries);
        true
    }

    /// Makes the next `begin_or_refresh` rescan a `Ready` index whatever its age.
    pub fn mark_stale(&self) {
        if let Ok(mut state) = self.state.write() {
            state.scanned_at = None;
        }
    }

    pub fn reset(&self) -> Result<(), String> {
        let mut state = self.state.write().map_err(|_| "index lock poisoned")?;
        self.generation.fetch_add(1, Ordering::AcqRel);
        state.entries.clear();
        state.status = Status::Idle;
        state.scanned_at = None;
        Ok(())
    }

    /// Read access to the entries; never waits for a running scan.
    pub fn read<R>(&self, f: impl FnOnce(&[T]) -> R) -> Result<R, String> {
        self.read_with_status(f).map(|(result, _)| result)
    }

    /// Like `read`, and says whether a scan is running. Both come from one lock: a scan that ends
    /// in between must not make outdated entries look final.
    pub fn read_with_status<R>(&self, f: impl FnOnce(&[T]) -> R) -> Result<(R, bool), String> {
        let state = self.state.read().map_err(|_| "index lock poisoned")?;
        Ok((f(&state.entries), state.status == Status::Building))
    }
}

/// A root being scanned, breadth first.
struct RootScan {
    /// The folder being listed, and the depth of its entries.
    open: Option<(ReadDir, usize)>,
    /// Folders still to list, with their own depth.
    waiting: VecDeque<(PathBuf, usize)>,
    taken: usize,
}

/// Scans `roots` for at most `max_entries` entries, newest first; `to_entry` returns `None` for
/// what the index does not hold. When the limit is too low for everything, each root gets an equal
/// part (what a small root leaves goes to the others) and shallow entries come before deep ones.
/// Depth counts from each root. A root inside another is listed there but scanned only as a root.
/// Links are not followed.
pub fn collect_entries<T: Entry>(
    roots: &[String],
    max_depth: Option<usize>,
    max_entries: usize,
    skip_dir: impl Fn(&str) -> bool,
    to_entry: impl Fn(&DirEntry) -> Option<T>,
    keep_going: impl Fn() -> bool,
) -> Vec<T> {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    let has_contents = |depth: usize| max_depth.is_none_or(|max| depth < max);

    let mut root_paths = HashSet::new();
    let mut scans: Vec<RootScan> = roots
        .iter()
        .map(PathBuf::from)
        .filter(|root| has_contents(0) && root_paths.insert(lower(root)))
        .map(|root| RootScan {
            open: None,
            waiting: VecDeque::from([(root, 0)]),
            taken: 0,
        })
        .collect();
    let mut entries = Vec::new();

    while entries.len() < max_entries && keep_going() {
        // The turn changes after every entry, not every folder: one folder can exceed the limit.
        let Some(scan) = scans
            .iter_mut()
            .filter(|s| s.open.is_some() || !s.waiting.is_empty())
            .min_by_key(|s| s.taken)
        else {
            break;
        };
        let Some((listing, depth)) = &mut scan.open else {
            if let Some((dir, depth)) = scan.waiting.pop_front() {
                // Missing and unreadable folders are left out.
                scan.open = fs::read_dir(dir).ok().map(|listing| (listing, depth + 1));
            }
            continue;
        };
        let depth = *depth;
        // An error ends the folder too: on a drive that was removed it would repeat forever.
        let Some(Ok(item)) = listing.next() else {
            scan.open = None;
            continue;
        };

        if item.file_type().is_ok_and(|t| t.is_dir()) {
            if item.file_name().to_str().is_none_or(&skip_dir) {
                continue;
            }
            let path = item.path();
            if has_contents(depth) && !root_paths.contains(&lower(&path)) {
                scan.waiting.push_back((path, depth));
            }
        }
        if let Some(entry) = to_entry(&item) {
            entries.push(entry);
            scan.taken += 1;
        }
    }

    entries.sort_by_key(|e| Reverse(e.modified_unix()));
    entries
}

/// A path the file watcher reported. `created`: it was created or renamed into place, so the
/// contents of a folder are new to the index as well.
pub struct Change {
    pub path: PathBuf,
    pub created: bool,
}

/// Depth of `path` below the watched `root`, or `None` if it is outside `root`, deeper than
/// `max_depth`, or inside a folder the scan skips. The last component is not checked: it may
/// be a file, and scans only skip folders by name.
pub fn live_depth(
    root: &Path,
    path: &Path,
    max_depth: usize,
    skip_dir: impl Fn(&str) -> bool,
) -> Option<usize> {
    let names = path
        .strip_prefix(root)
        .ok()?
        .iter()
        .map(|n| n.to_str())
        .collect::<Option<Vec<_>>>()?;
    let (_, parents) = names.split_last()?;
    if names.len() > max_depth || parents.iter().any(|n| skip_dir(n)) {
        return None;
    }
    Some(names.len())
}

/// Applies live changes to newest-first `entries`: drops every entry at or below a `removed`
/// path, replaces entries that share a key with `added`, inserts `added` in order and keeps at
/// most `max_entries`, dropping the oldest.
pub fn merge_changes<T: Entry>(
    entries: &mut Vec<T>,
    removed: &[String],
    added: Vec<T>,
    max_entries: usize,
) {
    let mut added_keys = HashSet::new();
    let added: Vec<T> = added
        .into_iter()
        .filter(|e| added_keys.insert(e.key().to_string()))
        .collect();
    let removed: HashSet<&str> = removed.iter().map(String::as_str).collect();

    // Runs under the index lock: the cost per entry must not grow with the number of changes.
    entries.retain(|e| {
        let key = e.key();
        let mut parents = key.match_indices('\\').map(|(end, _)| &key[..end]);
        !added_keys.contains(key)
            && !removed.contains(key)
            && !parents.any(|dir| removed.contains(dir))
    });
    entries.extend(added);
    // Stable: of entries with the same date, the added ones come last.
    entries.sort_by_key(|e| Reverse(e.modified_unix()));
    entries.truncate(max_entries);
}

/// "Tấn" in the three ways Unicode can write it: composed, decomposed, and with a separate tone mark.
#[cfg(test)]
pub const SPELLINGS: [&str; 3] = ["T\u{1ea5}n", "Ta\u{302}\u{301}n", "T\u{e2}\u{301}n"];

#[cfg(test)]
mod tests {
    use super::*;

    const AGE: Duration = Duration::from_secs(600);

    fn begin(index: &Index<u8>) -> Option<u64> {
        index.begin_or_refresh(AGE, Vec::new)
    }

    fn entries(index: &Index<u8>) -> Vec<u8> {
        index.read(|e| e.to_vec()).unwrap()
    }

    #[test]
    fn full_scan_limit_is_higher_but_bounded() {
        let full = |max_entries| IndexOptions::clamped(6, max_entries).full_max_entries();
        assert_eq!(IndexOptions::DEFAULT.full_max_entries(), 100_000);
        assert_eq!(full(2_000), 8_000);
        assert_eq!(full(60_000), 200_000);
        assert_eq!(full(usize::MAX), 200_000);
    }

    #[test]
    fn scan_started_before_reset_cannot_publish() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();

        assert!(!index.publish(old, vec![1]));
        assert!(entries(&index).is_empty());
        assert!(begin(&index).is_some(), "index must not be marked ready");
    }

    #[test]
    fn outdated_publish_leaves_the_newer_scan_untouched() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();
        let new = begin(&index).unwrap();

        index.publish(old, vec![1]);
        assert!(entries(&index).is_empty());
        assert_eq!(begin(&index), None, "newer scan must still be running");
        assert!(index.publish(new, vec![2]));
        assert_eq!(entries(&index), [2]);
    }

    #[test]
    fn newer_result_survives_a_late_outdated_publish() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();
        let new = begin(&index).unwrap();

        index.publish(new, vec![2]);
        index.publish(old, vec![1]);
        assert_eq!(entries(&index), [2]);
    }

    #[test]
    fn reset_outdates_the_running_scan() {
        let index: Index<u8> = Index::new();
        let old = begin(&index).unwrap();
        assert!(index.is_current(old));
        index.reset().unwrap();
        assert!(!index.is_current(old));
    }

    #[test]
    fn only_one_scan_while_fresh() {
        let index = Index::new();
        let generation = begin(&index).unwrap();
        assert_eq!(begin(&index), None);
        index.publish(generation, vec![1]);
        assert_eq!(begin(&index), None);
        index.reset().unwrap();
        assert!(begin(&index).is_some());
    }

    #[test]
    fn seed_is_readable_while_building() {
        let index = Index::new();
        let generation = index.begin_or_refresh(AGE, || vec![7]).unwrap();
        assert_eq!(entries(&index), [7]);
        index.publish(generation, vec![1, 2]);
        assert_eq!(entries(&index), [1, 2]);
    }

    #[test]
    fn a_scan_claimed_during_seeding_wins() {
        let index = Index::new();
        let outer = index.begin_or_refresh(AGE, || {
            index.begin_or_refresh(AGE, || vec![1]).unwrap();
            vec![2]
        });
        assert_eq!(outer, None);
        assert_eq!(entries(&index), [1]);
    }

    fn ready(entries: Vec<u8>) -> Index<u8> {
        let index = Index::new();
        let generation = begin(&index).unwrap();
        index.publish(generation, entries);
        index
    }

    #[test]
    fn stale_index_is_rescanned_and_keeps_entries_until_publish() {
        let index = ready(vec![1]);
        let generation = index
            .begin_or_refresh(Duration::ZERO, || panic!("a rescan must not seed"))
            .unwrap();
        assert_eq!(entries(&index), [1], "old entries stay visible");
        assert_eq!(begin(&index), None, "one scan at a time");
        assert!(index.publish(generation, vec![2]));
        assert_eq!(entries(&index), [2]);
        assert_eq!(begin(&index), None, "fresh again");
    }

    #[test]
    fn mark_stale_forces_a_rescan() {
        let index = ready(vec![1]);
        assert_eq!(begin(&index), None);
        index.mark_stale();
        assert!(begin(&index).is_some());
        assert_eq!(entries(&index), [1]);
    }

    #[test]
    fn reset_outdates_a_rescan() {
        let index = ready(vec![1]);
        index.mark_stale();
        let rescan = begin(&index).unwrap();
        index.reset().unwrap();
        assert!(!index.publish(rescan, vec![2]));
        assert!(entries(&index).is_empty());
    }

    #[test]
    fn status_says_whether_a_scan_is_running() {
        let index = Index::new();
        let scanning = |index: &Index<u8>| index.read_with_status(|_| ()).unwrap().1;

        let first = begin(&index).unwrap();
        assert!(scanning(&index));
        index.publish(first, vec![1]);
        assert!(!scanning(&index));

        index.mark_stale();
        begin(&index).unwrap();
        assert_eq!(
            index.read_with_status(|e| e.to_vec()).unwrap(),
            (vec![1], true)
        );
        index.reset().unwrap();
        assert!(!scanning(&index));
    }

    #[test]
    fn update_only_runs_on_a_ready_index() {
        let index: Index<u8> = Index::new();
        assert!(!index.update(|e| e.push(1)), "idle");
        let generation = begin(&index).unwrap();
        assert!(!index.update(|e| e.push(1)), "building");
        index.publish(generation, vec![2]);
        assert!(index.update(|e| e.push(3)));
        assert_eq!(entries(&index), [2, 3]);
    }

    #[derive(Debug, PartialEq)]
    struct E(&'static str, u64);

    impl Entry for E {
        fn key(&self) -> &str {
            self.0
        }
        fn modified_unix(&self) -> u64 {
            self.1
        }
    }

    #[test]
    fn live_depth_checks_root_depth_and_skipped_parents() {
        let root = Path::new(r"C:\u\Desktop");
        let skip = |n: &str| n == "node_modules";
        let depth = |p: &str, max| live_depth(root, Path::new(p), max, skip);
        assert_eq!(depth(r"C:\u\Desktop\a\b.txt", 6), Some(2));
        assert_eq!(
            depth(r"C:\u\Desktop\node_modules", 6),
            Some(1),
            "checked by caller"
        );
        assert_eq!(depth(r"C:\u\Desktop\node_modules\x.js", 6), None);
        assert_eq!(depth(r"C:\u\Desktop\a\b.txt", 1), None, "too deep");
        assert_eq!(depth(r"C:\u\Desktop", 6), None, "the root itself");
        assert_eq!(depth(r"C:\u\Other\a", 6), None, "outside");
    }

    #[test]
    fn merge_removes_paths_with_their_children_only() {
        let mut entries = vec![
            E("c:\\a\\x", 9),
            E("c:\\a", 8),
            E("c:\\ab", 7),
            E("c:\\b", 6),
        ];
        merge_changes(&mut entries, &["c:\\a".to_string()], Vec::new(), 10);
        assert_eq!(entries, [E("c:\\ab", 7), E("c:\\b", 6)]);
    }

    #[test]
    fn merge_inserts_newest_first_replaces_and_caps() {
        let mut entries = vec![E("c:\\new", 9), E("c:\\mid", 5), E("c:\\old", 1)];
        let added = vec![E("c:\\mid", 7), E("c:\\add", 3), E("c:\\add", 3)];
        merge_changes(&mut entries, &[], added, 3);
        assert_eq!(entries, [E("c:\\new", 9), E("c:\\mid", 7), E("c:\\add", 3)]);
    }

    #[test]
    fn merge_removes_everything_below_a_path_but_not_similar_names() {
        let mut entries = vec![
            E("c:\\a\\b\\y", 9),
            E("c:\\a.txt", 8),
            E("c:\\a\\x", 7),
            E("c:\\ab\\x", 6),
            E("c:\\a", 5),
            E("c:\\ab", 4),
        ];
        let removed = ["c:\\a".to_string(), "c:\\missing".to_string()];
        merge_changes(&mut entries, &removed, Vec::new(), 10);
        assert_eq!(
            entries,
            [E("c:\\a.txt", 8), E("c:\\ab\\x", 6), E("c:\\ab", 4)]
        );
    }

    #[test]
    fn merge_puts_added_entries_after_existing_ones_of_the_same_date() {
        let mut entries = vec![E("c:\\new", 9), E("c:\\same", 5), E("c:\\old", 1)];
        let added = vec![E("c:\\z", 5), E("c:\\b", 5), E("c:\\top", 9)];
        merge_changes(&mut entries, &[], added, 10);
        let keys: Vec<&str> = entries.iter().map(|e| e.0).collect();
        assert_eq!(
            keys,
            ["c:\\new", "c:\\top", "c:\\same", "c:\\z", "c:\\b", "c:\\old"]
        );
    }
}
