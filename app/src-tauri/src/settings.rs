//! What the player chose in the menu (save folder, update check, second screen) and the save folder in use.

use crate::discover;
use crate::game_dir;
use crate::game_files::{find_game_dir, Reports};
use crate::seen;
use crate::storage::{load_json, store_json};
use crate::{emit, Shared};
use serde::{Deserialize, Serialize};
use std::sync::{atomic::Ordering, Mutex};
use tauri::{AppHandle, Manager};

/// What the player chose in the menu, kept in the app's own folder (never in Longshot's).
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) save_dir: Option<String>,
    pub(crate) game_dir: Option<String>,
    pub(crate) linux_launcher: Option<String>,
    /// Look for a newer release when the app starts. On unless the player switches it off.
    pub(crate) auto_update_check: bool,
    /// The second screen was on when the app last ran, so it starts again. Off until the player turns it on.
    pub(crate) remote: bool,
    /// ...and it was open to other devices on the network (not just this PC).
    pub(crate) remote_lan: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            save_dir: None,
            game_dir: None,
            linux_launcher: None,
            auto_update_check: true,
            remote: false,
            remote_lan: false,
        }
    }
}

/// The player's last choice for the second screen: (on, open to the network).
pub(crate) fn remote_choice() -> &'static Mutex<(bool, bool)> {
    static CHOICE: std::sync::OnceLock<Mutex<(bool, bool)>> = std::sync::OnceLock::new();
    CHOICE.get_or_init(|| {
        let s: Settings = load_json("settings.json");
        Mutex::new((s.remote, s.remote && s.remote_lan))
    })
}

pub(crate) fn auto_update_check() -> &'static std::sync::atomic::AtomicBool {
    static AUTO: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    AUTO.get_or_init(|| std::sync::atomic::AtomicBool::new(load_json::<Settings>("settings.json").auto_update_check))
}

/// Writes every setting back together, so changing one never drops another.
pub(crate) fn persist_settings() {
    let save_dir = chosen_save_dir().lock().unwrap().as_ref().map(|p| p.display().to_string());
    let (remote, remote_lan) = *remote_choice().lock().unwrap();
    let game_dir = chosen_game_dir().lock().unwrap().as_ref().map(|p| p.display().to_string());
    let linux_launcher = chosen_linux_launcher().lock().unwrap().clone();
    let auto_update_check = auto_update_check().load(Ordering::Relaxed);
    store_json(
        "settings.json",
        &Settings { save_dir, game_dir, linux_launcher, auto_update_check, remote, remote_lan },
    );
}

pub(crate) fn chosen_linux_launcher() -> &'static Mutex<Option<String>> {
    static CHOSEN: std::sync::OnceLock<Mutex<Option<String>>> = std::sync::OnceLock::new();
    CHOSEN.get_or_init(|| Mutex::new(load_json::<Settings>("settings.json").linux_launcher))
}

#[tauri::command]
pub(crate) fn get_linux_launcher() -> Option<String> {
    chosen_linux_launcher().lock().unwrap().clone()
}

/// Return the saved choice, including when the player cancels the picker.
#[tauri::command]
pub(crate) async fn choose_linux_launcher(app: AppHandle, clear: bool) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    if !cfg!(target_os = "linux") {
        return Err("The Launcher AppImage setting is available on Linux.".into());
    }
    let chosen = if clear {
        None
    } else {
        let prior = get_linux_launcher();
        let mut dialog = app.dialog().file().set_title("Choose the Longshot Launcher AppImage");
        if let Some(folder) = prior.as_deref().and_then(|p| std::path::Path::new(p).parent()) {
            dialog = dialog.set_directory(folder);
        }
        let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else { return Ok(prior) };
        crate::platform::check_launcher_appimage(&path)?;
        Some(path.to_str().ok_or("The AppImage path must be valid UTF-8.")?.to_owned())
    };
    *chosen_linux_launcher().lock().unwrap() = chosen.clone();
    persist_settings();
    Ok(chosen)
}

pub(crate) fn chosen_save_dir() -> &'static Mutex<Option<std::path::PathBuf>> {
    static CHOSEN: std::sync::OnceLock<Mutex<Option<std::path::PathBuf>>> = std::sync::OnceLock::new();
    CHOSEN.get_or_init(|| {
        let s: Settings = load_json("settings.json");
        Mutex::new(s.save_dir.map(std::path::PathBuf::from))
    })
}

pub(crate) fn chosen_game_dir() -> &'static Mutex<Option<std::path::PathBuf>> {
    static CHOSEN: std::sync::OnceLock<Mutex<Option<std::path::PathBuf>>> = std::sync::OnceLock::new();
    CHOSEN.get_or_init(|| Mutex::new(load_json::<Settings>("settings.json").game_dir.map(std::path::PathBuf::from)))
}

/// Whether the game folder in use came from the player's choice.
pub(crate) fn game_dir_is_chosen() -> bool {
    chosen_game_dir().lock().unwrap().as_deref().and_then(game_dir::newest_build).is_some()
}

/// Sets (or, with an empty path, clears) the game folder. It can be a game folder itself, or any folder Longshot or
/// its launcher keeps builds under. Read-only.
#[tauri::command]
pub(crate) fn set_game_dir(app: AppHandle, path: String) -> Result<(), String> {
    let path = path.trim().trim_matches('"');
    let chosen = if path.is_empty() {
        None
    } else {
        let given = std::path::PathBuf::from(path);
        if !given.is_dir() {
            return Err("That folder doesn't exist.".into());
        }
        if game_dir::newest_build(&given).is_none() {
            return Err("No game found there. Pick your Longshot folder, the one with longshot.exe in it, or a folder above it.".into());
        }
        Some(given)
    };
    *chosen_game_dir().lock().unwrap() = chosen;
    persist_settings();
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        s.game_folder = find_game_dir(s.game_dir.as_deref()).map(|p| p.display().to_string());
        s.game_folder_chosen = game_dir_is_chosen();
        s.save_dir = save_dir(s.game_dir.as_deref()).map(|p| p.display().to_string());
        s.save_dir_chosen = save_dir_is_chosen();
        s.saves = s.save_dir.as_deref().map(|d| oj_savefile::list_slots(std::path::Path::new(d))).unwrap_or_default();
        s.clone()
    };
    app.state::<Reports>().0.lock().unwrap().built = None;
    emit(&app, &snap);
    Ok(())
}

/// The user save folder to read: the one the player chose (if it still holds saves), else the one the running game
/// says it uses, else the newest found near the game folder `game_dir`, in Longshot's folders or seen before.
pub(crate) fn save_dir(game_dir: Option<&str>) -> Option<std::path::PathBuf> {
    let chosen = chosen_save_dir().lock().unwrap().clone();
    chosen
        .and_then(|c| discover::saves_in(&c))
        // (`OJ_SAVE_DIR` names one outright, and is applied by the search below)
        .or_else(|| seen::mounted_saves().filter(|_| std::env::var_os("OJ_SAVE_DIR").is_none()))
        .or_else(|| {
            let game = find_game_dir(game_dir);
            let mut more = discover::installed().saves.clone();
            more.extend(seen::saves());
            oj_savefile::default_save_dir_among(game.as_deref(), &more)
        })
}

/// `save_dir` for the game folder the app currently knows of.
pub(crate) fn current_save_dir(app: &AppHandle) -> Option<std::path::PathBuf> {
    let game_dir = app.state::<Shared>().0.lock().unwrap().game_dir.clone();
    save_dir(game_dir.as_deref())
}

/// Whether the folder in use came from the player's choice rather than the automatic search.
pub(crate) fn save_dir_is_chosen() -> bool {
    let chosen = chosen_save_dir().lock().unwrap().clone();
    chosen.is_some_and(|c| discover::saves_in(&c).is_some())
}

/// Opens the system's folder picker and returns the chosen folder, or `None` if it was cancelled. Nothing is read or changed here.
#[tauri::command]
pub(crate) async fn pick_folder(app: AppHandle, game: Option<bool>) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (chosen, title) = if game == Some(true) {
        (chosen_game_dir(), "Choose your Longshot game folder (the one with longshot.exe in it)")
    } else {
        (chosen_save_dir(), "Choose your save folder (the one with slot_00, slot_01, ... in it)")
    };
    let start = chosen.lock().unwrap().clone();
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(dir) = start.filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog.blocking_pick_folder().and_then(|p| p.into_path().ok()).map(|p| p.display().to_string())
}

/// Sets (or, with an empty path, clears) the folder to read saves from. Read-only: the folder is only listed and read.
#[tauri::command]
pub(crate) fn set_save_dir(app: AppHandle, path: String) -> Result<Option<String>, String> {
    let path = path.trim().trim_matches('"');
    let resolved = if path.is_empty() {
        None
    } else {
        let given = std::path::PathBuf::from(path);
        if !given.is_dir() {
            return Err("That folder doesn't exist.".into());
        }
        let found = discover::saves_in(&given).ok_or(
            "No saves found there. Pick the folder that holds your slot_00, slot_01, ... folders, or the one above it.",
        )?;
        Some(found)
    };
    *chosen_save_dir().lock().unwrap() = resolved.clone();
    persist_settings();
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        s.save_dir = save_dir(s.game_dir.as_deref()).map(|p| p.display().to_string());
        s.save_dir_chosen = save_dir_is_chosen();
        s.saves = s.save_dir.as_deref().map(|d| oj_savefile::list_slots(std::path::Path::new(d))).unwrap_or_default();
        s.clone()
    };
    app.state::<Reports>().0.lock().unwrap().built = None;
    emit(&app, &snap);
    Ok(snap.save_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_update_check_starts_on_and_only_a_saved_choice_turns_it_off() {
        // Settings saved before the update check existed hold only the save folder.
        let old: Settings = serde_json::from_str(r#"{"save_dir":"x"}"#).unwrap();
        assert!(old.auto_update_check);
        assert!(serde_json::from_str::<Settings>("{}").unwrap().auto_update_check);
        let off: Settings = serde_json::from_str(r#"{"auto_update_check":false}"#).unwrap();
        assert!(!off.auto_update_check);
    }

    #[test]
    fn the_second_screen_stays_off_until_the_player_turns_it_on_and_then_stays_on() {
        let fresh: Settings = serde_json::from_str("{}").unwrap();
        assert!(!fresh.remote && !fresh.remote_lan);
        let saved = serde_json::to_string(&Settings { remote: true, remote_lan: true, ..Default::default() }).unwrap();
        let back: Settings = serde_json::from_str(&saved).unwrap();
        assert!(back.remote && back.remote_lan);
        // Switching one setting must not lose the others.
        assert!(back.auto_update_check);
    }
}
