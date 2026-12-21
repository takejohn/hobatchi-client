use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_updater::UpdaterExt;

use crate::update::PendingUpdateState;

pub(crate) async fn prepare_update(handle: AppHandle) {
    let updater = match handle.updater() {
        Ok(updater) => updater,
        Err(error) => {
            eprintln!("Updater initialization failed: {}", error);
            return;
        }
    };
    let update = match updater.check().await {
        Ok(update) => update,
        Err(error) => {
            eprintln!("Update check failed: {}", error);
            return;
        }
    };
    let Some(update) = update else {
        println!("No update available");
        return;
    };
    println!("Update available: {}", update.version);

    {
        let state = handle.state::<PendingUpdateState>();

        match state.0.lock() {
            Ok(mut pending) => {
                *pending = Some(update);
            }
            Err(error) => {
                eprintln!("Failed to save update: {}", error);
                return;
            }
        }
    }

    let window_build_result = WebviewWindowBuilder::new(
        &handle,
        "updater",
        WebviewUrl::App("index.html".into()),
    )
        .title("Hobatchi Client のアップデート")
        .inner_size(480.0, 380.0)
        .resizable(false)
        .build();
    if let Err(error) = window_build_result {
        eprintln!("Failed to open updater window: {}", error);
    };
}
