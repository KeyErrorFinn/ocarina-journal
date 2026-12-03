//! Actions the player agreed to: turning the bridge on and launching the game.

use crate::game_files::find_game_dir;
use crate::settings::save_dir;
use crate::{discover, platform};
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

/// The file Longshot reads its switches from: the profile's own when it has one, else the build's, which the newest
/// layout keeps in `config` [V: Longshot's `host/hos_main.c` at commit 77ab34b1]. Where neither exists yet, the
/// profile's is made: it stays when the launcher updates or changes the version.
fn switches_file(game: &std::path::Path, saves: Option<&std::path::Path>) -> std::path::PathBuf {
    const NAME: &str = "longshot_env.txt";
    if !game.join("data").join("image.bin").is_file() {
        return game.join(NAME);
    }
    let build = game.join("config").join(NAME);
    match saves.and_then(oj_savefile::profile_of).map(|p| p.join(NAME)) {
        Some(own) if own.is_file() || !build.is_file() => own,
        _ => build,
    }
}

/// The program that plays a build: the `Longshot` in the version folder above `builds/<name>`, when the build's record
/// says it takes a profile. A newer game started by itself hands over to it without the profile asked for, and the
/// newest refuses to start at all [V: Longshot's `host/hos_main.c` at commits 77ab34b1 and 0b3710dc].
fn builder_of(game: &std::path::Path) -> Option<std::path::PathBuf> {
    let builds = game.parent().filter(|p| p.file_name().is_some_and(|n| n == "builds"))?;
    let builder = builds.parent()?.join(if cfg!(windows) { "Longshot.exe" } else { "Longshot" });
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(game.join("longshot_build.json")).ok()?).ok()?;
    let profiles = record["features"].as_array()?.iter().any(|f| f == "profile");
    (profiles && builder.is_file()).then_some(builder)
}

/// How to start the game at `exe` on a launcher profile, as the launcher's Play does: through the version's builder
/// where there is one (which may update the build first), the game itself otherwise; and told where the profile's mods
/// are, which neither works out for itself on a nightly [V: LongshotLauncher's `src/game/process.rs` at 5a1b213, and
/// a nightly's log with and without it].
fn on_profile(game: &std::path::Path, exe: &std::path::Path, profile: &std::path::Path) -> std::process::Command {
    let profile = discover::plain(profile.to_path_buf());
    let mut cmd = match builder_of(game) {
        Some(builder) => {
            let mut cmd = std::process::Command::new(&builder);
            cmd.current_dir(builder.parent().unwrap_or(game)).args(["play", "--profile"]).arg(&profile);
            cmd
        }
        // A launcher profile is named the way Longshot takes one; `--user` would not reach its saves.
        None => {
            let mut cmd = std::process::Command::new(exe);
            cmd.current_dir(game).env("LONGSHOT_PROFILE", &profile);
            cmd
        }
    };
    cmd.env("HOS_MODS", profile.join("mods"));
    cmd
}

pub(crate) fn env_file(state: &Shared) -> Result<std::path::PathBuf, String> {
    let dir = state.0.lock().unwrap().game_dir.clone();
    let game = find_game_dir(dir.as_deref()).ok_or("The game folder was not found.")?;
    Ok(switches_file(&game, save_dir(dir.as_deref()).as_deref()))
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
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("could not make {}: {e}", folder.display()))?;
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
    // Without --user a directly started game makes a new empty save folder inside the game folder.
    // A save folder the player chose outside the usual layout can't be passed on, and starting the game on other
    // saves than the ones shown would mislead; so say so and let them start Longshot themselves.
    let saves = save_dir(known.as_deref());
    if let Some(profile) = saves.as_deref().and_then(oj_savefile::profile_of) {
        on_profile(&dir, &exe, &profile).env("HOS_CONTROL", endpoint).spawn().map_err(|e| e.to_string())?;
        return Ok("Longshot is starting with the bridge on.".into());
    }
    let mut cmd = std::process::Command::new(&exe);
    cmd.current_dir(&dir).env("HOS_CONTROL", endpoint);
    let user = match saves {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_is_played_through_the_versions_builder() {
        let version = std::env::temp_dir().join(format!("oj-builder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&version);
        let game = version.join("builds").join("default");
        std::fs::create_dir_all(&game).unwrap();
        let (exe, profile) = (game.join("longshot.exe"), version.join("me"));
        let builder = version.join(if cfg!(windows) { "Longshot.exe" } else { "Longshot" });
        let started = || on_profile(&game, &exe, &profile);
        let args = |c: &std::process::Command| c.get_args().map(|a| a.to_owned()).collect::<Vec<_>>();
        // No builder, or a build too old to take a profile from it: the game itself, as before.
        std::fs::write(game.join("longshot_build.json"), br#"{"features":["profile"]}"#).unwrap();
        assert_eq!(started().get_program(), exe);
        std::fs::write(&builder, b"x").unwrap();
        std::fs::write(game.join("longshot_build.json"), br#"{"features":[]}"#).unwrap();
        assert_eq!(started().get_program(), exe);
        assert!(started().get_envs().any(|(k, v)| k == "LONGSHOT_PROFILE" && v == Some(profile.as_os_str())));
        std::fs::write(game.join("longshot_build.json"), br#"{"features":["profile"]}"#).unwrap();
        let cmd = started();
        assert_eq!(cmd.get_program(), builder);
        assert_eq!(cmd.get_current_dir(), Some(version.as_path()));
        assert_eq!(args(&cmd), ["play".into(), "--profile".into(), profile.clone().into_os_string()]);
        let mods = profile.join("mods");
        assert!(cmd.get_envs().any(|(k, v)| k == "HOS_MODS" && v == Some(mods.as_os_str())));
        std::fs::remove_dir_all(version).unwrap();
    }

    #[test]
    fn switches_go_where_the_build_and_its_profile_read_them() {
        let root = std::env::temp_dir().join(format!("oj-switches-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (old, new, profile) = (root.join("old"), root.join("new"), root.join("profile"));
        let user = profile.join("saves").join("save").join("user0");
        for d in [&old, &new.join("data"), &user] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(new.join("data").join("image.bin"), b"x").unwrap();
        std::fs::write(profile.join("profile.json"), b"{}").unwrap();
        assert_eq!(switches_file(&old, None), old.join("longshot_env.txt"));
        assert_eq!(switches_file(&new, None), new.join("config").join("longshot_env.txt"));
        assert_eq!(switches_file(&new, Some(&user)), profile.join("longshot_env.txt"));
        std::fs::create_dir_all(new.join("config")).unwrap();
        std::fs::write(new.join("config").join("longshot_env.txt"), b"").unwrap();
        assert_eq!(switches_file(&new, Some(&user)), new.join("config").join("longshot_env.txt"));
        std::fs::write(profile.join("longshot_env.txt"), b"").unwrap();
        assert_eq!(switches_file(&new, Some(&user)), profile.join("longshot_env.txt"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
