//! Actions the player agreed to: turning the bridge on and launching the game.

use crate::game_files::find_game_dir;
use crate::platform;
use crate::settings::save_dir;
use crate::{pipe_name, Shared};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub(crate) struct BridgePreview {
    pub(crate) path: String,
    pub(crate) exists: bool,
    pub(crate) already: Option<String>,
    pub(crate) before: String,
    pub(crate) after: String,
}

pub(crate) fn env_file(state: &Shared) -> Result<std::path::PathBuf, String> {
    let dir = state.0.lock().unwrap().game_dir.clone();
    let dir = find_game_dir(dir.as_deref()).ok_or("The game folder was not found.")?;
    Ok(dir.join("longshot_env.txt"))
}

/// What turning the bridge on would change in `longshot_env.txt`. Changes nothing.
#[tauri::command]
pub(crate) fn preview_enable_bridge(state: State<'_, Shared>) -> Result<BridgePreview, String> {
    if !cfg!(windows) {
        return Err("On Linux, use Start game once, or start Longshot with HOS_CONTROL matching OJ_PIPE.".into());
    }
    let path = env_file(&state)?;
    let before = std::fs::read_to_string(&path).unwrap_or_default();
    let already = before.lines().find_map(|l| l.trim().strip_prefix("HOS_CONTROL=").map(|v| v.trim().to_string()));
    let line = format!("HOS_CONTROL={}", pipe_name());
    let eol = if before.contains("\r\n") { "\r\n" } else { "\n" };
    let after = match &already {
        Some(_) => before.clone(),
        None if before.is_empty() || before.ends_with('\n') => format!("{before}{line}{eol}"),
        None => format!("{before}{eol}{line}{eol}"),
    };
    Ok(BridgePreview { path: path.display().to_string(), exists: path.is_file(), already, before, after })
}

/// Writes the previewed change after copying the old file to a timestamped backup. Needs `confirm: true`, which the
/// UI only sends after the player has seen the preview and pressed the button. The game must be restarted to use it.
#[tauri::command]
pub(crate) fn apply_enable_bridge(state: State<'_, Shared>, confirm: bool) -> Result<String, String> {
    if !confirm {
        return Err("not confirmed".into());
    }
    let preview = preview_enable_bridge(state)?;
    if let Some(v) = &preview.already {
        return Err(format!("HOS_CONTROL is already set ({v}). Nothing was changed."));
    }
    let path = std::path::PathBuf::from(&preview.path);
    if preview.exists {
        let stamp = jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S").to_string();
        let backup = path.with_file_name(format!("longshot_env.txt.oj-backup-{stamp}"));
        std::fs::copy(&path, &backup).map_err(|e| format!("could not back up the file: {e}"))?;
    }
    std::fs::write(&path, preview.after).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    let note = if preview.exists { "The old file was backed up beside it." } else { "The file did not exist before." };
    Ok(format!("Done. Restart Longshot to use the bridge. {note}"))
}

/// Starts Longshot with the control bridge on, using the player's own saves. Needs `confirm: true` from the UI.
#[tauri::command]
pub(crate) fn launch_game(state: State<'_, Shared>, confirm: bool) -> Result<String, String> {
    if !confirm {
        return Err("not confirmed".into());
    }
    if state.0.lock().unwrap().game_running {
        return Err("Longshot is already running.".into());
    }
    let known = state.0.lock().unwrap().game_dir.clone();
    let dir = find_game_dir(known.as_deref()).ok_or("The game folder was not found.")?;
    let exe = platform::game_binary(&dir);
    if !exe.is_file() {
        return Err(format!("{} does not exist.", exe.display()));
    }
    let endpoint = pipe_name();
    #[cfg(unix)]
    {
        // A Unix socket path must be absolute and fit sockaddr_un (108 bytes, with the terminator).
        if !std::path::Path::new(&endpoint).is_absolute() || endpoint.len() >= 108 {
            return Err(
                "Set OJ_PIPE to a short absolute socket path in a private folder you own, then restart the app.".into(),
            );
        }
    }
    let mut cmd = std::process::Command::new(&exe);
    cmd.current_dir(&dir).env("HOS_CONTROL", endpoint);
    // Without --user a directly started game makes a new empty save folder inside the game folder.
    // A save folder the player chose outside the usual layout can't be passed on, and starting the game on other
    // saves than the ones shown would mislead; so say so and let them start Longshot themselves.
    let user = match save_dir(known.as_deref()) {
        Some(d) => Some(oj_savefile::data_dir_of(&d).ok_or(
            "Your chosen save folder isn't inside a Longshot data folder, so the app can't start the game on it. Start Longshot yourself.",
        )?),
        None => oj_savefile::default_data_dir(),
    };
    if let Some(user) = user {
        cmd.arg("--user").arg(user);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok("Longshot is starting with the bridge on.".into())
}
