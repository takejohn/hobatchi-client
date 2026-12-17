use tauri::{App, WebviewUrl, WebviewWindowBuilder};

use crate::update::check_and_update;

mod update;

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();

    tauri::async_runtime::spawn(async move {
        if let Err(error) = check_and_update(handle).await {
            eprintln!("{}", error);
        }
    });

    WebviewWindowBuilder::new(
        app,
        "main",
        WebviewUrl::External("https://speakirpg.overture.io.kr/".parse()?),
    )
    .title("스피키 키우기")
    .inner_size(1200.0, 800.0)
    .build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(setup)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
