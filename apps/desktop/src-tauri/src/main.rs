#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use agentbell_dashboard::{snapshot, Dashboard};
use agentbell_persistence::Store;
use tauri::Manager;
mod glance;
mod notification_settings;
mod tray;

#[tauri::command]
async fn dashboard_snapshot(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Dashboard, String> {
    if window.label() != "main" {
        return Err("Workspace only".to_owned());
    }
    read_snapshot(app).await
}

async fn read_snapshot(app: tauri::AppHandle) -> Result<Dashboard, String> {
    with_store(app, |store| {
        snapshot(store).map_err(|_| "Session snapshot unavailable".to_owned())
    })
    .await
}

async fn with_store<T: Send + 'static>(
    app: tauri::AppHandle,
    operation: impl FnOnce(&Store) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let directory = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Local data unavailable".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&directory).map_err(|_| "Local data unavailable".to_owned())?;
        let store = Store::open(&directory.join("sessions.sqlite3"))
            .map_err(|_| "Session journal unavailable".to_owned())?;
        operation(&store)
    })
    .await
    .map_err(|_| "Local data worker unavailable".to_owned())?
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            tray::install(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dashboard_snapshot,
            glance::glance_summary,
            notification_settings::load_notification_settings,
            notification_settings::save_notification_settings
        ])
        .run(tauri::generate_context!())
        .expect("AgentBell desktop startup failed");
}
