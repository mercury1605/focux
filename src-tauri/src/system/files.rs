use super::apps::{AppInfo, SearchResults};
use super::index::{
    collect_entries, live_depth, merge_changes, search_key, Change, Entry, Index, IndexOptions,
    MAX_CHECKED,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use directories::UserDirs;
use image::{DynamicImage, ImageFormat, ImageOutputFormat};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::io::Read;
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use std::sync::{Mutex, OnceLock, PoisonError, RwLock};
use std::thread;
use std::time::{Duration, UNIX_EPOCH};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
};

const MAX_FILE_RESULTS: usize = 200;
const FAST_MAX_AGE: Duration = Duration::from_secs(10 * 60);
const FULL_MAX_AGE: Duration = Duration::from_secs(30 * 60);
const SEED_FILE_LIMIT: usize = 200;
const MAX_TEXT_PREVIEW_BYTES: usize = 16 * 1024;
const MAX_IMAGE_PREVIEW_BYTES: u64 = 12 * 1024 * 1024;
const MAX_IMAGE_PREVIEW_DIM: u32 = 420;
const IMAGE_PREVIEW_CACHE_LIMIT: usize = 350;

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
struct FileEntry {
    name: String,
    path: String,
    name_lower: String,
    path_lower: String,
    modified_unix: u64,
    size_bytes: u64,
}

impl Entry for FileEntry {
    fn key(&self) -> &str {
        &self.path_lower
    }
    fn modified_unix(&self) -> u64 {
        self.modified_unix
    }
}

fn file_entry(path: &Path, metadata: Option<fs::Metadata>) -> Option<FileEntry> {
    let name = path.file_name()?.to_str()?.to_string();
    let path_string = path.to_string_lossy().to_string();
    Some(FileEntry {
        name_lower: search_key(&name),
        name,
        path_lower: search_key(&path_string),
        path: path_string,
        modified_unix: metadata.as_ref().map_or(0, modified_unix),
        size_bytes: metadata.map_or(0, |m| m.len()),
    })
}

static IMAGE_PREVIEW_CACHE: OnceLock<Mutex<HashMap<String, ImagePreviewCacheEntry>>> =
    OnceLock::new();

/// Held while an image is decoded: one photo can take over 100 MB, and previews run in parallel.
static IMAGE_DECODE: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug)]
struct ImagePreviewCacheEntry {
    size_bytes: u64,
    modified_unix: u64,
    data_url: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FilePreview {
    pub kind: String,
    #[serde(rename = "dataUrl", skip_serializing_if = "Option::is_none")]
    pub data_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

fn image_preview_cache() -> &'static Mutex<HashMap<String, ImagePreviewCacheEntry>> {
    IMAGE_PREVIEW_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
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

fn collect_file_entries(
    roots: &[String],
    max_depth: Option<usize>,
    max_entries: usize,
    keep_going: impl Fn() -> bool,
) -> Vec<FileEntry> {
    let to_entry = |item: &fs::DirEntry| {
        item.file_type()
            .is_ok_and(|t| t.is_file())
            .then(|| file_entry(&item.path(), item.metadata().ok()))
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

fn seed_common_files() -> Vec<FileEntry> {
    let roots = user_relevant_roots();
    let mut entries = Vec::new();
    let mut seen = HashSet::<String>::new();

    for root in roots {
        if entries.len() >= SEED_FILE_LIMIT {
            break;
        }

        let path = Path::new(&root);
        if !path.exists() || !path.is_dir() {
            continue;
        }

        let dir_entries = match fs::read_dir(path) {
            Ok(v) => v,
            Err(_) => continue,
        };

        for entry in dir_entries.flatten() {
            if entries.len() >= SEED_FILE_LIMIT {
                break;
            }

            let file_type = match entry.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };

            if !file_type.is_file() {
                continue;
            }

            let path = entry.path();
            let name = match path.file_name().and_then(|s| s.to_str()) {
                Some(v) if !v.is_empty() => v.to_string(),
                _ => continue,
            };

            let path_string = path.to_string_lossy().to_string();
            let key = search_key(&path_string);
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key.clone());

            let size_bytes = path.metadata().ok().map(|m| m.len()).unwrap_or(0);

            entries.push(FileEntry {
                name: name.clone(),
                path: path_string.clone(),
                name_lower: search_key(&name),
                path_lower: key,
                modified_unix: path_modified_unix(&path),
                size_bytes,
            });
        }
    }

    entries.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    entries
}

struct FileIndex {
    fast: Index<FileEntry>,
    full: Index<FileEntry>,
    options: RwLock<IndexOptions>,
}

static FILES: FileIndex = FileIndex::new();

impl FileIndex {
    const fn new() -> Self {
        Self {
            fast: Index::new(),
            full: Index::new(),
            options: RwLock::new(IndexOptions::DEFAULT),
        }
    }

    fn index(&self, full: bool) -> &Index<FileEntry> {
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
            .map_err(|_| "file index options lock poisoned")?;

        if *options == new {
            return Ok(());
        }

        // Store before resetting: a scan that read the old options must hold an old generation.
        *options = new;
        self.fast.reset()?;
        self.full.reset()
    }

    fn collect(&self, full: bool, generation: u64, roots: &[String]) -> Vec<FileEntry> {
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

        collect_file_entries(roots, depth, limit, || {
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
                seed_common_files()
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
        // The index may still list files deleted since the last scan. Checked after the lock is
        // released, so that a slow drive does not hold up the index.
        let items = ranked
            .into_iter()
            .filter(|item| Path::new(&item.path).exists())
            .take(MAX_FILE_RESULTS)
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
            } else if path.is_file() {
                added.extend(file_entry(path, path.metadata().ok()));
            } else if change.created
                && path.is_dir()
                && !path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_none_or(should_skip_dir_name)
            {
                let dir = path.to_string_lossy().to_string();
                let rest = options.max_depth - depth;
                added.extend(collect_file_entries(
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
    FILES.apply_changes(root, changes);
}

/// Makes the next fast search rescan, after the watcher missed changes.
pub fn mark_stale() {
    FILES.fast.mark_stale();
}

pub fn set_file_index_options(max_depth: usize, max_entries: usize) -> Result<bool, String> {
    FILES.set_options(max_depth, max_entries)?;
    Ok(true)
}

fn match_rank(entry: &FileEntry, query_lower: &str) -> u8 {
    if entry.name_lower == query_lower {
        return 0;
    }

    if entry.name_lower.starts_with(query_lower) {
        return 1;
    }

    if entry.name_lower.contains(query_lower) {
        return 2;
    }

    if entry.path_lower.contains(query_lower) {
        return 3;
    }

    4
}

fn ext_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
}

fn is_text_extension(ext: &str) -> bool {
    matches!(
        ext,
        "txt"
            | "md"
            | "markdown"
            | "json"
            | "yaml"
            | "yml"
            | "toml"
            | "csv"
            | "log"
            | "ini"
            | "xml"
            | "html"
            | "htm"
            | "js"
            | "ts"
            | "jsx"
            | "tsx"
            | "rs"
            | "py"
            | "java"
            | "c"
            | "cpp"
            | "h"
            | "hpp"
            | "cs"
            | "css"
            | "scss"
            | "sh"
            | "ps1"
            | "bat"
            | "sql"
    )
}

fn image_mime_from_ext(ext: &str) -> Option<&'static str> {
    match ext {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "bmp" => Some("image/bmp"),
        _ => None,
    }
}

/// Reading such a file makes OneDrive, or another provider, download it.
fn is_online_only(attributes: u32) -> bool {
    // OneDrive files show only the second one to this process.
    attributes & (FILE_ATTRIBUTE_OFFLINE.0 | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0) != 0
}

/// Decodes the start of a text file: UTF-16 if it has a byte order mark, else UTF-8.
/// If the file goes on (`truncated`), a last character cut in two is left out.
fn decode_text(bytes: &[u8], truncated: bool) -> String {
    let utf16 = |rest: &[u8], to_unit: fn([u8; 2]) -> u16| {
        let mut units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|pair| to_unit([pair[0], pair[1]]))
            .collect();
        // The first half of a surrogate pair.
        if truncated && matches!(units.last(), Some(0xD800..=0xDBFF)) {
            units.pop();
        }
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => {
            // Only the end counts: bad bytes elsewhere are part of the file.
            let is_cut = |start: &usize| {
                std::str::from_utf8(&bytes[*start..])
                    .is_err_and(|e| e.valid_up_to() == 0 && e.error_len().is_none())
            };
            let mut last_bytes = bytes.len().saturating_sub(3)..bytes.len();
            let cut = last_bytes.find(is_cut).filter(|_| truncated);
            String::from_utf8_lossy(&bytes[..cut.unwrap_or(bytes.len())]).into_owned()
        }
    }
}

fn png_thumbnail(bytes: &[u8], format: ImageFormat) -> Result<Vec<u8>, String> {
    // Declared first, so released after the decoded image is freed. The lock guards no data: a
    // decoder that panicked left nothing broken behind.
    let _decoding = IMAGE_DECODE.lock().unwrap_or_else(PoisonError::into_inner);
    let img = image::load_from_memory_with_format(bytes, format).map_err(|e| e.to_string())?;
    let thumb = img.thumbnail(MAX_IMAGE_PREVIEW_DIM, MAX_IMAGE_PREVIEW_DIM);
    let mut cursor = Cursor::new(Vec::new());
    let dyn_image = DynamicImage::ImageRgba8(thumb.to_rgba8());
    dyn_image
        .write_to(&mut cursor, ImageOutputFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(cursor.into_inner())
}

pub fn get_file_preview(path: &str) -> Result<FilePreview, String> {
    // Canonicalize resolves ".." sequences and symlinks; fails if the file doesn't exist.
    let file_path = Path::new(path)
        .canonicalize()
        .map_err(|_| "file not found".to_string())?;

    if !file_path.is_file() {
        return Err("not a regular file".to_string());
    }

    let metadata = file_path.metadata().map_err(|e| e.to_string())?;
    if is_online_only(metadata.file_attributes()) {
        return Ok(FilePreview {
            kind: "none".to_string(),
            data_url: None,
            text: None,
            truncated: None,
        });
    }

    let ext = ext_lower(&file_path).unwrap_or_default();

    if image_mime_from_ext(&ext).is_some() {
        let size = file_path.metadata().map(|m| m.len()).unwrap_or(0);
        let modified_unix = path_modified_unix(&file_path);

        if let Ok(cache) = image_preview_cache().lock() {
            if let Some(entry) = cache.get(path) {
                if entry.size_bytes == size && entry.modified_unix == modified_unix {
                    return Ok(FilePreview {
                        kind: "image".to_string(),
                        data_url: Some(entry.data_url.clone()),
                        text: None,
                        truncated: None,
                    });
                }
            }
        }

        if size > MAX_IMAGE_PREVIEW_BYTES {
            return Ok(FilePreview {
                kind: "too-large".to_string(),
                data_url: None,
                text: None,
                truncated: None,
            });
        }

        let format = ImageFormat::from_path(&file_path).map_err(|e| e.to_string())?;
        // Read first: a slow network path must not hold up the other previews.
        let bytes = fs::read(&file_path).map_err(|e| e.to_string())?;
        let b64 = STANDARD.encode(png_thumbnail(&bytes, format)?);
        let data_url = format!("data:image/png;base64,{}", b64);

        if let Ok(mut cache) = image_preview_cache().lock() {
            if cache.len() >= IMAGE_PREVIEW_CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(
                path.to_string(),
                ImagePreviewCacheEntry {
                    size_bytes: size,
                    modified_unix,
                    data_url: data_url.clone(),
                },
            );
        }

        return Ok(FilePreview {
            kind: "image".to_string(),
            data_url: Some(data_url),
            text: None,
            truncated: None,
        });
    }

    if is_text_extension(&ext) {
        let size = file_path.metadata().map(|m| m.len() as usize).unwrap_or(0);
        let file = fs::File::open(file_path).map_err(|e| e.to_string())?;
        let mut buffer = Vec::new();
        file.take(MAX_TEXT_PREVIEW_BYTES as u64)
            .read_to_end(&mut buffer)
            .map_err(|e| e.to_string())?;
        let truncated = size > buffer.len();
        let text = decode_text(&buffer, truncated);
        return Ok(FilePreview {
            kind: "text".to_string(),
            data_url: None,
            text: Some(text),
            truncated: Some(truncated),
        });
    }

    Ok(FilePreview {
        kind: "none".to_string(),
        data_url: None,
        text: None,
        truncated: None,
    })
}

/// Splits the `!` full-scan marker from the search term, returned as a `search_key`.
fn parse_query(query: &str) -> (bool, String) {
    let raw = query.trim();
    let term = search_key(raw.trim_start_matches('!').trim());
    (raw.starts_with('!'), term)
}

fn rank_entries(entries: &[FileEntry], q: &str, limit: usize) -> Vec<AppInfo> {
    let mut matches: Vec<&FileEntry> = entries
        .iter()
        .filter(|entry| {
            q.is_empty() || entry.name_lower.contains(q) || entry.path_lower.contains(q)
        })
        .collect();

    if !q.is_empty() {
        matches.sort_by(|a, b| {
            let rank_a = match_rank(a, q);
            let rank_b = match_rank(b, q);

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
            kind: "File".to_string(),
            icon: None,
            size_bytes: Some(entry.size_bytes),
            entry_id: None,
            char_count: None,
            clipboard_text: None,
            clipboard_image_data_url: None,
            clipboard_type: None,
        })
        .collect()
}

pub fn search_files(query: &str) -> Result<SearchResults, String> {
    let (is_full_scan, q) = parse_query(query);

    FILES.ensure_indexing(is_full_scan);
    FILES.search(is_full_scan, &q)
}

#[cfg(test)]
mod tests {
    use super::super::index::SPELLINGS;
    use super::*;
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::SetFileAttributesW;

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("focux_{label}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn write(&self, rel: &str, bytes: &[u8]) -> String {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, bytes).unwrap();
            path.to_string_lossy().to_string()
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn entry(path: &str, modified_unix: u64) -> FileEntry {
        let name = path.rsplit('\\').next().unwrap().to_string();
        FileEntry {
            name_lower: name.to_lowercase(),
            path_lower: path.to_lowercase(),
            name,
            path: path.to_string(),
            modified_unix,
            size_bytes: 7,
        }
    }

    fn names(entries: &[FileEntry], q: &str) -> Vec<String> {
        rank_entries(entries, q, MAX_FILE_RESULTS)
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
    fn rank_maps_entry_to_file_result() {
        let info = rank_entries(&[entry("C:\\a.txt", 0)], "a", 1).remove(0);
        assert_eq!(
            (info.kind.as_str(), info.path.as_str()),
            ("File", "C:\\a.txt")
        );
        assert_eq!(info.size_bytes, Some(7));
    }

    #[test]
    fn collect_respects_depth_limit_exclusions_and_duplicate_roots() {
        let dir = TempDir::new("files_collect");
        dir.write("top.txt", b"abc");
        dir.write("sub/deep.txt", b"");
        dir.write("node_modules/skipped.js", b"");
        let root = dir.0.to_string_lossy().to_string();
        let roots = [root.clone(), root.clone(), format!("{root}_missing")];

        let mut all: Vec<_> = collect_file_entries(&roots, None, 100, || true)
            .into_iter()
            .map(|e| (e.name, e.size_bytes))
            .collect();
        all.sort();
        assert_eq!(
            all,
            [("deep.txt".to_string(), 0), ("top.txt".to_string(), 3)]
        );

        let shallow = collect_file_entries(&roots, Some(1), 100, || true);
        assert_eq!(shallow.len(), 1);
        assert_eq!(shallow[0].name, "top.txt");
        assert_eq!(collect_file_entries(&roots, None, 1, || true).len(), 1);
    }

    fn scanned(roots: &[&Path], max_depth: Option<usize>, max_entries: usize) -> Vec<String> {
        let roots: Vec<String> = roots
            .iter()
            .map(|r| r.to_string_lossy().to_string())
            .collect();
        let mut names: Vec<String> = collect_file_entries(&roots, max_depth, max_entries, || true)
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_root_above_the_limit_does_not_hide_the_others() {
        let dir = TempDir::new("files_fair_roots");
        for i in 0..10 {
            dir.write(&format!("flat/{i}"), b"");
            dir.write(&format!("nested/sub{i}/{i}"), b"");
        }
        dir.write("small/wanted", b"");
        let small = dir.0.join("small");

        for big in ["flat", "nested"] {
            let big = dir.0.join(big);
            for roots in [[big.as_path(), &small], [small.as_path(), &big]] {
                let names = scanned(&roots, None, 4);
                assert_eq!(names.len(), 4);
                assert!(names.contains(&"wanted".to_string()), "{names:?}");
            }
        }
    }

    #[test]
    fn shallow_files_are_found_before_deep_ones() {
        let dir = TempDir::new("files_shallow_first");
        for i in 0..10 {
            dir.write(&format!("a/{i}"), b"");
        }
        dir.write("z", b"");
        assert!(scanned(&[&dir.0], None, 3).contains(&"z".to_string()));
    }

    #[test]
    fn a_root_inside_another_is_scanned_once_with_its_own_depth() {
        let dir = TempDir::new("files_nested_root");
        dir.write("top", b"");
        dir.write("other/sub/too-deep", b"");
        dir.write("Inner/sub/deep", b"");
        let inner = dir.0.join("Inner");
        let same = dir.0.join("INNER");
        assert_eq!(
            scanned(&[&dir.0, &inner, &same], Some(2), 100),
            ["deep", "top"]
        );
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
        let dir = TempDir::new("files_full_limit");
        for i in 0..6 {
            dir.write(&i.to_string(), b"");
        }
        let index = FileIndex::new();
        index.options.write().unwrap().max_entries = 1;
        let roots = [dir.0.to_string_lossy().to_string()];
        assert_eq!(index.collect(false, 0, &roots).len(), 1);
        assert_eq!(index.collect(true, 0, &roots).len(), 4);
    }

    #[test]
    fn set_file_index_options_clamps_values() {
        let index = FileIndex::new();
        index.set_options(0, 1).unwrap();
        let options = *index.options.read().unwrap();
        assert_eq!(options.max_depth, 1);
        assert_eq!(options.max_entries, 2_000);

        index.set_options(99, usize::MAX).unwrap();
        let options = *index.options.read().unwrap();
        assert_eq!(options.max_depth, 20);
        assert_eq!(options.max_entries, 200_000);
    }

    #[test]
    fn text_preview_flags_truncation_only_past_the_limit() {
        let dir = TempDir::new("files_text");
        let exact = get_file_preview(&dir.write("a.MD", &[b'x'; 16_384])).unwrap();
        assert_eq!(exact.kind, "text");
        assert_eq!(exact.truncated, Some(false));

        let long = get_file_preview(&dir.write("b.log", &[b'x'; 16_385])).unwrap();
        assert_eq!(long.text.unwrap().len(), 16_384);
        assert_eq!(long.truncated, Some(true));
    }

    #[test]
    fn invalid_utf8_text_is_previewed_lossily() {
        let dir = TempDir::new("files_utf8");
        let preview = get_file_preview(&dir.write("a.txt", &[b'a', 0xff])).unwrap();
        assert_eq!(preview.text.as_deref(), Some("a\u{fffd}"));
    }

    fn text_of(path: &str) -> String {
        get_file_preview(path).unwrap().text.unwrap()
    }

    fn utf16(text: &str, mark: [u8; 2], to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
        let units = text.encode_utf16().flat_map(to_bytes);
        mark.into_iter().chain(units).collect()
    }

    #[test]
    fn utf16_text_with_a_byte_order_mark_is_decoded() {
        let dir = TempDir::new("files_utf16");
        let text = "Xin chào 😀";
        let little = dir.write("le.txt", &utf16(text, [0xFF, 0xFE], u16::to_le_bytes));
        let big = dir.write("be.txt", &utf16(text, [0xFE, 0xFF], u16::to_be_bytes));
        assert_eq!(text_of(&little), text);
        assert_eq!(text_of(&big), text);
    }

    #[test]
    fn a_character_cut_by_the_limit_is_left_out() {
        let dir = TempDir::new("files_cut");
        for c in ["é", "ế", "😀"] {
            for kept in 1..c.len() {
                let head = "x".repeat(MAX_TEXT_PREVIEW_BYTES - kept);
                let path = dir.write("cut.txt", format!("{head}{c} tail").as_bytes());
                assert!(text_of(&path) == head, "{c} after {kept} bytes");
            }
        }

        // The mark and 8,190 letters leave room for half of the emoji.
        let head = "x".repeat(8_190);
        let bytes = utf16(&format!("{head}😀 tail"), [0xFF, 0xFE], u16::to_le_bytes);
        let preview = get_file_preview(&dir.write("cut16.txt", &bytes)).unwrap();
        assert!(preview.text.unwrap() == head);
        assert_eq!(preview.truncated, Some(true));
    }

    #[test]
    fn only_a_character_cut_by_the_limit_is_left_out() {
        let dir = TempDir::new("files_not_cut");
        let whole = format!("{}ế", "x".repeat(MAX_TEXT_PREVIEW_BYTES - 3));
        let path = dir.write("whole.txt", format!("{whole} tail").as_bytes());
        assert!(text_of(&path) == whole);

        // The file itself ends like this.
        assert_eq!(text_of(&dir.write("end.txt", b"ab\xE1\xBA")), "ab\u{fffd}");

        let mut bytes = vec![0xFF];
        bytes.resize(MAX_TEXT_PREVIEW_BYTES + 1, b'x');
        let expected = format!("\u{fffd}{}", "x".repeat(MAX_TEXT_PREVIEW_BYTES - 1));
        assert!(text_of(&dir.write("bad.txt", &bytes)) == expected);
    }

    #[test]
    fn online_only_attributes_are_recognized() {
        assert!(is_online_only(0x40_0020)); // OneDrive, as this process sees it
        assert!(is_online_only(0x1000));
        assert!(!is_online_only(0x20));
        assert!(!is_online_only(0x18_0026)); // OneDrive, always kept on this device
    }

    #[test]
    fn online_only_files_are_not_read() {
        let dir = TempDir::new("files_online_only");
        let mut png = Cursor::new(Vec::new());
        DynamicImage::new_rgba8(2, 2)
            .write_to(&mut png, ImageOutputFormat::Png)
            .unwrap();
        for (name, bytes) in [("a.txt", b"x".to_vec()), ("a.png", png.into_inner())] {
            let path = dir.write(name, &bytes);
            assert_ne!(get_file_preview(&path).unwrap().kind, "none", "{name}");
            // Windows does not let a program set the attribute that OneDrive uses.
            let wide = HSTRING::from(&path);
            unsafe { SetFileAttributesW(&wide, FILE_ATTRIBUTE_OFFLINE) }.unwrap();
            assert_eq!(get_file_preview(&path).unwrap().kind, "none", "{name}");
        }
    }

    #[test]
    fn image_preview_is_scaled_and_refreshed_when_the_file_changes() {
        let png = |w: u32, h: u32| {
            let mut out = Cursor::new(Vec::new());
            DynamicImage::new_rgba8(w, h)
                .write_to(&mut out, ImageOutputFormat::Png)
                .unwrap();
            out.into_inner()
        };
        let size = |p: FilePreview| {
            let url = p.data_url.unwrap();
            let b64 = url.strip_prefix("data:image/png;base64,").unwrap();
            let img = image::load_from_memory(&STANDARD.decode(b64).unwrap()).unwrap();
            (img.width(), img.height())
        };
        let dir = TempDir::new("files_image");
        let path = dir.write("a.png", &png(840, 420));
        assert_eq!(size(get_file_preview(&path).unwrap()), (420, 210));
        assert_eq!(size(get_file_preview(&path).unwrap()), (420, 210));

        dir.write("a.png", &png(1680, 420));
        assert_eq!(size(get_file_preview(&path).unwrap()), (420, 105));
    }

    #[test]
    fn images_are_decoded_one_at_a_time_even_after_a_panic() {
        let dir = TempDir::new("files_decode_lock");
        let mut png = Cursor::new(Vec::new());
        DynamicImage::new_rgba8(2, 2)
            .write_to(&mut png, ImageOutputFormat::Png)
            .unwrap();
        let image = dir.write("a.png", &png.into_inner());
        let text = dir.write("a.txt", b"x");
        let _ = thread::spawn(|| {
            let _decoding = IMAGE_DECODE.lock();
            panic!("test panic");
        })
        .join();

        let decoding = IMAGE_DECODE.lock().unwrap_or_else(PoisonError::into_inner);
        let (tx, preview) = std::sync::mpsc::channel();
        thread::spawn(move || tx.send(get_file_preview(&image).map(|p| p.kind)));
        assert!(preview.recv_timeout(Duration::from_millis(300)).is_err());
        assert_eq!(get_file_preview(&text).unwrap().kind, "text");
        drop(decoding);
        let kind = preview.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(kind.as_deref(), Ok("image"));
    }

    #[test]
    fn unpreviewable_paths() {
        let dir = TempDir::new("files_none");
        assert_eq!(
            get_file_preview(&dir.write("a.bin", b"x")).unwrap().kind,
            "none"
        );
        assert!(get_file_preview(&dir.write("bad.png", b"not a png")).is_err());

        let root = dir.0.to_string_lossy().to_string();
        assert_eq!(get_file_preview(&root).unwrap_err(), "not a regular file");
        assert_eq!(
            get_file_preview(&format!("{root}/missing.txt")).unwrap_err(),
            "file not found"
        );
    }

    #[test]
    fn oversized_image_is_not_decoded() {
        let dir = TempDir::new("files_big");
        let path = dir.write("big.png", b"");
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(MAX_IMAGE_PREVIEW_BYTES + 1)
            .unwrap();
        assert_eq!(get_file_preview(&path).unwrap().kind, "too-large");
    }

    fn test_index() -> (FileIndex, TempDir, Vec<String>) {
        let dir = TempDir::new(&format!("files_race_{:?}", thread::current().id()));
        dir.write("e-top", b"");
        dir.write("sub/e-deep", b"");
        let roots = vec![dir.0.to_string_lossy().to_string()];
        (FileIndex::new(), dir, roots)
    }

    fn found(index: &FileIndex, full: bool) -> Vec<String> {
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
    fn live_changes_add_new_files_and_drop_deleted_folders_contents() {
        let (index, dir, roots) = test_index();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &roots);
        let root = dir.0.as_path();

        dir.write("e-new.txt", b"");
        dir.write("moved/e-inside.txt", b"");
        dir.write("node_modules/e-skip.js", b"");
        index.apply_changes(
            root,
            &[
                change(root.join("e-new.txt"), true),
                change(root.join("moved"), true),
                change(root.join("node_modules"), true),
                change(root.join("node_modules").join("e-skip.js"), true),
            ],
        );
        assert_eq!(
            found(&index, false),
            ["e-deep", "e-inside.txt", "e-new.txt", "e-top"]
        );

        fs::remove_dir_all(root.join("sub")).unwrap();
        fs::remove_file(root.join("e-new.txt")).unwrap();
        index.apply_changes(
            root,
            &[
                change(root.join("sub"), false),
                change(root.join("e-new.txt"), false),
            ],
        );
        assert_eq!(found(&index, false), ["e-inside.txt", "e-top"]);
    }

    #[test]
    fn a_folder_created_at_the_depth_limit_adds_no_files() {
        let (index, dir, roots) = test_index();
        index.set_options(1, 5_000).unwrap();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &roots);
        let root = dir.0.as_path();
        index.apply_changes(root, &[change(root.join("sub"), true)]);
        assert_eq!(found(&index, false), ["e-top"]);
    }

    #[test]
    fn modified_folder_is_not_walked_again() {
        let (index, dir, roots) = test_index();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &roots);
        let root = dir.0.as_path();

        dir.write("sub/e-later", b"");
        index.apply_changes(root, &[change(root.join("sub"), false)]);
        assert_eq!(found(&index, false), ["e-deep", "e-top"]);
    }

    #[test]
    fn accented_names_are_found_and_dropped_in_every_unicode_spelling() {
        let dir = TempDir::new("files_unicode");
        let paths = [0, 1, 2].map(|i| dir.write(&format!("{i}{}.txt", SPELLINGS[i]), b""));
        let index = FileIndex::new();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.scan(false, generation, &[dir.0.to_string_lossy().to_string()]);
        let search = |query: &str| {
            let items = index.search(false, &parse_query(query).1).unwrap().items;
            let mut found: Vec<String> = items.into_iter().map(|item| item.path).collect();
            found.sort();
            found
        };
        for query in SPELLINGS {
            assert_eq!(search(query), paths, "{}", query.escape_unicode());
        }

        // Read from the index itself: a search leaves out deleted files anyway.
        for path in &paths {
            fs::remove_file(path).unwrap();
        }
        let changes = paths.map(|path| change(path.into(), false));
        index.apply_changes(&dir.0, &changes);
        assert_eq!(index.fast.read(|entries| entries.len()), Ok(0));
    }

    /// Searches an index holding `missing` deleted files, then `existing` older ones.
    fn search_after_deletion(missing: u64, existing: u64) -> Vec<String> {
        let dir = TempDir::new(&format!("files_gone_{missing}_{existing}"));
        let gone = (0..missing).map(|i| dir.0.join(format!("gone{i}.log")));
        let mut paths: Vec<String> = gone.map(|p| p.to_string_lossy().to_string()).collect();
        paths.extend((0..existing).map(|i| dir.write(&format!("e{i}.log"), b"")));
        let entries: Vec<_> = (0u64..)
            .zip(&paths)
            .map(|(i, path)| entry(path, 10_000 - i))
            .collect();

        let index = FileIndex::new();
        let generation = index.fast.begin_or_refresh(FAST_MAX_AGE, Vec::new).unwrap();
        index.fast.publish(generation, entries);
        let results = index.search(false, ".log").unwrap();
        assert!(!results.scanning);
        results.items.into_iter().map(|item| item.name).collect()
    }

    #[test]
    fn deleted_files_do_not_use_up_the_result_places() {
        let first = |n: u64| (0..n).map(|i| format!("e{i}.log")).collect::<Vec<_>>();
        assert_eq!(search_after_deletion(0, 201), first(200));
        assert_eq!(search_after_deletion(200, 1), first(1));
        assert_eq!(search_after_deletion(200, 201), first(200));
    }
}
