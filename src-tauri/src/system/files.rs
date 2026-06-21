use super::apps::AppInfo;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use directories::UserDirs;
use image::{DynamicImage, ImageOutputFormat};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::thread;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

const MAX_FILE_RESULTS: usize = 200;
const DEFAULT_FAST_MAX_DEPTH: usize = 6;
const DEFAULT_INDEX_LIMIT: usize = 25_000;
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

static FILE_CACHE: OnceLock<RwLock<Vec<FileEntry>>> = OnceLock::new();
static FULL_FILE_CACHE: OnceLock<RwLock<Vec<FileEntry>>> = OnceLock::new();
static FILE_INDEX_DEPTH: OnceLock<RwLock<usize>> = OnceLock::new();
static FILE_INDEX_LIMIT: OnceLock<RwLock<usize>> = OnceLock::new();
static FILE_INDEXING: AtomicBool = AtomicBool::new(false);
static FILE_INDEX_READY: AtomicBool = AtomicBool::new(false);
static FULL_FILE_INDEXING: AtomicBool = AtomicBool::new(false);
static FULL_FILE_INDEX_READY: AtomicBool = AtomicBool::new(false);
static IMAGE_PREVIEW_CACHE: OnceLock<Mutex<HashMap<String, ImagePreviewCacheEntry>>> =
    OnceLock::new();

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

fn file_cache() -> &'static RwLock<Vec<FileEntry>> {
    FILE_CACHE.get_or_init(|| RwLock::new(Vec::new()))
}

fn full_file_cache() -> &'static RwLock<Vec<FileEntry>> {
    FULL_FILE_CACHE.get_or_init(|| RwLock::new(Vec::new()))
}

fn file_index_depth() -> &'static RwLock<usize> {
    FILE_INDEX_DEPTH.get_or_init(|| RwLock::new(DEFAULT_FAST_MAX_DEPTH))
}

fn file_index_limit() -> &'static RwLock<usize> {
    FILE_INDEX_LIMIT.get_or_init(|| RwLock::new(DEFAULT_INDEX_LIMIT))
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

fn collect_file_entries(
    roots: &[String],
    max_depth: Option<usize>,
    max_entries: usize,
) -> Vec<FileEntry> {
    let mut files = Vec::new();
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
            if files.len() >= max_entries {
                break;
            }

            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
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

            let size_bytes = path.metadata().ok().map(|m| m.len()).unwrap_or(0);

            files.push(FileEntry {
                name: name.clone(),
                path: path_string.clone(),
                name_lower: name.to_lowercase(),
                path_lower: key,
                modified_unix: path_modified_unix(path),
                size_bytes,
            });
        }
    }

    files.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    files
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
            let key = path_string.to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key.clone());

            let size_bytes = path.metadata().ok().map(|m| m.len()).unwrap_or(0);

            entries.push(FileEntry {
                name: name.clone(),
                path: path_string.clone(),
                name_lower: name.to_lowercase(),
                path_lower: key,
                modified_unix: path_modified_unix(&path),
                size_bytes,
            });
        }
    }

    entries.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));
    entries
}

fn build_file_cache() -> Vec<FileEntry> {
    let max_entries = file_index_limit()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_INDEX_LIMIT);

    collect_file_entries(&windows_drive_roots(), None, max_entries)
}

fn build_fast_file_cache() -> Vec<FileEntry> {
    let depth = file_index_depth()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_FAST_MAX_DEPTH);

    let max_entries = file_index_limit()
        .read()
        .map(|v| *v)
        .unwrap_or(DEFAULT_INDEX_LIMIT);

    collect_file_entries(&user_relevant_roots(), Some(depth), max_entries)
}

pub fn set_file_index_options(max_depth: usize, max_entries: usize) -> Result<bool, String> {
    let safe_depth = max_depth.clamp(1, 20);
    let safe_entries = max_entries.clamp(2_000, 200_000);

    {
        let mut d = file_index_depth()
            .write()
            .map_err(|_| "file index depth lock poisoned")?;
        *d = safe_depth;
    }

    {
        let mut l = file_index_limit()
            .write()
            .map_err(|_| "file index limit lock poisoned")?;
        *l = safe_entries;
    }

    if let Ok(mut fast) = file_cache().write() {
        fast.clear();
    }

    if let Ok(mut full) = full_file_cache().write() {
        full.clear();
    }

    FILE_INDEX_READY.store(false, Ordering::Release);
    FULL_FILE_INDEX_READY.store(false, Ordering::Release);
    FILE_INDEXING.store(false, Ordering::Release);
    FULL_FILE_INDEXING.store(false, Ordering::Release);

    Ok(true)
}

fn ensure_background_indexing() {
    if FILE_INDEX_READY.load(Ordering::Acquire) {
        return;
    }

    if FILE_INDEXING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    if let Ok(mut cache) = file_cache().write() {
        if cache.is_empty() {
            *cache = seed_common_files();
        }
    }

    thread::spawn(|| {
        let fast_index = build_fast_file_cache();

        if let Ok(mut cache) = file_cache().write() {
            *cache = fast_index;
            FILE_INDEX_READY.store(true, Ordering::Release);
        }

        FILE_INDEXING.store(false, Ordering::Release);
    });
}

fn ensure_full_background_indexing() {
    if FULL_FILE_INDEX_READY.load(Ordering::Acquire) {
        return;
    }

    if FULL_FILE_INDEXING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    if let Ok(mut cache) = full_file_cache().write() {
        if cache.is_empty() {
            let seed = file_cache().read().map(|c| c.clone()).unwrap_or_default();
            *cache = if seed.is_empty() {
                seed_common_files()
            } else {
                seed
            };
        }
    }

    thread::spawn(|| {
        let full_index = build_file_cache();

        if let Ok(mut cache) = full_file_cache().write() {
            *cache = full_index;
            FULL_FILE_INDEX_READY.store(true, Ordering::Release);
        }

        FULL_FILE_INDEXING.store(false, Ordering::Release);
    });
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

pub fn get_file_preview(path: &str) -> Result<FilePreview, String> {
    // Canonicalize resolves ".." sequences and symlinks; fails if the file doesn't exist.
    let file_path = Path::new(path)
        .canonicalize()
        .map_err(|_| "file not found".to_string())?;

    if !file_path.is_file() {
        return Err("not a regular file".to_string());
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
                kind: "none".to_string(),
                data_url: None,
                text: Some("Image too large to preview".to_string()),
                truncated: None,
            });
        }

        let img = image::open(file_path).map_err(|e| e.to_string())?;
        let thumb = img.thumbnail(MAX_IMAGE_PREVIEW_DIM, MAX_IMAGE_PREVIEW_DIM);
        let mut cursor = Cursor::new(Vec::new());
        let dyn_image = DynamicImage::ImageRgba8(thumb.to_rgba8());
        dyn_image
            .write_to(&mut cursor, ImageOutputFormat::Png)
            .map_err(|e| e.to_string())?;
        let b64 = STANDARD.encode(cursor.into_inner());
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
        let text = String::from_utf8_lossy(&buffer).to_string();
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

pub fn search_files(query: &str) -> Result<Vec<AppInfo>, String> {
    let raw = query.trim();
    let is_full_scan = raw.starts_with('!');
    let q = if is_full_scan {
        raw.trim_start_matches('!').trim().to_lowercase()
    } else {
        raw.to_lowercase()
    };

    if is_full_scan {
        ensure_full_background_indexing();
    } else {
        ensure_background_indexing();
    }

    let cache_guard = if is_full_scan {
        full_file_cache()
            .read()
            .map_err(|_| "full file cache read lock poisoned")?
    } else {
        file_cache()
            .read()
            .map_err(|_| "file cache read lock poisoned")?
    };

    let mut matches: Vec<&FileEntry> = cache_guard
        .iter()
        .filter(|entry| {
            q.is_empty() || entry.name_lower.contains(&q) || entry.path_lower.contains(&q)
        })
        .collect();

    if !q.is_empty() {
        matches.sort_by(|a, b| {
            let rank_a = match_rank(a, &q);
            let rank_b = match_rank(b, &q);

            rank_a
                .cmp(&rank_b)
                .then_with(|| b.modified_unix.cmp(&a.modified_unix))
        });
    }

    let result = matches
        .into_iter()
        .take(MAX_FILE_RESULTS)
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
        .collect();

    Ok(result)
}
