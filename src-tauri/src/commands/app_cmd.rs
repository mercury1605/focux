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

/// Runs slow work (files, network paths, icons, clipboard) on a thread of its own pool. A plain
/// command runs on the main thread and freezes the window; `command(async)` alone runs on one of the
/// few workers that every async command shares, `window.hide()` included.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_apps() -> Result<Vec<AppInfo>, String> {
    // Gọi hàm từ tầng system
    blocking(|| Ok(get_installed_apps())).await
}

#[tauri::command]
pub async fn run_system_command_cmd(id: String) -> Result<(), String> {
    blocking(move || run_system_command(&id)).await
}

#[tauri::command]
pub async fn get_app_icon_cmd(path: String) -> Result<Option<String>, String> {
    blocking(move || Ok(get_icon_base64_cached(&path))).await
}

#[tauri::command]
pub async fn search_folders_cmd(query: String) -> Result<SearchResults, String> {
    blocking(move || search_folders(&query)).await
}

#[tauri::command]
pub async fn search_files_cmd(query: String) -> Result<SearchResults, String> {
    blocking(move || search_files(&query)).await
}

#[tauri::command]
pub async fn get_file_preview_cmd(path: String) -> Result<FilePreview, String> {
    blocking(move || get_file_preview(&path)).await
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
pub async fn search_clipboard_cmd(query: String) -> Result<Vec<AppInfo>, String> {
    blocking(move || search_clipboard(&query)).await
}

#[tauri::command]
pub async fn copy_clipboard_item_cmd(entry_id: String) -> Result<bool, String> {
    blocking(move || copy_clipboard_item(&entry_id)).await
}

#[tauri::command]
pub async fn delete_clipboard_item_cmd(entry_id: String) -> Result<bool, String> {
    blocking(move || delete_clipboard_item(&entry_id)).await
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
    use std::sync::mpsc::{channel, Sender};
    use std::thread;
    use std::time::Duration;
    use tauri::async_runtime::{block_on, spawn};

    #[test]
    fn blocking_runs_elsewhere_and_passes_the_result_on() {
        let caller = thread::current().id();
        let worker = block_on(blocking(|| Ok(thread::current().id())));
        assert_ne!(worker, Ok(caller));
        let failed: Result<(), String> = block_on(blocking(|| Err("no".to_string())));
        assert_eq!(failed, Err("no".to_string()));
    }

    #[test]
    fn slow_commands_do_not_hold_up_other_async_commands() {
        let workers = thread::available_parallelism().unwrap().get();
        let (started_tx, started) = channel();
        // Each call blocks until its sender is dropped.
        let gates: Vec<Sender<()>> = (0..=workers)
            .map(|_| {
                let (gate, wait) = channel();
                let started_tx = started_tx.clone();
                spawn(blocking(move || {
                    let _ = started_tx.send(());
                    let _ = wait.recv();
                    Ok(())
                }));
                gate
            })
            .collect();
        for _ in 0..workers {
            started.recv_timeout(Duration::from_secs(10)).unwrap();
        }

        let (done_tx, done) = channel();
        spawn(async move { done_tx.send(()) });
        let other = done.recv_timeout(Duration::from_secs(5));
        drop(gates);
        assert!(other.is_ok(), "waited for the slow commands");
    }

    #[test]
    fn a_panic_in_a_command_is_an_error() {
        let result: Result<(), String> = block_on(blocking(|| panic!("test panic")));
        assert!(result.is_err());
    }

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
