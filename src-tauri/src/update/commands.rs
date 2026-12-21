use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State, WebviewWindow, ipc::Channel};
use tauri_plugin_updater::Update;

use crate::update::PendingUpdateState;

#[derive(Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSummary {
    pub version: String,
    pub current_version: String,
    pub body: Option<String>,
    pub date: Option<String>,
}

impl UpdateSummary {
    fn from_update(value: &Update) -> Self {
        Self {
            version: value.version.clone(),
            current_version: value.current_version.clone(),
            body: value.body.clone(),
            date: value.date.map(|date| date.to_string()),
        }
    }
}

#[derive(Clone, Serialize, Type)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "type")]
pub(crate) enum DownloadEvent {
    Progress {
        chunk_length: f64,
        content_length: Option<f64>,
    },
    Finished {},
}

fn ensure_updater_window(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "updater" {
        return Err("Unauthorized window".into());
    }

    Ok(())
}

#[tauri::command]
pub(crate) fn get_update_info(
    window: WebviewWindow,
    state: State<'_, PendingUpdateState>,
) -> Result<Option<UpdateSummary>, String> {
    ensure_updater_window(&window)?;

    let guard = state.0.lock().map_err(|e| e.to_string())?;

    Ok(guard.as_ref().map(|update| UpdateSummary::from_update(update)))
}

#[tauri::command]
pub(crate) async fn install_update(
    window: WebviewWindow,
    app: AppHandle,
    pending: State<'_, PendingUpdateState>,
    on_event: Channel<DownloadEvent>,
) -> Result<(), String> {
    ensure_updater_window(&window)?;

    // Drop Mutex before downloading
    let pending_update = {
        pending
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .take()
            .ok_or("No pending update")?
    };

    pending_update
        .download_and_install(
            |chunk_length, content_length| {
                if let Err(error) = on_event.send(DownloadEvent::Progress {
                    chunk_length: chunk_length as f64,
                    content_length: content_length.map(|value| value as f64),
                }) {
                    eprintln!("Event sending failed: {}", error);
                };
            },
            || {
                if let Err(error) = on_event.send(DownloadEvent::Finished {}) {
                    eprintln!("Event sending failed: {}", error)
                };
            },
        )
        .await
        .map_err(|e| e.to_string())?;

    app.restart();
}
