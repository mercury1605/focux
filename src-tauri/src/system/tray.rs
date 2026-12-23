// The notification area icon: the only sign that a hidden Focux is running, and the way to end it.

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

const TRAY_ID: &str = "main";

struct TrayMenu {
    menu: Menu<Wry>,
    open: MenuItem<Wry>,
    /// In the menu only once an update is ready.
    update: MenuItem<Wry>,
    exit: MenuItem<Wry>,
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        // A minimized window stays minimized when it is shown or focused.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    // English until the page has loaded the config and sends the labels.
    let open = MenuItem::with_id(app, "open", "Open Focux", true, None::<&str>)?;
    let update = MenuItem::with_id(app, "update", "Restart to update", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &exit])?;

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Focux")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "update" => super::updates::install_update_from_tray(app),
            "exit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    app.manage(TrayMenu {
        menu,
        open,
        update,
        exit,
    });
    Ok(())
}

pub fn set_tray_visible(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(visible);
    }
}

/// Adds "Restart to update" above Exit, or takes it away.
pub fn offer_update(app: &AppHandle, ready: bool) {
    let Some(tray) = app.try_state::<TrayMenu>() else {
        return;
    };
    let shown = tray.menu.get(tray.update.id()).is_some();
    let result = match (ready, shown) {
        (true, false) => tray.menu.insert(&tray.update, 1),
        (false, true) => tray.menu.remove(&tray.update),
        _ => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("Failed to change the update in the tray menu: {e}");
    }
}

pub fn set_tray_labels(
    app: &AppHandle,
    open: &str,
    update: &str,
    exit: &str,
) -> Result<(), String> {
    let menu = app.try_state::<TrayMenu>().ok_or("no tray icon")?;
    menu.open.set_text(open).map_err(|e| e.to_string())?;
    menu.update.set_text(update).map_err(|e| e.to_string())?;
    menu.exit.set_text(exit).map_err(|e| e.to_string())
}
