//! Commands for the window itself (pinning, frame, dragging, quitting).

use tauri::AppHandle;

/// Keeps the window above other windows (or stops doing so). The window is the app's own; nothing else is touched.
#[tauri::command]
pub(crate) fn set_pinned(window: tauri::WebviewWindow, on: bool) -> Result<(), String> {
    crate::controller::note_pinned(on);
    window.set_always_on_top(on).map_err(|e| e.to_string())
}

/// Shows or hides the window's title bar and border (hidden, the page draws its own strip to drag it by).
#[tauri::command]
pub(crate) fn set_frame(window: tauri::WebviewWindow, visible: bool) -> Result<(), String> {
    window.set_decorations(visible).map_err(|e| e.to_string())
}

/// Starts moving the window with the mouse, for the strip drawn when the frame is hidden.
#[tauri::command]
pub(crate) fn drag_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

/// Closes the app (the frame's close button is gone while the frame is hidden).
#[tauri::command]
pub(crate) fn quit_app(app: AppHandle) {
    app.exit(0);
}
