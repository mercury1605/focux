use std::fs;
use std::path::{Path, PathBuf};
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

pub fn save_config_json(app: &AppHandle, config_json: &str) -> Result<bool, String> {
    let path = config_file_path(app)?;
    fs::write(path, config_json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(true)
}

pub fn load_config_json(app: &AppHandle) -> Result<Option<String>, String> {
    read_optional(&config_file_path(app)?)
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
