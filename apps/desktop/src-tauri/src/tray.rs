//! Explicit tray actions. Closing the main window retains normal exit behavior.
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    App, AppHandle, Manager,
};

// One fixed diagnostic per action per process. Keep native details off stderr.
static REPORTED: AtomicU8 = AtomicU8::new(0);

fn report_failure(action: u8, message: &str) {
    if REPORTED.fetch_or(action, Ordering::Relaxed) & action == 0 {
        eprintln!("AgentBell tray: {message}");
    }
}

fn show_workspace(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.unminimize()?;
        window.set_focus()?;
    }
    Ok(())
}

pub fn install(app: &mut App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Open Workspace", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide Workspace", true, None::<&str>)?;
    let glance = MenuItem::with_id(app, "glance", "Show Glance", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit AgentBell", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &hide, &glance, &quit])?;
    let mut builder = TrayIconBuilder::with_id("agentbell")
        .tooltip("AgentBell — local session history")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if show_workspace(app).is_err() {
                    report_failure(1, "Workspace could not be shown");
                }
            }
            "hide" => {
                if app
                    .get_webview_window("main")
                    .is_some_and(|window| window.hide().is_err())
                {
                    report_failure(2, "Workspace could not be hidden");
                }
            }
            "glance" => {
                if crate::glance::show(app).is_err() {
                    report_failure(4, "Glance could not be shown");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
