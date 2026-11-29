//! Explicit tray actions. Closing the main window retains normal exit behavior.
use tauri::{App, Manager, menu::{Menu, MenuItem}, tray::TrayIconBuilder};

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
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "glance" => { let _ = crate::glance::show(app); }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
