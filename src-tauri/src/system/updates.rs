// Updates from GitHub Releases. The downloaded installer stays in memory until the user restarts into it.

use std::time::Duration;
use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

struct Ready {
    update: Update,
    installer: Vec<u8>,
}

/// Not locked during a download: the update that is ready can still be installed. The page runs one check at a time.
#[derive(Default)]
pub struct Updates(Mutex<Option<Ready>>);

/// Looks for a newer version and downloads it, unless it is the one that is ready already. Returns the version
/// that is ready to install.
pub async fn check_update(app: &AppHandle) -> Result<Option<String>, String> {
    if cfg!(debug_assertions) {
        return Ok(None); // development and E2E stay offline
    }

    let updates = app.state::<Updates>();
    let ready = updates
        .0
        .lock()
        .await
        .as_ref()
        .map(|r| r.update.version.clone());
    let handle = app.clone();
    let update = app
        .updater_builder()
        // Instead of the plugin's own cleanup, which cannot be undone if the installer then fails to start.
        .on_before_exit(move || super::tray::set_tray_visible(&handle, false))
        // No limit for the whole download, only for a connection that stands still.
        .configure_client(|client| {
            client
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(30))
        })
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    let Some(update) = update else {
        // Nothing newer than this version: a release that was ready has been withdrawn.
        *updates.0.lock().await = None;
        super::tray::offer_update(app, false);
        return Ok(None);
    };
    let version = update.version.clone();
    if ready.as_ref() != Some(&version) {
        // Fails if the signature is wrong.
        let installer = update
            .download(|_, _| {}, || {})
            .await
            .map_err(|e| e.to_string())?;
        *updates.0.lock().await = Some(Ready { update, installer });
        super::tray::offer_update(app, true);
    }
    Ok(Some(version))
}

/// Starts the installer, which ends this process and starts the new version. Returns only on failure, or
/// if an install is already starting.
pub async fn install_update(app: &AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    let Ok(ready) = updates.0.try_lock() else {
        return Ok(()); // a second press: the first one reports the result
    };
    let Ready { update, installer } = ready.as_ref().ok_or("no update is ready")?;
    update.install(installer).map_err(|e| {
        super::tray::set_tray_visible(app, true);
        // Focux hides when the error dialog of Windows takes the focus.
        super::tray::show_main_window(app);
        e.to_string()
    })
}

/// From the tray menu, where nothing can show an error: let the page say it.
pub fn install_update_from_tray(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = install_update(&app).await {
            eprintln!("Failed to install the update: {e}");
            let _ = app.emit("update-failed", ());
        }
    });
}
