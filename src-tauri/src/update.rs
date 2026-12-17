use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

use error::Error;

mod error;

fn wrap_with_message(message: &'static str) -> impl Fn(tauri_plugin_updater::Error) -> Error {
    move |error| Error::new(message, error)
}

pub(crate) async fn check_and_update(handle: AppHandle) -> Result<(), Error> {
    let updater = handle.updater().map_err(wrap_with_message("Updater initialization failed"))?;
    let check_result = updater.check().await.map_err(wrap_with_message("Update check failed"))?;
    let Some(update) = check_result else {
        println!("No update available");
        return Ok(());
    };
    println!("Update available: {}", update.version);

    update.download_and_install(
        |chunk_length, content_length| {
            println!("Downloaded {} / {:?}", chunk_length, content_length);
        },
        || {
            println!("Download finished");
        },
    ).await.map_err(wrap_with_message("Update installation failed"))?;
    println!("Update installed");
    handle.restart();
}
