use super::apps::AppInfo;
use super::index::search_key;
use arboard::{Clipboard, ImageData};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{DynamicImage, ImageFormat, ImageOutputFormat, RgbaImage};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::w;
use windows::Win32::Foundation::{HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

const MAX_CLIPBOARD_HISTORY: usize = 100;
const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXT_PREVIEW_CHARS: usize = 4000;
/// How long a search waits for new clipboard content: enough for a normal copy to show at once.
const SEARCH_REFRESH_LIMIT: Duration = Duration::from_millis(200);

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
    /// Clipboard sequence number of the last write handled, recorded or not.
    last_sequence: Option<u32>,
}

static CLIPBOARD_STATE: OnceLock<Mutex<ClipboardState>> = OnceLock::new();
/// Held around every use of the system clipboard: an open or close from another thread of this
/// process closes it for the thread that is using it. The program that owns the content can keep a
/// reader waiting for seconds, so never wait for this lock while holding `CLIPBOARD_STATE`.
static SYSTEM_CLIPBOARD: Mutex<()> = Mutex::new(());
static ENTRY_COUNTER: AtomicU64 = AtomicU64::new(1);
static WATCHER_STARTED: AtomicBool = AtomicBool::new(false);

fn clipboard_state() -> &'static Mutex<ClipboardState> {
    CLIPBOARD_STATE.get_or_init(|| Mutex::new(ClipboardState::default()))
}

fn lock_system_clipboard() -> MutexGuard<'static, ()> {
    // The lock guards no data, so a panic while it was held left nothing broken behind.
    SYSTEM_CLIPBOARD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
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

/// Moves the entry holding `fingerprint` to the top with a fresh time, keeping its id and image.
/// Returns whether the history had one.
fn bring_to_front(state: &mut ClipboardState, fingerprint: u64) -> bool {
    let Some(index) = state.entries.iter().position(|e| e.fingerprint == fingerprint) else {
        return false;
    };
    let mut entry = state.entries.remove(index);
    entry.modified_unix = now_unix_secs();
    state.entries.insert(0, entry);
    true
}

fn push_history(state: &mut ClipboardState, payload: ClipboardPayload, fingerprint: u64) {
    if bring_to_front(state, fingerprint) {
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

/// What one look at the system clipboard found.
enum Read {
    /// Held by another process; try the same write again on the next poll.
    Busy,
    /// Marked by its owner as not to be recorded.
    Excluded,
    Empty,
    Text(String),
    Image {
        raw: Vec<u8>,
        width: usize,
        height: usize,
    },
}

/// Records the clipboard write numbered `sequence`, reading it through `read`.
fn observe(state: &mut ClipboardState, sequence: u32, read: impl FnOnce() -> Read) {
    if state.last_sequence == Some(sequence) {
        return;
    }

    match read() {
        Read::Busy => return,
        Read::Excluded | Read::Empty => {}
        Read::Text(text) => {
            let fingerprint = hash_text(&text);
            push_history(state, ClipboardPayload::Text(text), fingerprint);
        }
        Read::Image { raw, width, height } => push_image(state, &raw, width, height),
    }
    state.last_sequence = Some(sequence);
}

/// Closes the clipboard when dropped, so no return path leaves it open for other apps.
struct OpenClipboardGuard;

impl Drop for OpenClipboardGuard {
    fn drop(&mut self) {
        // SAFETY: only created after `OpenClipboard` succeeded on this thread.
        let _ = unsafe { CloseClipboard() };
    }
}

/// Windows' markers for content that clipboard monitors and history must skip:
/// (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`).
fn marker_formats() -> (u32, u32) {
    static FORMATS: OnceLock<(u32, u32)> = OnceLock::new();
    *FORMATS.get_or_init(|| {
        // SAFETY: valid, null-terminated wide string literals.
        unsafe {
            (
                RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")),
                RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")),
            )
        }
    })
}

/// `Some(Excluded)` or `Some(Busy)` if the content must not be read now, `None` if it may.
fn check_markers() -> Option<Read> {
    let (exclude, can_include) = marker_formats();
    // SAFETY: the clipboard is opened only here and closed by the guard on every path; the
    // locked pointer is read only within the size `GlobalSize` reports, then unlocked.
    unsafe {
        if IsClipboardFormatAvailable(exclude).is_ok() {
            return Some(Read::Excluded);
        }
        if IsClipboardFormatAvailable(can_include).is_err() {
            return None;
        }

        if OpenClipboard(HWND(0)).is_err() {
            return Some(Read::Busy);
        }
        let _guard = OpenClipboardGuard;

        // A marker that cannot be read is treated as "do not record".
        let Ok(handle) = GetClipboardData(can_include) else {
            return Some(Read::Excluded);
        };
        let memory = HGLOBAL(handle.0 as *mut std::ffi::c_void);
        if GlobalSize(memory) < 4 {
            return Some(Read::Excluded);
        }
        let ptr = GlobalLock(memory) as *const u32;
        if ptr.is_null() {
            return Some(Read::Excluded);
        }
        let allowed = ptr.read_unaligned();
        let _ = GlobalUnlock(memory);

        (allowed == 0).then_some(Read::Excluded)
    }
}

fn read_system() -> Read {
    if let Some(read) = check_markers() {
        return read;
    }

    let Ok(mut clipboard) = Clipboard::new() else {
        return Read::Busy;
    };

    match clipboard.get_text() {
        Ok(text) => return Read::Text(text),
        Err(arboard::Error::ClipboardOccupied) => return Read::Busy,
        Err(_) => {}
    }

    match clipboard.get_image() {
        Ok(image) => Read::Image {
            raw: image.bytes.into_owned(),
            width: image.width,
            height: image.height,
        },
        Err(arboard::Error::ClipboardOccupied) => Read::Busy,
        Err(_) => Read::Empty,
    }
}

/// What `read` found, or `Busy` if the clipboard was written since `sequence` was taken: the
/// markers it checked may then belong to other content than the content it returned.
fn read_if_unchanged(
    sequence: u32,
    read: impl FnOnce() -> Read,
    current_sequence: impl FnOnce() -> u32,
) -> Read {
    let content = read();
    if current_sequence() == sequence {
        content
    } else {
        Read::Busy
    }
}

/// `observe` on the shared history, which stays unlocked during `read`. Calls must not overlap.
fn refresh(state: &Mutex<ClipboardState>, sequence: u32, read: impl FnOnce() -> Read) {
    match state.lock() {
        Ok(history) if history.last_sequence != Some(sequence) => {}
        _ => return,
    }
    let content = read();
    if let Ok(mut history) = state.lock() {
        observe(&mut history, sequence, || content);
    }
}

fn refresh_from_system_clipboard() {
    let _clipboard = lock_system_clipboard();
    // SAFETY: no preconditions; only reads a counter.
    let current_sequence = || unsafe { GetClipboardSequenceNumber() };
    let sequence = current_sequence();
    refresh(clipboard_state(), sequence, || {
        read_if_unchanged(sequence, read_system, current_sequence)
    });
}

/// Starts polling the system clipboard; later calls do nothing.
pub fn start_clipboard_watcher() {
    if WATCHER_STARTED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    thread::spawn(|| loop {
        refresh_from_system_clipboard();
        thread::sleep(Duration::from_millis(450));
    });
}

fn entry_matches_query(entry: &ClipboardEntry, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    let q = search_key(query);
    match &entry.payload {
        ClipboardPayload::Text(t) => search_key(t).contains(&q),
        // Its title on screen, in English and Vietnamese.
        ClipboardPayload::ImageDataUrl(_) => {
            ["clipboard image", "ảnh clipboard"].iter().any(|title| title.contains(&q))
        }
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
    // An image already in the history moves up without being encoded again.
    if bring_to_front(state, fingerprint) {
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
    let history = clipboard_state()
        .lock()
        .map_err(|_| "clipboard state lock poisoned")?;
    let content = copy_content(&history, entry_id)?;
    drop(history); // before waiting for the clipboard

    let _clipboard = lock_system_clipboard();
    match content {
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

/// Lists the history after `refresh`, or without its result if that takes longer than `limit`:
/// it then ends in the background and the next search shows what it found.
fn search_history(
    state: &Mutex<ClipboardState>,
    query: &str,
    limit: Duration,
    refresh: impl FnOnce() + Send + 'static,
) -> Result<Vec<AppInfo>, String> {
    let (done, finished) = channel();
    thread::spawn(move || {
        refresh();
        let _ = done.send(()); // Fails if the search no longer waits.
    });
    let _ = finished.recv_timeout(limit);

    let guard = state.lock().map_err(|_| "clipboard state lock poisoned")?;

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

pub fn search_clipboard(query: &str) -> Result<Vec<AppInfo>, String> {
    search_history(
        clipboard_state(),
        query,
        SEARCH_REFRESH_LIMIT,
        refresh_from_system_clipboard,
    )
}

pub fn delete_clipboard_item(entry_id: &str) -> Result<bool, String> {
    let mut guard = clipboard_state()
        .lock()
        .map_err(|_| "clipboard state lock poisoned")?;

    Ok(remove_entry(&mut guard, entry_id))
}

#[cfg(test)]
mod tests {
    use super::super::index::SPELLINGS;
    use super::*;
    use std::cell::Cell;
    use std::sync::Arc;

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
        assert!(entry_matches_query(&image_entry, "Ảnh clipboard"));
        assert!(entry_matches_query(&image_entry, "clipboard image"));
        assert!(entry_matches_query(&image_entry, "image"));
        assert!(entry_matches_query(&image_entry, "clipboard"));
    }

    #[test]
    fn accented_text_is_found_in_every_unicode_spelling() {
        let entry = |payload| ClipboardEntry {
            id: "1".into(),
            modified_unix: 0,
            fingerprint: 1,
            payload,
        };
        for text in SPELLINGS {
            for query in SPELLINGS {
                assert!(
                    entry_matches_query(&entry(ClipboardPayload::Text(text.into())), query),
                    "{} in {}",
                    query.escape_unicode(),
                    text.escape_unicode()
                );
            }
        }
        let image = entry(ClipboardPayload::ImageDataUrl(String::new()));
        assert!(entry_matches_query(&image, "a\u{309}nh"));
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

    fn read_text(text: &str) -> impl FnOnce() -> Read + '_ {
        move || Read::Text(text.into())
    }

    fn texts(state: &ClipboardState) -> Vec<String> {
        state
            .entries
            .iter()
            .map(|e| match &e.payload {
                ClipboardPayload::Text(t) => t.clone(),
                ClipboardPayload::ImageDataUrl(_) => "<image>".into(),
            })
            .collect()
    }

    #[test]
    fn deleted_entry_stays_deleted_until_the_next_write() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, read_text("secret"));
        let id = state.entries[0].id.clone();
        remove_entry(&mut state, &id);

        let mut reads = 0;
        observe(&mut state, 1, || {
            reads += 1;
            Read::Text("secret".into())
        });
        assert!(texts(&state).is_empty());
        assert_eq!(reads, 0, "an unchanged sequence must not read the clipboard");
    }

    #[test]
    fn same_content_copied_again_after_delete_is_recorded() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, read_text("a"));
        let id = state.entries[0].id.clone();
        remove_entry(&mut state, &id);

        observe(&mut state, 2, read_text("a"));
        assert_eq!(texts(&state), ["a"]);
    }

    #[test]
    fn new_write_equal_to_newest_entry_adds_nothing() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, read_text("a"));
        observe(&mut state, 2, read_text("a"));
        assert_eq!(texts(&state), ["a"]);
    }

    #[test]
    fn excluded_write_is_never_recorded_or_read_again() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, || Read::Excluded);

        let mut reads = 0;
        observe(&mut state, 1, || {
            reads += 1;
            Read::Text("secret".into())
        });
        assert!(texts(&state).is_empty());
        assert_eq!(reads, 0);
    }

    #[test]
    fn busy_clipboard_is_read_again_on_the_next_poll() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, || Read::Busy);
        assert!(texts(&state).is_empty());

        observe(&mut state, 1, read_text("a"));
        assert_eq!(texts(&state), ["a"]);
    }

    /// One poll of a clipboard whose number is `sequence`; `read` may write to it.
    fn poll(state: &mut ClipboardState, sequence: &Cell<u32>, read: impl FnOnce() -> Read) {
        let before = sequence.get();
        observe(state, before, || {
            read_if_unchanged(before, read, || sequence.get())
        });
    }

    #[test]
    fn text_marked_while_it_is_read_is_never_recorded() {
        let mut state = ClipboardState::default();
        let sequence = Cell::new(1);
        poll(&mut state, &sequence, || {
            sequence.set(2); // The owner adds its marker after the markers were checked.
            Read::Text("secret".into())
        });
        assert!(texts(&state).is_empty());
        assert_eq!(state.last_sequence, None);

        poll(&mut state, &sequence, || Read::Excluded);
        assert!(texts(&state).is_empty());
        assert_eq!(state.last_sequence, Some(2));
    }

    #[test]
    fn image_written_while_it_is_read_is_not_recorded() {
        let mut state = ClipboardState::default();
        let sequence = Cell::new(1);
        poll(&mut state, &sequence, || {
            sequence.set(2);
            Read::Image {
                raw: noise(4, 4, 1),
                width: 4,
                height: 4,
            }
        });
        assert!(texts(&state).is_empty());
        assert_eq!(state.last_sequence, None);
    }

    #[test]
    fn plain_text_written_while_it_is_read_is_recorded_once_on_the_next_poll() {
        let mut state = ClipboardState::default();
        let sequence = Cell::new(1);
        poll(&mut state, &sequence, || {
            sequence.set(2);
            Read::Text("a".into())
        });
        assert!(texts(&state).is_empty());

        poll(&mut state, &sequence, read_text("a"));
        assert_eq!(texts(&state), ["a"]);
        assert_eq!(state.last_sequence, Some(2));
    }

    #[test]
    fn text_and_image_writes_are_recorded_newest_first() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, read_text("a"));
        observe(&mut state, 2, || Read::Image {
            raw: noise(4, 4, 1),
            width: 4,
            height: 4,
        });
        assert_eq!(texts(&state), ["<image>", "a"]);
    }

    #[test]
    fn content_already_in_history_moves_to_the_top() {
        let mut state = ClipboardState::default();
        observe(&mut state, 1, read_text("a"));
        observe(&mut state, 2, read_text("b"));
        let id = state.entries[1].id.clone();

        observe(&mut state, 3, read_text("a"));
        assert_eq!(texts(&state), ["a", "b"]);
        assert_eq!(state.entries[0].id, id, "same entry, not a copy");
    }

    #[test]
    fn image_already_in_history_moves_to_the_top_with_its_full_image() {
        let mut state = ClipboardState::default();
        let raw = noise(4, 4, 1);
        push_image(&mut state, &raw, 4, 4);
        let id = state.entries[0].id.clone();
        push_text(&mut state, "a");

        push_image(&mut state, &raw, 4, 4);
        assert_eq!(texts(&state), ["<image>", "a"]);
        assert_eq!(state.entries[0].id, id);
        assert!(state.images.contains_key(&id));
    }

    #[test]
    fn history_is_not_locked_while_the_clipboard_is_read() {
        let state = Mutex::new(ClipboardState::default());
        let mut free = false;
        refresh(&state, 1, || {
            free = state.try_lock().is_ok();
            Read::Text("a".into())
        });
        assert!(free, "a slow clipboard owner would block search, copy and delete");
        assert_eq!(texts(&state.lock().unwrap()), ["a"]);
    }

    #[test]
    fn refresh_reads_each_write_once_and_retries_a_busy_clipboard() {
        let state = Mutex::new(ClipboardState::default());
        refresh(&state, 1, read_text("a"));
        let id = state.lock().unwrap().entries[0].id.clone();
        remove_entry(&mut state.lock().unwrap(), &id);

        refresh(&state, 1, || panic!("an unchanged sequence must not read the clipboard"));
        assert!(texts(&state.lock().unwrap()).is_empty());

        refresh(&state, 2, || Read::Busy);
        assert_eq!(state.lock().unwrap().last_sequence, Some(1));
        refresh(&state, 2, read_text("b"));
        assert_eq!(texts(&state.lock().unwrap()), ["b"]);
    }

    fn names(found: Result<Vec<AppInfo>, String>) -> Vec<String> {
        found.unwrap().into_iter().map(|item| item.name).collect()
    }

    #[test]
    fn search_shows_a_write_made_just_before_it() {
        let state = Arc::new(Mutex::new(ClipboardState::default()));
        let shared = state.clone();
        let found = search_history(&state, "", Duration::from_secs(10), move || {
            refresh(&shared, 1, read_text("new"));
        });
        assert_eq!(names(found), ["new"]);
    }

    #[test]
    fn search_does_not_wait_for_slow_content_which_is_recorded_later() {
        let state = Arc::new(Mutex::new(ClipboardState::default()));
        push_text(&mut state.lock().unwrap(), "old");
        let (deliver, delivery) = channel::<()>();
        let (done, finished) = channel();

        let shared = state.clone();
        let found = search_history(&state, "", Duration::from_millis(50), move || {
            refresh(&shared, 1, || {
                let _ = delivery.recv_timeout(Duration::from_secs(5));
                Read::Text("late".into())
            });
            let _ = done.send(());
        });
        assert_eq!(names(found), ["old"]);

        let _ = deliver.send(());
        finished.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(texts(&state.lock().unwrap()), ["late", "old"]);
    }
}
