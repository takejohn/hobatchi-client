mod update;

use tauri::{App, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_specta::collect_commands;

use crate::update::prepare_update;

fn specta_builder() -> tauri_specta::Builder<Wry> {
    tauri_specta::Builder::new()
        .commands(collect_commands![
            update::commands::get_update_info,
            update::commands::install_update,
        ])
}

fn export_bindings(builder: &tauri_specta::Builder<Wry>) {
    const PATH: &str = "../src/bindings.ts";
    builder
        .export(specta_typescript::Typescript::default(), PATH)
        .expect("Failed to export typescript bindings");
    println!("Exported TypeScript bindings to: {}", PATH);
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();

    tauri::async_runtime::spawn(prepare_update(handle));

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

fn run_app(builder: &tauri_specta::Builder<Wry>) {
    tauri::Builder::default()
        .manage(update::PendingUpdateState(std::sync::Mutex::new(None)))
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(setup)
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    #[cfg(any(debug_assertions, feature = "export-bindings"))]
    export_bindings(&builder);

    #[cfg(not(feature = "export-bindings"))]
    run_app(&builder);
}
