// src-tauri/src/commands/app_cmd.rs
use crate::system::apps::{get_installed_apps, AppInfo, SearchResults};
use crate::system::clipboard::{copy_clipboard_item, delete_clipboard_item, search_clipboard};
use crate::system::config_store::{load_config_json, save_config_json};
use crate::system::files::{get_file_preview, search_files, set_file_index_options, FilePreview};
use crate::system::folders::{search_folders, set_folder_index_options};
use crate::system::icon::get_icon_base64_cached;
use crate::system::power::run_system_command;
use crate::system::tray::set_tray_labels;
use crate::system::updates::{check_update, install_update};
use std::path::Path;
use std::process::Command;
use tauri::{AppHandle, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub fn fetch_apps() -> Result<Vec<AppInfo>, String> {
    // Gọi hàm từ tầng system
    let apps = get_installed_apps();
    Ok(apps)
}

#[tauri::command]
pub fn run_system_command_cmd(id: String) -> Result<(), String> {
    run_system_command(&id)
}

#[tauri::command]
pub fn get_app_icon_cmd(path: String) -> Result<Option<String>, String> {
    Ok(get_icon_base64_cached(&path))
}

#[tauri::command]
pub fn search_folders_cmd(query: String) -> Result<SearchResults, String> {
    search_folders(&query)
}

#[tauri::command]
pub fn search_files_cmd(query: String) -> Result<SearchResults, String> {
    search_files(&query)
}

#[tauri::command]
pub fn get_file_preview_cmd(path: String) -> Result<FilePreview, String> {
    get_file_preview(&path)
}

#[tauri::command]
pub fn set_folder_index_options_cmd(max_depth: usize, max_entries: usize) -> Result<bool, String> {
    set_folder_index_options(max_depth, max_entries)?;
    set_file_index_options(max_depth, max_entries)
}

#[tauri::command]
pub fn set_launch_with_windows_cmd(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let manager = app.autolaunch();

    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }

    manager.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_launch_with_windows_cmd(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_config_json_cmd(app: AppHandle, config_json: String) -> Result<bool, String> {
    save_config_json(&app, &config_json)
}

#[tauri::command]
pub fn load_config_json_cmd(app: AppHandle) -> Result<Option<String>, String> {
    load_config_json(&app)
}

/// Asks where to save the config. `false`: cancelled.
// `async`: the blocking dialog must not run on the main thread.
#[tauri::command(async)]
pub fn export_config_cmd(window: WebviewWindow, config_json: String) -> Result<bool, String> {
    let chosen = window
        .dialog()
        .file()
        // Without a parent, the always-on-top window covers the dialog.
        .set_parent(&window)
        .set_file_name("focux.config.json")
        .add_filter("JSON", &["json"])
        .blocking_save_file();
    let Some(file) = chosen else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    std::fs::write(path, config_json).map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub fn set_tray_labels_cmd(
    app: AppHandle,
    open: String,
    update: String,
    exit: String,
) -> Result<(), String> {
    set_tray_labels(&app, &open, &update, &exit)
}

#[tauri::command]
pub async fn check_update_cmd(app: AppHandle) -> Result<Option<String>, String> {
    check_update(&app).await
}

#[tauri::command]
pub async fn install_update_cmd(app: AppHandle) -> Result<(), String> {
    install_update(&app).await
}

#[tauri::command]
pub fn search_clipboard_cmd(query: String) -> Result<Vec<AppInfo>, String> {
    search_clipboard(&query)
}

#[tauri::command]
pub fn copy_clipboard_item_cmd(entry_id: String) -> Result<bool, String> {
    copy_clipboard_item(&entry_id)
}

#[tauri::command]
pub fn delete_clipboard_item_cmd(entry_id: String) -> Result<bool, String> {
    delete_clipboard_item(&entry_id)
}

// `async`: off the main thread, since checking an offline network path can take seconds.
#[tauri::command(async)]
pub fn launch_app(path: String) -> Result<(), String> {
    if !Path::new(&path).is_absolute() {
        return Err("path must be absolute".to_string());
    }
    // `explorer` starts even for a missing target. Only a definite "does not exist" is refused:
    // a path that cannot be inspected (access denied) must still launch.
    if matches!(Path::new(&path).try_exists(), Ok(false)) {
        return Err("path not found".to_string());
    }
    Command::new("explorer")
        .arg(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_app_rejects_missing_paths() {
        let missing = std::env::temp_dir().join("focux-missing-launch-target");
        assert_eq!(
            launch_app(missing.to_string_lossy().into_owned()),
            Err("path not found".to_string())
        );
    }

    #[test]
    fn launch_app_rejects_relative_paths() {
        assert_eq!(
            launch_app("notepad.exe".to_string()),
            Err("path must be absolute".to_string())
        );
    }
}
