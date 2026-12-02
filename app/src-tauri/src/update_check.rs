//! The release check and the commands around it.

use crate::settings::{auto_update_check, persist_settings};
use crate::update;
use crate::{emit, Shared};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager};

/// Looks up the newest release (the app's only network call) and shares the answer. Used by the button and by the start-up
/// check.
pub(crate) async fn run_update_check(app: &AppHandle) -> Result<update::UpdateInfo, String> {
    let found = tauri::async_runtime::spawn_blocking(|| update::check(env!("CARGO_PKG_VERSION")))
        .await
        .map_err(|e| e.to_string())??;
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        s.update = Some(found.clone());
        s.clone()
    };
    emit(app, &snap);
    Ok(found)
}

/// Only when the player presses "Check for updates".
#[tauri::command]
pub(crate) async fn check_for_update(app: AppHandle) -> Result<update::UpdateInfo, String> {
    run_update_check(&app).await
}

/// The "check when the app starts" switch (on unless the player turned it off).
#[tauri::command]
pub(crate) fn set_auto_update_check(app: AppHandle, on: bool) {
    auto_update_check().store(on, Ordering::Relaxed);
    persist_settings();
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        s.update_check_auto = on;
        s.clone()
    };
    emit(&app, &snap);
}

/// Opens the release page found by the last check in the browser. The address comes from the check, not from the page.
#[tauri::command]
pub(crate) fn open_release_page(app: AppHandle) {
    use tauri_plugin_opener::OpenerExt;
    let url = app.state::<Shared>().0.lock().unwrap().update.as_ref().map(|u| u.url.clone());
    if let Some(url) = url {
        let _ = app.opener().open_url(url, None::<&str>);
    }
}
