// src-tauri/src/system/apps.rs
use super::icon::get_icon_base64_cached;
use directories::{BaseDirs, UserDirs};
use serde::{Deserialize, Serialize};
use std::path::Path;
use walkdir::WalkDir;

/// Finds `Desktop\Tools\App\app.exe`, but does not walk whole project folders.
const DESKTOP_MAX_DEPTH: usize = 3;

// Khai báo cấu trúc dữ liệu sẽ trả về cho Frontend
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppInfo {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub icon: Option<String>, // Thêm trường icon (Base64 string)
    #[serde(rename = "sizeBytes", skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    #[serde(rename = "entryId", skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
    #[serde(rename = "charCount", skip_serializing_if = "Option::is_none")]
    pub char_count: Option<u64>,
    #[serde(rename = "clipboardText", skip_serializing_if = "Option::is_none")]
    pub clipboard_text: Option<String>,
    #[serde(
        rename = "clipboardImageDataUrl",
        skip_serializing_if = "Option::is_none"
    )]
    pub clipboard_image_data_url: Option<String>,
    #[serde(rename = "clipboardType", skip_serializing_if = "Option::is_none")]
    pub clipboard_type: Option<String>,
}

/// Results from a background index. `scanning`: a scan is running, so more may turn up.
#[derive(Debug, Serialize)]
pub struct SearchResults {
    pub items: Vec<AppInfo>,
    pub scanning: bool,
}

pub fn get_installed_apps() -> Vec<AppInfo> {
    let mut apps = Vec::new();

    // 1. Dùng BaseDirs cho các thư mục hệ thống (AppData)
    if let Some(base_dirs) = BaseDirs::new() {
        // Start Menu của User (%APPDATA%\Microsoft\Windows\Start Menu\Programs)
        let user_start_menu = base_dirs
            .data_dir()
            .join("Microsoft\\Windows\\Start Menu\\Programs");
        scan_directory(&user_start_menu, usize::MAX, &mut apps);
    }

    // 2. Dùng UserDirs cho các thư mục cá nhân (Desktop)
    if let Some(user_dirs) = UserDirs::new() {
        // user_dirs.desktop_dir() trả về một Option<&Path>, nên ta dùng if let để an toàn
        if let Some(user_desktop) = user_dirs.desktop_dir() {
            scan_directory(user_desktop, DESKTOP_MAX_DEPTH, &mut apps);
        }
    }

    // Start Menu chung của Hệ thống (C:\ProgramData\...)
    let system_start_menu = Path::new("C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs");
    scan_directory(system_start_menu, usize::MAX, &mut apps);

    // Desktop chung của Hệ thống
    let system_desktop = Path::new("C:\\Users\\Public\\Desktop");
    scan_directory(system_desktop, DESKTOP_MAX_DEPTH, &mut apps);

    // Xóa các app trùng lặp tên (nếu có) và sắp xếp A-Z
    apps.sort_by(|a, b| a.name.cmp(&b.name));
    apps.dedup_by(|a, b| a.name == b.name);

    // TỐI ƯU HIỆU NĂNG: Chỉ lấy icon cho 20 app đầu tiên
    for (i, app) in apps.iter_mut().enumerate() {
        if i < 20 {
            app.icon = get_icon_base64_cached(&app.path);
        } else {
            // Placeholder: "data:image/png;base64,..." một ảnh trong suốt siêu nhẹ
            // Hoặc để None nếu Frontend tự handle fallback
            app.icon = None;
        }
    }
    apps
}

// Hàm quét đệ quy thư mục để tìm file .lnk hoặc .exe
fn scan_directory(dir: &Path, max_depth: usize, apps: &mut Vec<AppInfo>) {
    if !dir.exists() {
        return;
    }

    let walker = WalkDir::new(dir).max_depth(max_depth);
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                if ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("exe") {
                    if let Some(file_stem) = path.file_stem().and_then(|s| s.to_str()) {
                        apps.push(AppInfo {
                            name: file_stem.to_string(),              // Tên file bỏ đuôi mở rộng
                            path: path.to_string_lossy().to_string(), // Đường dẫn đầy đủ
                            kind: "App".to_string(),
                            icon: None,
                            size_bytes: path.metadata().ok().map(|m| m.len()),
                            entry_id: None,
                            char_count: None,
                            clipboard_text: None,
                            clipboard_image_data_url: None,
                            clipboard_type: None,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_finds_nested_launchables_only() {
        let root = std::env::temp_dir().join(format!("focux_apps_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        for file in ["One.lnk", "sub/Two.EXE", "readme.txt"] {
            std::fs::write(root.join(file), "abc").unwrap();
        }

        let mut apps = Vec::new();
        scan_directory(&root, usize::MAX, &mut apps);
        scan_directory(&root.join("missing"), usize::MAX, &mut apps);
        let _ = std::fs::remove_dir_all(&root);

        apps.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["One", "Two"]);
        assert_eq!(apps[0].kind, "App");
        assert_eq!(apps[0].size_bytes, Some(3));
    }

    #[test]
    fn desktop_scan_stops_below_two_folders() {
        let root = std::env::temp_dir().join(format!("focux_apps_depth_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("a/b/c")).unwrap();
        for file in ["a/b/Near.exe", "a/b/c/Far.exe"] {
            std::fs::write(root.join(file), "").unwrap();
        }

        let names = |max_depth| {
            let mut apps = Vec::new();
            scan_directory(&root, max_depth, &mut apps);
            let mut names: Vec<String> = apps.into_iter().map(|a| a.name).collect();
            names.sort();
            names
        };
        let desktop = names(DESKTOP_MAX_DEPTH);
        let start_menu = names(usize::MAX);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(desktop, ["Near"]);
        assert_eq!(start_menu, ["Far", "Near"]);
    }

    #[test]
    fn serialized_field_names_match_the_typescript_interface() {
        let info = AppInfo {
            name: "n".into(),
            path: "p".into(),
            kind: "Clipboard".into(),
            icon: None,
            size_bytes: Some(1),
            entry_id: Some("id".into()),
            char_count: Some(2),
            clipboard_text: Some("t".into()),
            clipboard_image_data_url: None,
            clipboard_type: Some("text".into()),
        };
        assert_eq!(
            serde_json::to_value(info).unwrap(),
            serde_json::json!({
                "name": "n", "path": "p", "kind": "Clipboard", "icon": null,
                "sizeBytes": 1, "entryId": "id", "charCount": 2,
                "clipboardText": "t", "clipboardType": "text"
            })
        );
    }
}
