#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use agentbell_dashboard::{snapshot, Dashboard};
use agentbell_persistence::Store;
use tauri::Manager;
mod tray;
mod glance;

#[tauri::command]
async fn dashboard_snapshot(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<Dashboard, String> {
    if window.label() != "main" { return Err("Workspace only".to_owned()); }
    read_snapshot(app).await
}

async fn read_snapshot(app: tauri::AppHandle) -> Result<Dashboard, String> {
    let directory = app.path().app_local_data_dir().map_err(|_| "Local data unavailable".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&directory).map_err(|_| "Local data unavailable".to_owned())?;
        let store = Store::open(&directory.join("sessions.sqlite3"))
            .map_err(|_| "Session journal unavailable".to_owned())?;
        snapshot(&store).map_err(|_| "Session snapshot unavailable".to_owned())
    }).await.map_err(|_| "Snapshot worker unavailable".to_owned())?
}

fn main() {
    tauri::Builder::default()
        .setup(|app| { tray::install(app)?; Ok(()) })
        .invoke_handler(tauri::generate_handler![dashboard_snapshot, glance::glance_summary])
        .run(tauri::generate_context!())
        .expect("AgentBell desktop startup failed");
}
