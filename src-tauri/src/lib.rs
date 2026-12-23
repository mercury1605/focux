mod commands;
mod system;

use commands::app_cmd;
use system::tray::show_main_window;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // Must be the first plugin. Release builds only: `tauri dev` has the same identifier as the installed
    // app and would hand over to it and close.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        show_main_window(app);
    }));

    builder
        // ĐĂNG KÝ COMMAND TẠI ĐÂY
        .invoke_handler(tauri::generate_handler![
            app_cmd::fetch_apps,
            app_cmd::get_app_icon_cmd,
            app_cmd::search_folders_cmd,
            app_cmd::search_files_cmd,
            app_cmd::get_file_preview_cmd,
            app_cmd::set_folder_index_options_cmd,
            app_cmd::set_launch_with_windows_cmd,
            app_cmd::get_launch_with_windows_cmd,
            app_cmd::save_config_json_cmd,
            app_cmd::load_config_json_cmd,
            app_cmd::export_config_cmd,
            app_cmd::set_tray_labels_cmd,
            app_cmd::check_update_cmd,
            app_cmd::install_update_cmd,
            app_cmd::search_clipboard_cmd,
            app_cmd::copy_clipboard_item_cmd,
            app_cmd::delete_clipboard_item_cmd,
            app_cmd::run_system_command_cmd,
            app_cmd::launch_app
        ])
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(system::updates::Updates::default())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None::<Vec<&'static str>>,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if shortcut.matches(Modifiers::ALT, Code::Space) {
                            if let Some(window) = app.get_webview_window("main") {
                                // A minimized window counts as visible.
                                let is_shown = window.is_visible().unwrap_or(false)
                                    && !window.is_minimized().unwrap_or(false);
                                if is_shown {
                                    let _ = window.hide();
                                } else {
                                    show_main_window(app);
                                }
                            }
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            system::clipboard::start_clipboard_watcher();
            system::watch::start_index_watcher();
            if let Err(e) = system::tray::create_tray(app.handle()) {
                eprintln!("Failed to create the tray icon: {e}");
            }

            #[cfg(desktop)]
            {
                let shortcut = Shortcut::new(Some(Modifiers::ALT), Code::Space);

                match app.global_shortcut().register(shortcut) {
                    Ok(_) => println!("Đã đăng ký phím Alt+Space thành công!"),
                    Err(e) => eprintln!("Không thể đăng ký phím tắt: {}", e),
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
