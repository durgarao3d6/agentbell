//! Opt-in summary-only window. No session identifiers cross this command.
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("glance") {
        return window.show();
    }
    WebviewWindowBuilder::new(app, "glance", WebviewUrl::App("index.html".into()))
        .title("AgentBell Glance")
        .inner_size(360.0, 140.0)
        .resizable(false)
        .always_on_top(true)
        .focused(false)
        .skip_taskbar(true)
        .build()?;
    Ok(())
}

#[tauri::command]
pub async fn glance_summary(app: AppHandle, window: WebviewWindow) -> Result<[usize; 3], String> {
    if window.label() != "glance" {
        return Err("Glance only".to_owned());
    }
    let snapshot = super::read_snapshot(app).await?;
    let mut counts = [0; 3];
    for session in snapshot.sessions {
        match session.last_observed_status {
            "waiting" => counts[0] += 1,
            "error_reported" => counts[1] += 1,
            "stop_observed" => counts[2] += 1,
            _ => {}
        }
    }
    Ok(counts)
}
