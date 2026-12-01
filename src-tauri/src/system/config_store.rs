use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tauri::Manager;

fn app_storage_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    Ok(root)
}

fn config_file_path(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app_storage_root(app)?;
    let dir = root.join("config");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

fn assets_dir_path(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app_storage_root(app)?;
    let dir = root.join("assets").join("backgrounds");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn font_assets_dir_path(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app_storage_root(app)?;
    let dir = root.join("assets").join("fonts");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn safe_ext(file_name: &str) -> &'static str {
    let lower = file_name.to_lowercase();
    if lower.ends_with(".png") {
        "png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "jpg"
    } else {
        "png"
    }
}

fn safe_font_ext(file_name: &str) -> &'static str {
    let lower = file_name.to_lowercase();
    if lower.ends_with(".ttf") {
        "ttf"
    } else if lower.ends_with(".otf") {
        "otf"
    } else if lower.ends_with(".woff2") {
        "woff2"
    } else if lower.ends_with(".woff") {
        "woff"
    } else {
        "ttf"
    }
}

pub fn save_config_json(app: &AppHandle, config_json: &str) -> Result<bool, String> {
    let path = config_file_path(app)?;
    fs::write(path, config_json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(true)
}

pub fn load_config_json(app: &AppHandle) -> Result<Option<String>, String> {
    read_optional(&config_file_path(app)?)
}

pub fn save_background_image_asset(
    app: &AppHandle,
    file_name: &str,
    data_base64: &str,
) -> Result<String, String> {
    write_asset(
        &assets_dir_path(app)?,
        "bg",
        safe_ext(file_name),
        data_base64,
    )
}

pub fn save_font_asset(
    app: &AppHandle,
    file_name: &str,
    data_base64: &str,
) -> Result<String, String> {
    write_asset(
        &font_assets_dir_path(app)?,
        "font",
        safe_font_ext(file_name),
        data_base64,
    )
}

/// The stored name is generated, so a user-supplied file name can never escape `dir`.
fn write_asset(dir: &Path, prefix: &str, ext: &str, data_base64: &str) -> Result<String, String> {
    let bytes = STANDARD.decode(data_base64).map_err(|e| e.to_string())?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    let path = dir.join(format!("{prefix}_{now}.{ext}"));
    fs::write(&path, bytes).map_err(|e| e.to_string())?;

    Ok(path.to_string_lossy().to_string())
}

fn read_optional(path: &Path) -> Result<Option<String>, String> {
    if !path.exists() {
        return Ok(None);
    }

    fs::read_to_string(path)
        .map(Some)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("focux_{label}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn extensions_are_allow_listed() {
        for (name, want) in [
            ("a.PNG", "png"),
            ("a.jpeg", "jpg"),
            ("a.jpg", "jpg"),
            ("../../evil.exe", "png"),
        ] {
            assert_eq!(safe_ext(name), want, "{name}");
        }
        for (name, want) in [
            ("a.TTF", "ttf"),
            ("a.otf", "otf"),
            ("a.woff", "woff"),
            ("a.woff2", "woff2"),
            ("evil.exe", "ttf"),
        ] {
            assert_eq!(safe_font_ext(name), want, "{name}");
        }
    }

    #[test]
    fn write_asset_stores_decoded_bytes_inside_dir() {
        let dir = TempDir::new("asset");
        let path = write_asset(&dir.0, "bg", "png", "aGVsbG8=").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"hello");
        assert_eq!(Path::new(&path).parent(), Some(dir.0.as_path()));
    }

    #[test]
    fn invalid_base64_writes_nothing() {
        let dir = TempDir::new("asset_bad");
        assert!(write_asset(&dir.0, "bg", "png", "***").is_err());
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
    }

    #[test]
    fn read_optional_distinguishes_missing_from_unreadable() {
        let dir = TempDir::new("read");
        let path = dir.0.join("config.json");
        assert_eq!(read_optional(&path), Ok(None));
        fs::write(&path, "{}").unwrap();
        assert_eq!(read_optional(&path), Ok(Some("{}".to_string())));
        fs::write(&path, [0xff, 0xfe]).unwrap();
        assert!(read_optional(&path).is_err());
    }
}
