use super::apps::AppInfo;
use arboard::{Clipboard, ImageData};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{DynamicImage, ImageFormat, ImageOutputFormat, RgbaImage};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_CLIPBOARD_HISTORY: usize = 100;
const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXT_PREVIEW_CHARS: usize = 4000;

#[derive(Clone, Debug)]
enum ClipboardPayload {
    Text(String),
    ImageDataUrl(String),
}

#[derive(Clone, Debug)]
struct ClipboardEntry {
    id: String,
    modified_unix: u64,
    fingerprint: u64,
    payload: ClipboardPayload,
}

#[derive(Default)]
struct ClipboardState {
    entries: Vec<ClipboardEntry>,
    /// Full-resolution PNGs by entry id; `ClipboardPayload` only holds the thumbnail.
    images: HashMap<String, Vec<u8>>,
}

static CLIPBOARD_STATE: OnceLock<Mutex<ClipboardState>> = OnceLock::new();
static ENTRY_COUNTER: AtomicU64 = AtomicU64::new(1);
static WATCHER_STARTED: AtomicBool = AtomicBool::new(false);

fn clipboard_state() -> &'static Mutex<ClipboardState> {
    CLIPBOARD_STATE.get_or_init(|| Mutex::new(ClipboardState::default()))
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn hash_text(s: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    "text".hash(&mut hasher);
    s.hash(&mut hasher);
    hasher.finish()
}

fn hash_image(bytes: &[u8], width: usize, height: usize) -> u64 {
    let mut hasher = DefaultHasher::new();
    "image".hash(&mut hasher);
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    bytes.hash(&mut hasher);
    hasher.finish()
}

fn image_to_data_url(bytes: &[u8], width: usize, height: usize) -> Option<String> {
    let rgba = RgbaImage::from_raw(width as u32, height as u32, bytes.to_vec())?;
    let thumb = DynamicImage::ImageRgba8(rgba).thumbnail(360, 220);

    let mut cursor = Cursor::new(Vec::new());
    if thumb.write_to(&mut cursor, ImageOutputFormat::Png).is_err() {
        return None;
    }

    let b64 = STANDARD.encode(cursor.into_inner());
    Some(format!("data:image/png;base64,{}", b64))
}

fn is_latest(state: &ClipboardState, fingerprint: u64) -> bool {
    state
        .entries
        .first()
        .is_some_and(|e| e.fingerprint == fingerprint)
}

fn push_history(state: &mut ClipboardState, payload: ClipboardPayload, fingerprint: u64) {
    if is_latest(state, fingerprint) {
        return;
    }

    let entry = ClipboardEntry {
        id: format!("clip-{}", ENTRY_COUNTER.fetch_add(1, Ordering::Relaxed)),
        modified_unix: now_unix_secs(),
        fingerprint,
        payload,
    };

    state.entries.insert(0, entry);
    enforce_limits(state, MAX_IMAGE_BYTES);
}

fn refresh_from_system_clipboard(state: &mut ClipboardState) {
    let mut clipboard = match Clipboard::new() {
        Ok(c) => c,
        Err(_) => return,
    };

    if let Ok(text) = clipboard.get_text() {
        let fingerprint = hash_text(&text);
        push_history(state, ClipboardPayload::Text(text), fingerprint);
        return;
    }

    if let Ok(image) = clipboard.get_image() {
        let raw = image.bytes.into_owned();
        push_image(state, &raw, image.width, image.height);
    }
}

fn ensure_clipboard_watcher() {
    if WATCHER_STARTED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    thread::spawn(|| loop {
        if let Ok(mut guard) = clipboard_state().lock() {
            refresh_from_system_clipboard(&mut guard);
        }
        thread::sleep(Duration::from_millis(450));
    });
}

fn entry_matches_query(entry: &ClipboardEntry, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    let q = query.to_lowercase();
    match &entry.payload {
        ClipboardPayload::Text(t) => t.to_lowercase().contains(&q),
        ClipboardPayload::ImageDataUrl(_) => "image".contains(&q) || "clipboard".contains(&q),
    }
}

fn build_name(payload: &ClipboardPayload) -> String {
    match payload {
        ClipboardPayload::Text(text) => {
            let first_line = text.lines().next().unwrap_or("").trim();
            if first_line.is_empty() {
                "Clipboard Text".to_string()
            } else {
                let mut s = first_line.chars().take(42).collect::<String>();
                if first_line.chars().count() > 42 {
                    s.push('…');
                }
                s
            }
        }
        ClipboardPayload::ImageDataUrl(_) => "Clipboard Image".to_string(),
    }
}

fn payload_char_count(payload: &ClipboardPayload) -> u64 {
    match payload {
        ClipboardPayload::Text(text) => text.chars().count() as u64,
        ClipboardPayload::ImageDataUrl(_) => 0,
    }
}

fn entry_to_app_info(entry: &ClipboardEntry) -> AppInfo {
    let (clip_type, clip_text, clip_image) = match &entry.payload {
        ClipboardPayload::Text(t) => {
            let preview: String = t.chars().take(MAX_TEXT_PREVIEW_CHARS).collect();
            ("text", Some(preview), None)
        }
        ClipboardPayload::ImageDataUrl(url) => ("image", None, Some(url.clone())),
    };

    AppInfo {
        name: build_name(&entry.payload),
        path: String::new(),
        kind: "Clipboard".to_string(),
        icon: None,
        size_bytes: None,
        entry_id: Some(entry.id.clone()),
        char_count: Some(payload_char_count(&entry.payload)),
        clipboard_text: clip_text,
        clipboard_image_data_url: clip_image,
        clipboard_type: Some(clip_type.to_string()),
    }
}

#[derive(Debug, PartialEq)]
enum CopyContent {
    Text(String),
    Png(Vec<u8>),
}

fn copy_content(state: &ClipboardState, entry_id: &str) -> Result<CopyContent, String> {
    let entry = state
        .entries
        .iter()
        .find(|e| e.id == entry_id)
        .ok_or("clipboard entry not found")?;

    match &entry.payload {
        ClipboardPayload::Text(text) => Ok(CopyContent::Text(text.clone())),
        ClipboardPayload::ImageDataUrl(_) => state
            .images
            .get(entry_id)
            .map(|png| CopyContent::Png(png.clone()))
            .ok_or_else(|| "clipboard image not available".to_string()),
    }
}

fn decode_rgba(png: &[u8]) -> Result<RgbaImage, String> {
    image::load_from_memory_with_format(png, ImageFormat::Png)
        .map(|img| img.into_rgba8())
        .map_err(|e| e.to_string())
}

fn encode_png(raw: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    RgbaImage::from_raw(width as u32, height as u32, raw.to_vec())?
        .write_to(&mut cursor, ImageOutputFormat::Png)
        .ok()?;
    Some(cursor.into_inner())
}

fn push_image(state: &mut ClipboardState, raw: &[u8], width: usize, height: usize) {
    let fingerprint = hash_image(raw, width, height);
    // The watcher polls, so skip re-encoding an image that is already the latest entry.
    if is_latest(state, fingerprint) {
        return;
    }

    let (Some(thumb), Some(png)) = (
        image_to_data_url(raw, width, height),
        encode_png(raw, width, height),
    ) else {
        return;
    };

    push_history(state, ClipboardPayload::ImageDataUrl(thumb), fingerprint);
    let id = state.entries[0].id.clone();
    state.images.insert(id, png);
    enforce_limits(state, MAX_IMAGE_BYTES);
}

fn remove_entry(state: &mut ClipboardState, entry_id: &str) -> bool {
    let before = state.entries.len();
    state.entries.retain(|e| e.id != entry_id);
    state.images.remove(entry_id);
    state.entries.len() != before
}

/// Caps history length and image memory, dropping the oldest entries but never the newest.
fn enforce_limits(state: &mut ClipboardState, max_image_bytes: usize) {
    while state.entries.len() > MAX_CLIPBOARD_HISTORY {
        if let Some(entry) = state.entries.pop() {
            state.images.remove(&entry.id);
        }
    }

    while state.images.values().map(Vec::len).sum::<usize>() > max_image_bytes {
        let oldest = state
            .entries
            .iter()
            .skip(1)
            .rev()
            .find(|e| state.images.contains_key(&e.id))
            .map(|e| e.id.clone());

        match oldest {
            Some(id) => remove_entry(state, &id),
            None => break,
        };
    }
}

/// Puts the original text or full-resolution image back on the system clipboard.
pub fn copy_clipboard_item(entry_id: &str) -> Result<bool, String> {
    // Held until the write finishes: the watcher polls under this lock, and a concurrent
    // open/close from another thread of this process closes the clipboard mid-write.
    let guard = clipboard_state()
        .lock()
        .map_err(|_| "clipboard state lock poisoned")?;

    match copy_content(&guard, entry_id)? {
        CopyContent::Text(text) => Clipboard::new().and_then(|mut c| c.set_text(text)),
        CopyContent::Png(png) => {
            let rgba = decode_rgba(&png)?;
            let image = ImageData {
                width: rgba.width() as usize,
                height: rgba.height() as usize,
                bytes: rgba.into_raw().into(),
            };
            Clipboard::new().and_then(|mut c| c.set_image(image))
        }
    }
    .map_err(|e| e.to_string())?;

    Ok(true)
}

pub fn search_clipboard(query: &str) -> Result<Vec<AppInfo>, String> {
    ensure_clipboard_watcher();

    let mut guard = clipboard_state()
        .lock()
        .map_err(|_| "clipboard state lock poisoned")?;

    refresh_from_system_clipboard(&mut guard);

    let q = query.trim();

    let mut entries = guard.entries.clone();
    entries.sort_by(|a, b| b.modified_unix.cmp(&a.modified_unix));

    let result = entries
        .into_iter()
        .filter(|entry| entry_matches_query(entry, q))
        .take(80)
        .map(|entry| entry_to_app_info(&entry))
        .collect();

    Ok(result)
}

pub fn delete_clipboard_item(entry_id: &str) -> Result<bool, String> {
    let mut guard = clipboard_state()
        .lock()
        .map_err(|_| "clipboard state lock poisoned")?;

    Ok(remove_entry(&mut guard, entry_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_name_for_text_and_image() {
        let text = ClipboardPayload::Text("Hello world\nnext line".to_string());
        let image = ClipboardPayload::ImageDataUrl("data:image/png;base64,AA==".to_string());

        assert_eq!(build_name(&text), "Hello world");
        assert_eq!(build_name(&image), "Clipboard Image");
    }

    #[test]
    fn payload_char_count_counts_text_only() {
        let text = ClipboardPayload::Text("abc123".to_string());
        let image = ClipboardPayload::ImageDataUrl("data:image/png;base64,AA==".to_string());

        assert_eq!(payload_char_count(&text), 6);
        assert_eq!(payload_char_count(&image), 0);
    }

    #[test]
    fn entry_matches_query_for_text_and_image() {
        let text_entry = ClipboardEntry {
            id: "1".into(),
            modified_unix: 0,
            fingerprint: 1,
            payload: ClipboardPayload::Text("Notion Notes".into()),
        };
        let image_entry = ClipboardEntry {
            id: "2".into(),
            modified_unix: 0,
            fingerprint: 2,
            payload: ClipboardPayload::ImageDataUrl("data:image/png;base64,AA==".into()),
        };

        assert!(entry_matches_query(&text_entry, "notion"));
        assert!(!entry_matches_query(&text_entry, "chrome"));
        assert!(entry_matches_query(&image_entry, "image"));
        assert!(entry_matches_query(&image_entry, "clipboard"));
    }

    #[test]
    fn push_history_deduplicates_latest_and_respects_max_len() {
        let mut state = ClipboardState::default();

        push_history(
            &mut state,
            ClipboardPayload::Text("same".into()),
            hash_text("same"),
        );
        push_history(
            &mut state,
            ClipboardPayload::Text("same".into()),
            hash_text("same"),
        );
        assert_eq!(state.entries.len(), 1);

        for i in 0..(MAX_CLIPBOARD_HISTORY + 10) {
            let text = format!("item-{i}");
            let fp = hash_text(&text);
            push_history(&mut state, ClipboardPayload::Text(text), fp);
        }

        assert_eq!(state.entries.len(), MAX_CLIPBOARD_HISTORY);
    }

    #[test]
    fn image_to_data_url_generates_png_prefix() {
        // 1x1 RGBA pixel (red)
        let bytes = vec![255_u8, 0, 0, 255];
        let out = image_to_data_url(&bytes, 1, 1).expect("data url");
        assert!(out.starts_with("data:image/png;base64,"));
    }

    fn push_text(state: &mut ClipboardState, text: &str) -> String {
        push_history(state, ClipboardPayload::Text(text.into()), hash_text(text));
        state.entries[0].id.clone()
    }

    fn noise(width: usize, height: usize, seed: u8) -> Vec<u8> {
        (0..width * height)
            .flat_map(|i| [i as u8, (i / 7) as u8, seed, 255])
            .collect()
    }

    #[test]
    fn copy_returns_full_text_beyond_preview_limit() {
        let mut state = ClipboardState::default();
        let text = "ế".repeat(5_000);
        let id = push_text(&mut state, &text);

        assert_eq!(
            copy_content(&state, &id),
            Ok(CopyContent::Text("ế".repeat(5_000)))
        );
    }

    #[test]
    fn copy_unknown_id_is_an_error() {
        let state = ClipboardState::default();
        assert_eq!(
            copy_content(&state, "clip-none"),
            Err("clipboard entry not found".to_string())
        );
    }

    #[test]
    fn preview_is_truncated_but_char_count_is_not() {
        let mut state = ClipboardState::default();
        push_text(&mut state, &"a".repeat(5_000));

        let info = entry_to_app_info(&state.entries[0]);
        assert_eq!(info.clipboard_text.unwrap().len(), 4_000);
        assert_eq!(info.char_count, Some(5_000));
    }

    #[test]
    fn image_copy_round_trips_every_pixel_at_full_size() {
        let mut state = ClipboardState::default();
        let raw = noise(800, 500, 9);
        push_image(&mut state, &raw, 800, 500);

        let id = state.entries.first().expect("entry").id.clone();
        let png = match copy_content(&state, &id).expect("content") {
            CopyContent::Png(png) => png,
            other => panic!("expected image, got {other:?}"),
        };
        let rgba = decode_rgba(&png).expect("decode");
        assert_eq!(rgba.dimensions(), (800, 500));
        assert!(rgba.into_raw() == raw);
    }

    #[test]
    fn repeated_image_is_stored_once() {
        let mut state = ClipboardState::default();
        let raw = noise(4, 4, 1);
        push_image(&mut state, &raw, 4, 4);
        push_image(&mut state, &raw, 4, 4);
        assert_eq!((state.entries.len(), state.images.len()), (1, 1));
    }

    #[test]
    fn malformed_image_is_ignored() {
        let mut state = ClipboardState::default();
        push_image(&mut state, &[1, 2, 3], 4, 4);
        assert_eq!((state.entries.len(), state.images.len()), (0, 0));
    }

    #[test]
    fn image_budget_drops_oldest_image_but_keeps_text_and_newest() {
        let mut state = ClipboardState::default();
        push_image(&mut state, &noise(8, 8, 1), 8, 8);
        let oldest = state.entries.first().expect("entry").id.clone();
        let text = push_text(&mut state, "keep me");
        push_image(&mut state, &noise(8, 8, 2), 8, 8);
        let newest = state.entries[0].id.clone();

        enforce_limits(&mut state, 1);

        let ids: Vec<&str> = state.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, [newest.as_str(), text.as_str()]);
        assert!(!state.images.contains_key(&oldest));
        assert!(state.images.contains_key(&newest));
    }

    #[test]
    fn deleting_an_entry_frees_its_image() {
        let mut state = ClipboardState::default();
        push_image(&mut state, &noise(4, 4, 1), 4, 4);
        let id = state.entries.first().expect("entry").id.clone();

        assert!(remove_entry(&mut state, &id));
        assert!(state.images.is_empty());
        assert!(!remove_entry(&mut state, &id));
    }

    #[test]
    fn ageing_out_of_history_frees_the_image() {
        let mut state = ClipboardState::default();
        push_image(&mut state, &noise(4, 4, 1), 4, 4);
        assert_eq!(state.images.len(), 1);
        for i in 0..MAX_CLIPBOARD_HISTORY {
            push_text(&mut state, &format!("t{i}"));
        }
        assert!(state.images.is_empty());
    }
}
