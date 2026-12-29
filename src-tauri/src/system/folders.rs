use super::apps::{AppInfo, SearchResults};
use super::index::{
    collect_entries, live_depth, merge_changes, search_key, Change, Entry, Index, IndexOptions,
    MAX_CHECKED,
};
use directories::UserDirs;
use std::fs;
use std::path::Path;
use std::sync::RwLock;
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

const MAX_FOLDER_RESULTS: usize = 200;
const FAST_MAX_AGE: Duration = Duration::from_secs(10 * 60);
const FULL_MAX_AGE: Duration = Duration::from_secs(30 * 60);

const EXCLUDED_DIR_NAMES: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "appdata",
    "$recycle.bin",
    "system volume information",
    "node_modules",
    ".git",
    "target",
    "dist",
    ".next",
    ".cache",
    "venv",
    ".venv",
];

#[derive(Clone, Debug)]
struct FolderEntry {
    name: String,
    path: String,
    name_lower: String,
    path_lower: String,
    modified_unix: u64,
}

impl Entry for FolderEntry {
    fn key(&self) -> &str {
        &self.path_lower
    }
    fn modified_unix(&self) -> u64 {
        self.modified_unix
    }
}

fn folder_entry(path: &Path, metadata: Option<fs::Metadata>) -> Option<FolderEntry> {
    let name = path.file_name()?.to_str()?.to_string();
    let path_string = path.to_string_lossy().to_string();
    Some(FolderEntry {
        name_lower: search_key(&name),
        name,
        path_lower: search_key(&path_string),
        path: path_string,
        modified_unix: metadata.as_ref().map_or(0, modified_unix),
    })
}

fn windows_drive_roots() -> Vec<String> {
    let mut drives = Vec::new();
    for c in b'A'..=b'Z' {
        let root = format!("{}:\\", c as char);
        if Path::new(&root).exists() {
            drives.push(root);
        }
    }
    drives
}

fn user_relevant_roots() -> Vec<String> {
    let mut roots = Vec::<String>::new();

    if let Some(user_dirs) = UserDirs::new() {
        if let Some(home) = user_dirs.home_dir().to_str() {
            roots.push(home.to_string());
        }
        if let Some(desktop) = user_dirs.desktop_dir().and_then(|p| p.to_str()) {
            roots.push(desktop.to_string());
        }
        if let Some(document) = user_dirs.document_dir().and_then(|p| p.to_str()) {
            roots.push(document.to_string());
        }
        if let Some(download) = user_dirs.download_dir().and_then(|p| p.to_str()) {
            roots.push(download.to_string());
        }
        if let Some(picture) = user_dirs.picture_dir().and_then(|p| p.to_str()) {
            roots.push(picture.to_string());
        }
        if let Some(video) = user_dirs.video_dir().and_then(|p| p.to_str()) {
            roots.push(video.to_string());
        }
        if let Some(audio) = user_dirs.audio_dir().and_then(|p| p.to_str()) {
            roots.push(audio.to_string());
        }

        if let Some(home) = user_dirs.home_dir().to_str() {
            let extra = ["OneDrive", "Dev", "Projects", "Workspace", "Source"];
            for name in extra {
                let p = format!("{}\\{}", home, name);
                if Path::new(&p).exists() {
                    roots.push(p);
                }
            }
        }
    }

    // Add non-system drives (e.g. D:, E:) so normal @d search can find user folders there.
    // Keep system drive out of this list because it is already covered by user-known folders.
    let system_drive = std::env::var("SystemDrive")
        .ok()
        .map(|v| v.to_uppercase())
        .unwrap_or_else(|| "C:".to_string());

    for drive in windows_drive_roots() {
        let normalized = drive.trim_end_matches('\\').to_uppercase();
        if normalized != system_drive {
            roots.push(drive);
        }
    }

    roots.sort();
    roots.dedup();
    roots
}

/// The full scan names the user folders too, so that a large system drive cannot crowd them out.
fn scan_roots(full: bool) -> Vec<String> {
    let mut roots = user_relevant_roots();
    if full {
        roots.extend(windows_drive_roots());
        roots.sort();
        roots.dedup();
    }
    roots
}

fn should_skip_dir_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    EXCLUDED_DIR_NAMES.contains(&lower.as_str())
}

fn modified_unix(metadata: &fs::Metadata) -> u64 {
    metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn path_modified_unix(path: &Path) -> u64 {
    path.metadata().map(|m| modified_unix(&m)).unwrap_or(0)
}

fn collect_folder_entries(
    roots: &[String],
    max_depth: Option<usize>,
    max_entries: usize,
    keep_going: impl Fn() -> bool,
) -> Vec<FolderEntry> {
    let to_entry = |item: &fs::DirEntry| {
        item.file_type()
            .is_ok_and(|t| t.is_dir())
            .then(|| folder_entry(&item.path(), item.metadata().ok()))
            .flatten()
    };
    collect_entries(
        roots,
        max_depth,
        max_entries,
        should_skip_dir_name,
        to_entry,
        keep_going,
    )
}

fn seed_common_folders() -> Vec<FolderEntry> {
    let mut seed_paths = Vec::<String>::new();

    if let Some(user_dirs) = UserDirs::new() {
        if let Some(home) = user_dirs.home_dir().to_str() {
            seed_paths.push(home.to_string());
        }
        if let Some(desktop) = user_dirs.desktop_dir().and_then(|p| p.to_str()) {
            seed_paths.push(desktop.to_string());
        }
        if let Some(document) = user_dirs.document_dir().and_then(|p| p.to_str()) {
            seed_paths.push(document.to_string());
        }
        if let Some(download) = user_dirs.download_dir().and_then(|p| p.to_str()) {
            seed_paths.push(download.to_string());
        }
    }

    let mut entries = Vec::new();
    for p in seed_paths {
        let path = Path::new(&p);
        if !path.exists() || !path.is_dir() {
            continue;
        }

        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Folder")
            .to_string();

        let modified_unix = path_modified_unix(path);

        entries.push(FolderEntry {
            name: name.clone(),
            path: p.clone(),
            name_lower: search_key(&name),
            path_lower: search_key(&p),
            modified_unix,
        });
    }

    entries.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    entries
}

struct FolderIndex {
    fast: Index<FolderEntry>,
    full: Index<FolderEntry>,
    options: RwLock<IndexOptions>,
}

static FOLDERS: FolderIndex = FolderIndex::new();

impl FolderIndex {
    const fn new() -> Self {
        Self {
            fast: Index::new(),
            full: Index::new(),
            options: RwLock::new(IndexOptions::DEFAULT),
        }
    }

    fn index(&self, full: bool) -> &Index<FolderEntry> {
        if full {
            &self.full
        } else {
            &self.fast
        }
    }

    fn set_options(&self, max_depth: usize, max_entries: usize) -> Result<(), String> {
        let new = IndexOptions::clamped(max_depth, max_entries);
        let mut options = self
            .options
            .write()
            .map_err(|_| "folder index options lock poisoned")?;

        if *options == new {
            return Ok(());
        }

        // Store before resetting: a scan that read the old options must hold an old generation.
        *options = new;
        self.fast.reset()?;
        self.full.reset()
    }

    fn collect(&self, full: bool, generation: u64, roots: &[String]) -> Vec<FolderEntry> {
        let options = self
            .options
            .read()
            .map(|o| *o)
            .unwrap_or(IndexOptions::DEFAULT);
        let (depth, limit) = if full {
            (None, options.full_max_entries())
        } else {
            (Some(options.max_depth), options.max_entries)
        };

        collect_folder_entries(roots, depth, limit, || {
            self.index(full).is_current(generation)
        })
    }

    fn scan(&self, full: bool, generation: u64, roots: &[String]) {
        let entries = self.collect(full, generation, roots);
        self.index(full).publish(generation, entries);
    }

    fn ensure_indexing(&'static self, full: bool) {
        // Seed quick results so the first query is responsive.
        let max_age = if full { FULL_MAX_AGE } else { FAST_MAX_AGE };
        let generation = self.index(full).begin_or_refresh(max_age, || {
            let fast = if full {
                self.fast
                    .read(|entries| entries.to_vec())
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            if fast.is_empty() {
                seed_common_folders()
            } else {
                fast
            }
        });

        if let Some(generation) = generation {
            thread::spawn(move || {
                self.scan(full, generation, &scan_roots(full));
            });
        }
    }

    fn search(&self, full: bool, q: &str) -> Result<SearchResults, String> {
        let (ranked, scanning) = self
            .index(full)
            .read_with_status(|entries| rank_entries(entries, q, MAX_CHECKED))?;
        // The index may still list folders deleted since the last scan. Checked after the lock is
        // released, so that a slow drive does not hold up the index.
        let items = ranked
            .into_iter()
            .filter(|item| Path::new(&item.path).exists())
            .take(MAX_FOLDER_RESULTS)
            .collect();
        Ok(SearchResults { items, scanning })
    }

    fn apply_changes(&self, root: &Path, changes: &[Change]) {
        let options = self
            .options
            .read()
            .map(|o| *o)
            .unwrap_or(IndexOptions::DEFAULT);
        let mut removed = Vec::new();
        let mut added = Vec::new();

        for change in changes {
            let path = change.path.as_path();
            let Some(depth) = live_depth(root, path, options.max_depth, should_skip_dir_name)
            else {
                continue;
            };
            if !path.exists() {
                removed.push(search_key(&path.to_string_lossy()));
                continue;
            }
            if !path.is_dir() {
                continue;
            }
            let Some(entry) = folder_entry(path, path.metadata().ok()) else {
                continue;
            };
            if should_skip_dir_name(&entry.name) {
                continue;
            }
            added.push(entry);
            if change.created {
                let dir = path.to_string_lossy().to_string();
                let rest = options.max_depth - depth;
                added.extend(collect_folder_entries(
                    &[dir],
                    Some(rest),
                    options.max_entries,
                    || true,
                ));
            }
        }

        if !removed.is_empty() || !added.is_empty() {
            self.fast
                .update(|entries| merge_changes(entries, &removed, added, options.max_entries));
        }
    }
}

/// Applies changes the file watcher saw under `root` to the fast index (see `watch.rs`).
pub fn apply_changes(root: &Path, changes: &[Change]) {
    FOLDERS.apply_changes(root, changes);
}

/// Makes the next fast search rescan, after the watcher missed changes.
pub fn mark_stale() {
    FOLDERS.fast.mark_stale();
}

pub fn set_folder_index_options(max_depth: usize, max_entries: usize) -> Result<bool, String> {
    FOLDERS.set_options(max_depth, max_entries)?;
    Ok(true)
}

fn match_rank(entry: &FolderEntry, query_lower: &str, child_marker: &str) -> u8 {
    if entry.name_lower == query_lower {
        return 0;
    }

    if entry.name_lower.starts_with(query_lower) {
        return 1;
    }

    if entry.name_lower.contains(query_lower) {
        return 2;
    }

    // Child folders of an exact-name folder (e.g. "...\focux\src") are intentionally lower priority.
    if entry.path_lower.contains(child_marker) {
        return 4;
    }

    if entry.path_lower.contains(query_lower) {
        return 3;
    }

    5
}

/// Splits the `!` full-scan marker from the search term, returned as a `search_key`.
fn parse_query(query: &str) -> (bool, String) {
    let raw = query.trim();
    let term = search_key(raw.trim_start_matches('!').trim());
    (raw.starts_with('!'), term)
}

fn rank_entries(entries: &[FolderEntry], q: &str, limit: usize) -> Vec<AppInfo> {
    let mut matches: Vec<&FolderEntry> = entries
        .iter()
        .filter(|entry| {
            q.is_empty() || entry.name_lower.contains(q) || entry.path_lower.contains(q)
        })
        .collect();

    if !q.is_empty() {
        let child_marker = format!("\\{}\\", q);
        matches.sort_by(|a, b| {
            let rank_a = match_rank(a, q, &child_marker);
            let rank_b = match_rank(b, q, &child_marker);

            rank_a
                .cmp(&rank_b)
                .then_with(|| b.modified_unix.cmp(&a.modified_unix))
        });
    }

    matches
        .into_iter()
        .take(limit)
        .map(|entry| AppInfo {
            name: entry.name.clone(),
            path: entry.path.clone(),
            kind: "Folder".to_string(),
            icon: None,
            size_bytes: None,
            entry_id: None,
            char_count: None,
            clipboard_text: None,
            clipboard_image_data_url: None,
            clipboard_type: None,
        })
        .collect()
}

pub fn search_folders(query: &str) -> Result<SearchResults, String> {
    let (is_full_scan, q) = parse_query(query);

    FOLDERS.ensure_indexing(is_full_scan);
    FOLDERS.search(is_full_scan, &q)
}

#[cfg(test)]
mod tests {
    use super::super::index::SPELLINGS;
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_test_dir(prefix: &str) -> String {
        let uniq = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("{}_{}", prefix, uniq));
        let _ = fs::create_dir_all(&path);
        path.to_string_lossy().to_string()
    }

    #[test]
    fn should_skip_known_system_or_build_dirs() {
        assert!(should_skip_dir_name("Windows"));
        assert!(should_skip_dir_name("node_modules"));
        assert!(should_skip_dir_name(".git"));
        assert!(!should_skip_dir_name("MyNotes"));
    }

    #[test]
    fn set_folder_index_options_clamps_values() {
        let index = FolderIndex::new();
        index.set_options(0, 100).expect("set options should work");
        let options = *index.options.read().expect("options lock");
        assert_eq!(options.max_depth, 1);
        assert_eq!(options.max_entries, 2_000);

        index
            .set_options(999, 9_999_999)
            .expect("set options should work");
        let options = *index.options.read().expect("options lock");
        assert_eq!(options.max_depth, 20);
        assert_eq!(options.max_entries, 200_000);
    }

    #[test]
    fn match_rank_prioritizes_exact_then_prefix_then_contains() {
        let q = "focux";
        let child_marker = "\\focux\\";

        let exact = FolderEntry {
            name: "focux".into(),
            path: "C:\\work\\focux".into(),
            name_lower: "focux".into(),
            path_lower: "c:\\work\\focux".into(),
            modified_unix: 1,
        };
        let starts = FolderEntry {
            name: "focux-src".into(),
            path: "C:\\work\\focux-src".into(),
            name_lower: "focux-src".into(),
            path_lower: "c:\\work\\focux-src".into(),
            modified_unix: 1,
        };
        let contains = FolderEntry {
            name: "my-focux-project".into(),
            path: "C:\\work\\my-focux-project".into(),
            name_lower: "my-focux-project".into(),
            path_lower: "c:\\work\\my-focux-project".into(),
            modified_unix: 1,
        };

        assert_eq!(match_rank(&exact, q, child_marker), 0);
        assert_eq!(match_rank(&starts, q, child_marker), 1);
        assert_eq!(match_rank(&contains, q, child_marker), 2);
    }

    #[test]
    fn collect_folder_entries_respects_depth_and_limit() {
        let root = temp_test_dir("focux_folders_test");
        let level1 = Path::new(&root).join("alpha");
        let level2 = level1.join("beta");
        let level3 = level2.join("gamma");
        fs::create_dir_all(&level3).expect("create nested dirs");

        let roots = vec![root.clone()];

        let depth_1 = collect_folder_entries(&roots, Some(1), 100, || true);
        assert!(depth_1.iter().any(|e| e.name == "alpha"));
        assert!(!depth_1.iter().any(|e| e.name == "beta"));

        let limit_1 = collect_folder_entries(&roots, None, 1, || true);
        assert_eq!(limit_1.len(), 1);

        let _ = fs::remove_dir_all(root);
    }

    fn entry(path: &str, modified_unix: u64) -> FolderEntry {
        let name = path.rsplit('\\').next().unwrap().to_string();
        FolderEntry {
            name_lower: name.to_lowercase(),
            path_lower: path.to_lowercase(),
            name,
            path: path.to_string(),
            modified_unix,
        }
    }

    fn names(entries: &[FolderEntry], q: &str) -> Vec<String> {
        rank_entries(entries, q, MAX_FOLDER_RESULTS)
            .into_iter()
            .map(|a| a.name)
            .collect()
    }

    #[test]
    fn parse_query_extracts_full_scan_marker() {
        assert_eq!(parse_query("  Foo Bar "), (false, "foo bar".to_string()));
        assert_eq!(parse_query("! Foo"), (true, "foo".to_string()));
        assert_eq!(parse_query("!"), (true, String::new()));
        assert_eq!(parse_query("a!"), (false, "a!".to_string()));
    }

    #[test]
    fn rank_orders_by_match_quality_then_recency() {
        let entries = [
            entry("C:\\log\\other", 99),
            entry("C:\\x\\my-log", 50),
            entry("C:\\x\\log-old", 1),
            entry("C:\\x\\log-new", 2),
            entry("C:\\x\\LOG", 0),
            entry("C:\\x\\unrelated", 100),
        ];
        assert_eq!(
            names(&entries, "log"),
            ["LOG", "log-new", "log-old", "my-log", "other"]
        );
    }

    #[test]
    fn empty_query_keeps_index_order_and_caps_results() {
        let entries: Vec<_> = (0..250).map(|i| entry(&format!("C:\\e{i}"), 0)).collect();
        let found = names(&entries, "");
        assert_eq!(found.len(), 200);
        assert_eq!(found[0], "e0");
    }

    #[test]
    fn children_of_a_matching_folder_rank_below_other_path_matches() {
        let entries = [entry("C:\\focux\\src", 9), entry("C:\\my-focux\\docs", 1)];
        assert_eq!(names(&entries, "focux"), ["docs", "src"]);
    }

    #[test]
    fn collect_skips_excluded_dirs_and_missing_roots() {
        let root = temp_test_dir("focux_folders_skip");
        fs::create_dir_all(Path::new(&root).join("node_modules").join("pkg")).unwrap();
        fs::create_dir_all(Path::new(&root).join("kept")).unwrap();

        let roots = [root.clone(), format!("{root}_missing"), root.clone()];
        let found = collect_folder_entries(&roots, None, 100, || true);
        let _ = fs::remove_dir_all(&root);

        let found: Vec<&str> = found.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(found, ["kept"]);
    }

    #[test]
    fn a_root_above_the_limit_does_not_hide_the_others() {
        let dir = TempDir::new("folders_fair_roots");
        let (big, small) = (dir.0.join("big"), dir.0.join("small"));
        for i in 0..10 {
            fs::create_dir_all(big.join("a").join(i.to_string())).unwrap();
        }
        fs::create_dir_all(big.join("z")).unwrap();
        fs::create_dir_all(small.join("wanted")).unwrap();

        for roots in [[&big, &small], [&small, &big]] {
            let roots = roots.map(|r| r.to_string_lossy().to_string());
            let found = collect_folder_entries(&roots, None, 4, || true);
            let names: Vec<&str> = found.iter().map(|e| e.name.as_str()).collect();
            assert_eq!(names.len(), 4);
            assert!(names.contains(&"wanted"), "{names:?}");
            assert!(names.contains(&"z"), "shallow first: {names:?}");
        }
    }

    #[test]
    fn a_root_inside_another_is_listed_and_scanned_once() {
        let dir = TempDir::new("folders_nested_root");
        let inner = dir.0.join("Inner");
        fs::create_dir_all(inner.join("sub").join("deep")).unwrap();
        fs::create_dir_all(dir.0.join("other").join("sub2").join("too-deep")).unwrap();

        let roots = [&dir.0, &inner, &dir.0.join("INNER")];
        let roots = roots.map(|r| r.to_string_lossy().to_string());
        let mut names: Vec<String> = collect_folder_entries(&roots, Some(2), 100, || true)
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        assert_eq!(names, ["Inner", "deep", "other", "sub", "sub2"]);
    }

    #[test]
    fn full_scan_covers_the_user_folders_and_every_drive_once() {
        let full = scan_roots(true);
        for root in user_relevant_roots().iter().chain(&windows_drive_roots()) {
            assert_eq!(full.iter().filter(|r| *r == root).count(), 1, "{root}");
        }
    }

    #[test]
    fn full_scan_has_four_times_the_limit() {
        let dir = TempDir::new("folders_full_limit");
        for i in 0..6 {
            fs::create_dir_all(dir.0.join(i.to_string())).unwrap();
        }
        let index = FolderIndex::new();
        index.options.write().unwrap().max_entries = 1;
        let roots = [dir.0.to_string_lossy().to_string()];
        assert_eq!(index.collect(false, 0, &roots).len(), 1);
        assert_eq!(index.collect(true, 0, &roots).len(), 4);
    }

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            Self(temp_test_dir(&format!("focux_{label}")).into())
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_index() -> (FolderIndex, TempDir, Vec<String>) {
        let dir = TempDir::new(&format!("folders_race_{:?}", thread::current().id()));
        fs::create_dir_all(dir.0.join("e-top").join("e-deep")).unwrap();
        let roots = vec![dir.0.to_string_lossy().to_string()];
        (FolderIndex::new(), dir, roots)
    }

    fn found(index: &FolderIndex, full: bool) -> Vec<String> {
        let mut names: Vec<String> = index
            .index(full)
            .read(|entries| names(entries, "e-"))
            .unwrap();
        names.sort();
        names
    }

    #[test]
    fn scan_finishing_after_an_option_change_is_discarded() {
        for full in [false, true] {
            let (index, _dir, roots) = test_index();
            let old = index
                .index(full)
                .begin_or_refresh(FAST_MAX_AGE, Vec::new)
                .unwrap();
            let stale = index.collect(full, old, &roots);
            assert_eq!(stale.len(), 2);

            index.set_options(1, 5_000).unwrap();
            assert!(!index.index(full).publish(old, stale));
            assert!(found(&index, full).is_empty());

            let new = index
                .index(full)
                .begin_or_refresh(FAST_MAX_AGE, Vec::new)
                .unwrap();
            index.scan(full, new, &roots);
            let want: &[&str] = if full {
                &["e-deep", "e-top"]
            } else {
                &["e-top"]
            };
            assert_eq!(found(&index, full), want);
        }
    }

    #[test]
    fn scan_stops_visiting_entries_once_outdated() {
        for full in [false, true] {
            let (index, _dir, roots) = test_index();
            let old = index
                .index(full)
                .begin_or_refresh(FAST_MAX_AGE, Vec::new)
                .unwrap();
            index.set_options(1, 5_000).unwrap();
            assert!(index.collect(full, old, &roots).is_empty());
        }
    }

    #[test]
    fn unchanged_options_keep_index_and_running_scan() {
        let (index, _dir, roots) = test_index();
        index.set_options(20, 200_000).unwrap();
        let fast = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, fast, &roots);
        let full = index.full.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();

        index.set_options(20, 200_000).unwrap();
        index.set_options(99, usize::MAX).unwrap();

        assert_eq!(found(&index, false), ["e-deep", "e-top"]);
        assert!(index.full.is_current(full));
    }

    #[test]
    fn changing_only_depth_or_only_limit_resets() {
        for (depth, limit) in [(7, 25_000), (6, 25_001)] {
            let (index, _dir, roots) = test_index();
            let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
            index.scan(false, generation, &roots);
            index.set_options(depth, limit).unwrap();
            assert!(found(&index, false).is_empty());
        }
    }

    fn change(path: std::path::PathBuf, created: bool) -> Change {
        Change { path, created }
    }

    #[test]
    fn live_changes_add_moved_in_folders_and_drop_deleted_ones() {
        let (index, dir, roots) = test_index();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &roots);
        let root = dir.0.as_path();

        fs::create_dir_all(root.join("e-new").join("e-child")).unwrap();
        fs::create_dir_all(root.join("node_modules").join("e-skip")).unwrap();
        index.apply_changes(
            root,
            &[
                change(root.join("e-new"), true),
                change(root.join("node_modules"), true),
                change(root.join("node_modules").join("e-skip"), true),
            ],
        );
        assert_eq!(
            found(&index, false),
            ["e-child", "e-deep", "e-new", "e-top"]
        );

        fs::remove_dir_all(root.join("e-top")).unwrap();
        index.apply_changes(root, &[change(root.join("e-top"), false)]);
        assert_eq!(found(&index, false), ["e-child", "e-new"]);
    }

    #[test]
    fn live_changes_respect_depth_and_wait_for_a_ready_index() {
        let (index, dir, roots) = test_index();
        let root = dir.0.as_path();
        fs::create_dir_all(root.join("e-a").join("e-b")).unwrap();
        let changes = [change(root.join("e-a"), true)];

        index.apply_changes(root, &changes);
        assert!(
            found(&index, false).is_empty(),
            "idle index is left to its scan"
        );

        index.set_options(1, 5_000).unwrap();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &roots);
        index.apply_changes(root, &changes);
        assert_eq!(
            found(&index, false),
            ["e-a", "e-top"],
            "e-b is below max depth"
        );
    }

    #[test]
    fn accented_names_are_found_and_dropped_in_every_unicode_spelling() {
        let dir = TempDir::new("folders_unicode");
        let paths = [0, 1, 2].map(|i| {
            let path = dir.0.join(format!("{i}{}", SPELLINGS[i]));
            path.to_string_lossy().to_string()
        });
        for path in &paths {
            fs::create_dir_all(Path::new(path).join("child")).unwrap();
        }
        let index = FolderIndex::new();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &[dir.0.to_string_lossy().to_string()]);
        let search = |query: &str| {
            let items = index.search(false, &parse_query(query).1).unwrap().items;
            let by_name = items.into_iter().filter(|item| item.name != "child");
            let mut found: Vec<String> = by_name.map(|item| item.path).collect();
            found.sort();
            found
        };
        for query in SPELLINGS {
            assert_eq!(search(query), paths, "{}", query.escape_unicode());
        }

        // Read from the index itself: a search leaves out deleted folders anyway.
        for path in &paths {
            fs::remove_dir_all(path).unwrap();
        }
        let changes = paths.map(|path| change(path.into(), false));
        index.apply_changes(&dir.0, &changes);
        assert_eq!(index.fast.read(|entries| entries.len()), Ok(0));
    }

    /// Searches an index holding `missing` deleted folders, then `existing` older ones.
    fn search_after_deletion(missing: u64, existing: u64) -> Vec<String> {
        let dir = TempDir::new(&format!("folders_gone_{missing}_{existing}"));
        let gone = (0..missing).map(|i| dir.0.join(format!("gone{i}.log")));
        let mut paths: Vec<String> = gone.map(|p| p.to_string_lossy().to_string()).collect();
        paths.extend((0..existing).map(|i| {
            let path = dir.0.join(format!("e{i}.log"));
            fs::create_dir_all(&path).unwrap();
            path.to_string_lossy().to_string()
        }));
        let entries: Vec<_> = (0u64..)
            .zip(&paths)
            .map(|(i, path)| entry(path, 10_000 - i))
            .collect();

        let index = FolderIndex::new();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.fast.publish(generation, entries);
        let results = index.search(false, ".log").unwrap();
        assert!(!results.scanning);
        results.items.into_iter().map(|item| item.name).collect()
    }

    #[test]
    fn deleted_folders_do_not_use_up_the_result_places() {
        let first = |n: u64| (0..n).map(|i| format!("e{i}.log")).collect::<Vec<_>>();
        assert_eq!(search_after_deletion(0, 201), first(200));
        assert_eq!(search_after_deletion(200, 1), first(1));
        assert_eq!(search_after_deletion(200, 201), first(200));
    }
}
