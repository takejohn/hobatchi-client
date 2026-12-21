use std::sync::Mutex;

use tauri_plugin_updater::Update;

pub(crate) struct PendingUpdateState(pub Mutex<Option<Update>>);
