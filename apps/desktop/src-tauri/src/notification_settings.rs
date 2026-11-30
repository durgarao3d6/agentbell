use agentbell_persistence::{NotificationSettings, QuietHours};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, WebviewWindow};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    input: bool,
    errors: bool,
    stops: bool,
    quiet_hours: Option<(u16, u16)>,
}

#[tauri::command]
pub async fn load_notification_settings(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<Settings, String> {
    if window.label() != "main" {
        return Err("Workspace only".into());
    }
    super::with_store(app, |store| {
        let settings = store
            .notification_settings()
            .map_err(|_| "Notification settings unavailable")?;
        Ok(Settings {
            input: settings.input,
            errors: settings.errors,
            stops: settings.stops,
            quiet_hours: settings.quiet_hours.map(QuietHours::minutes),
        })
    })
    .await
}

#[tauri::command]
pub async fn save_notification_settings(
    app: AppHandle,
    window: WebviewWindow,
    settings: Settings,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Workspace only".into());
    }
    let quiet_hours = settings
        .quiet_hours
        .map(|(start, end)| QuietHours::new(start, end))
        .transpose()
        .map_err(|_| "Choose two different valid quiet-hour times")?;
    super::with_store(app, move |store| {
        store
            .save_notification_settings(NotificationSettings {
                input: settings.input,
                errors: settings.errors,
                stops: settings.stops,
                quiet_hours,
            })
            .map_err(|_| "Could not save notification settings".into())
    })
    .await
}
