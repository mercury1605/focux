use super::apps::AppInfo;
use directories::UserDirs;
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, RwLock};
use std::thread;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

const MAX_FOLDER_RESULTS: usize = 200;
const DEFAULT_FAST_MAX_DEPTH: usize = 6;
const DEFAULT_INDEX_LIMIT: usize = 25_000;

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

static FOLDER_CACHE: OnceLock<RwLock<Vec<FolderEntry>>> = OnceLock::new();
static FULL_FOLDER_CACHE: OnceLock<RwLock<Vec<FolderEntry>>> = OnceLock::new();
static FOLDER_INDEX_DEPTH: OnceLock<RwLock<usize>> = OnceLock::new();
static FOLDER_INDEX_LIMIT: OnceLock<RwLock<usize>> = OnceLock::new();
static FOLDER_INDEXING: AtomicBool = AtomicBool::new(false);
static FOLDER_INDEX_READY: AtomicBool = AtomicBool::new(false);
static FULL_FOLDER_INDEXING: AtomicBool = AtomicBool::new(false);
static FULL_FOLDER_INDEX_READY: AtomicBool = AtomicBool::new(false);

fn folder_cache() -> &'static RwLock<Vec<FolderEntry>> {
    FOLDER_CACHE.get_or_init(|| RwLock::new(Vec::new()))
}

fn full_folder_cache() -> &'static RwLock<Vec<FolderEntry>> {
    FULL_FOLDER_CACHE.get_or_init(|| RwLock::new(Vec::new()))
}

fn folder_index_depth() -> &'static RwLock<usize> {
    FOLDER_INDEX_DEPTH.get_or_init(|| RwLock::new(DEFAULT_FAST_MAX_DEPTH))
}

fn folder_index_limit() -> &'static RwLock<usize> {
    FOLDER_INDEX_LIMIT.get_or_init(|| RwLock::new(DEFAULT_INDEX_LIMIT))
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

fn should_skip_dir_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    EXCLUDED_DIR_NAMES.contains(&lower.as_str())
}

fn path_modified_unix(path: &Path) -> u64 {
    path.metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn collect_folder_entries(
    roots: &[String],
    max_depth: Option<usize>,
    max_entries: usize,
) -> Vec<FolderEntry> {
    let mut folders = Vec::new();
    let mut seen = HashSet::<String>::new();

    for root in roots {
        let root_path = Path::new(root);
        if !root_path.exists() || !root_path.is_dir() {
            continue;
        }

        let mut walker = WalkDir::new(root).follow_links(false);
        if let Some(depth) = max_depth {
            walker = walker.max_depth(depth);
        }

        for entry in walker
            .into_iter()
            .filter_entry(|e| {
                if !e.file_type().is_dir() {
                    return true;
                }
                if e.depth() == 0 {
                    return true;
                }

                e.file_name()
                    .to_str()
                    .map(|n| !should_skip_dir_name(n))
                    .unwrap_or(false)
            })
            .filter_map(|e| e.ok())
        {
            if folders.len() >= max_entries {
                break;
            }

            if !entry.file_type().is_dir() {
                continue;
            }

            let path = entry.path();
            if path == root_path {
                continue;
            }

            let name = match path.file_name().and_then(|s| s.to_str()) {
                Some(v) if !v.is_empty() => v.to_string(),
                _ => continue,
            };

            let path_string = path.to_string_lossy().to_string();
            let key = path_string.to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key.clone());

            folders.push(FolderEntry {
                name: name.clone(),
                path: path_string.clone(),
                name_lower: name.to_lowercase(),
                path_lower: key,
                modified_unix: path_modified_unix(path),
            });
        }
    }

    folders.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    folders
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
            name_lower: name.to_lowercase(),
            path_lower: p.to_lowercase(),
            modified_unix,
        });
    }

    entries.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    entries
}

fn build_folder_cache() -> Vec<FolderEntry> {
    let max_entries = folder_index_limit()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_INDEX_LIMIT);

    collect_folder_entries(&windows_drive_roots(), None, max_entries)
}

fn build_fast_folder_cache() -> Vec<FolderEntry> {
    let depth = folder_index_depth()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_FAST_MAX_DEPTH);

    let max_entries = folder_index_limit()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_INDEX_LIMIT);

    collect_folder_entries(&user_relevant_roots(), Some(depth), max_entries)
}

pub fn set_folder_index_options(max_depth: usize, max_entries: usize) -> Result<bool, String> {
    let safe_depth = max_depth.clamp(1, 20);
    let safe_entries = max_entries.clamp(2_000, 200_000);

    {
        let mut d = folder_index_depth()
            .write()
            .map_err(|_| "folder index depth lock poisoned")?;
        *d = safe_depth;
    }

    {
        let mut l = folder_index_limit()
            .write()
            .map_err(|_| "folder index limit lock poisoned")?;
        *l = safe_entries;
    }

    if let Ok(mut fast) = folder_cache().write() {
        fast.clear();
    }

    if let Ok(mut full) = full_folder_cache().write() {
        full.clear();
    }

    FOLDER_INDEX_READY.store(false, Ordering::Release);
    FULL_FOLDER_INDEX_READY.store(false, Ordering::Release);
    FOLDER_INDEXING.store(false, Ordering::Release);
    FULL_FOLDER_INDEXING.store(false, Ordering::Release);

    Ok(true)
}

fn ensure_background_indexing() {
    if FOLDER_INDEX_READY.load(Ordering::Acquire) {
        return;
    }

    if FOLDER_INDEXING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    // Seed quick results immediately so first @d query is responsive.
    if let Ok(mut cache) = folder_cache().write() {
        if cache.is_empty() {
            *cache = seed_common_folders();
        }
    }

    thread::spawn(|| {
        let fast_index = build_fast_folder_cache();

        if let Ok(mut cache) = folder_cache().write() {
            *cache = fast_index;
            FOLDER_INDEX_READY.store(true, Ordering::Release);
        }

        FOLDER_INDEXING.store(false, Ordering::Release);
    });
}

fn ensure_full_background_indexing() {
    if FULL_FOLDER_INDEX_READY.load(Ordering::Acquire) {
        return;
    }

    if FULL_FOLDER_INDEXING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    if let Ok(mut cache) = full_folder_cache().write() {
        if cache.is_empty() {
            let seed = folder_cache().read().map(|c| c.clone()).unwrap_or_default();
            *cache = if seed.is_empty() {
                seed_common_folders()
            } else {
                seed
            };
        }
    }

    thread::spawn(|| {
        let full_index = build_folder_cache();

        if let Ok(mut cache) = full_folder_cache().write() {
            *cache = full_index;
            FULL_FOLDER_INDEX_READY.store(true, Ordering::Release);
        }

        FULL_FOLDER_INDEXING.store(false, Ordering::Release);
    });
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

/// Splits the `!` full-scan marker from the lowercased search term.
fn parse_query(query: &str) -> (bool, String) {
    let raw = query.trim();
    let term = raw.trim_start_matches('!').trim().to_lowercase();
    (raw.starts_with('!'), term)
}

fn rank_entries(entries: &[FolderEntry], q: &str) -> Vec<AppInfo> {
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
        .take(MAX_FOLDER_RESULTS)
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

pub fn search_folders(query: &str) -> Result<Vec<AppInfo>, String> {
    let (is_full_scan, q) = parse_query(query);

    if is_full_scan {
        ensure_full_background_indexing();
    } else {
        ensure_background_indexing();
    }

    let cache_guard = if is_full_scan {
        full_folder_cache()
            .read()
            .map_err(|_| "full folder cache read lock poisoned")?
    } else {
        folder_cache()
            .read()
            .map_err(|_| "folder cache read lock poisoned")?
    };

    Ok(rank_entries(&cache_guard, &q))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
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
        set_folder_index_options(0, 100).expect("set options should work");

        let depth = *folder_index_depth().read().expect("depth lock");
        let limit = *folder_index_limit().read().expect("limit lock");
        assert_eq!(depth, 1);
        assert_eq!(limit, 2_000);

        set_folder_index_options(999, 9_999_999).expect("set options should work");
        let depth = *folder_index_depth().read().expect("depth lock");
        let limit = *folder_index_limit().read().expect("limit lock");
        assert_eq!(depth, 20);
        assert_eq!(limit, 200_000);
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

        let depth_1 = collect_folder_entries(&roots, Some(1), 100);
        assert!(depth_1.iter().any(|e| e.name == "alpha"));
        assert!(!depth_1.iter().any(|e| e.name == "beta"));

        let limit_1 = collect_folder_entries(&roots, None, 1);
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
        rank_entries(entries, q)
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
        let found = collect_folder_entries(&roots, None, 100);
        let _ = fs::remove_dir_all(&root);

        let found: Vec<&str> = found.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(found, ["kept"]);
    }
}
