//! Finding games and saves by what is in a folder rather than by what it is called, so that a Longshot that moves or
//! renames its folders is still found. A game folder holds game files (see `oj_gamedata::holds_game`); a save folder
//! holds `slot_NN/progress.sav`. The known layouts are still looked at first (see `game_dir` and `oj_savefile`); this
//! adds whatever else lies under Longshot's own folders. Folders are only listed.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How far below a starting folder to look, and how many folders to look into altogether.
const DEPTH: usize = 7;
const BUDGET: usize = 4000;
/// How long what was found is used before looking again.
const KEPT_FOR: Duration = Duration::from_secs(30);

#[derive(Debug, Default)]
pub(crate) struct Found {
    pub(crate) games: Vec<PathBuf>,
    pub(crate) saves: Vec<PathBuf>,
}

/// Folders that hold copies, scratch or bulk files, never the game or the saves in use.
fn skipped(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let parts =
        ["backup", "temp", "cache", "recovered", "download", "store", "shader", "toolchain", "log", "mods", "-sdk"];
    // (`work` is the builder's own; `save-work` is looked into, and settled against `save` by oj_savefile)
    name.starts_with('.') || name == "work" || name == "romfs" || parts.iter().any(|p| name.contains(p))
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    // (links are not followed: they could lead anywhere, or round in a circle)
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect()
}

/// Every game folder and save folder at or below the roots, nearest first.
pub(crate) fn scan(roots: &[PathBuf]) -> Found {
    let mut found = Found::default();
    let mut queue: VecDeque<(PathBuf, usize)> = roots.iter().map(|r| (r.clone(), 0)).collect();
    let mut seen = std::collections::HashSet::new();
    while let Some((dir, depth)) = queue.pop_front() {
        if seen.len() >= BUDGET {
            break;
        }
        if !dir.is_dir() || !seen.insert(dir.clone()) {
            continue;
        }
        if oj_savefile::is_user_dir(&dir) {
            found.saves.push(dir);
            continue;
        }
        let game = oj_gamedata::holds_game(&dir);
        if game {
            found.games.push(dir.clone());
        }
        if depth >= DEPTH {
            continue;
        }
        for child in subfolders(&dir) {
            let name = child.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            // (a game's own `data` folder is bulk files; elsewhere `data` is where a launcher keeps everything)
            if !skipped(&name) && !(game && name == "data") {
                queue.push_back((child, depth + 1));
            }
        }
    }
    found
}

/// A path without Windows' `\\?\` prefix, which some of the launcher's records carry.
pub(crate) fn plain(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => path,
    }
}

/// Every whole path written anywhere in a JSON value, whatever its key is called.
fn paths_in(value: &serde_json::Value, out: &mut Vec<PathBuf>) {
    match value {
        serde_json::Value::String(s) => {
            let path = plain(PathBuf::from(s));
            if path.is_absolute() {
                out.push(path);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|v| paths_in(v, out)),
        serde_json::Value::Object(o) => o.values().for_each(|v| paths_in(v, out)),
        _ => {}
    }
}

/// The folders a launcher's records name: the `.json` files in its settings folder and in the folders directly in it.
pub(crate) fn recorded_folders(settings: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = subfolders(settings);
    dirs.push(settings.to_path_buf());
    for entry in dirs.iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()) {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "json") || entry.metadata().map_or(true, |m| m.len() > 1 << 20) {
            continue;
        }
        let value = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok());
        if let Some(value) = value {
            paths_in(&value, &mut out);
        }
    }
    // Not files, the builder's working folders, or so wide a folder (a drive, the home folder) that it says nothing.
    let home = crate::platform::home_dir();
    out.retain(|p| {
        p.is_dir()
            && p.parent().is_some()
            && Some(p) != home.as_ref()
            && !p.file_name().is_some_and(|n| skipped(&n.to_string_lossy()))
    });
    out.sort();
    out.dedup();
    out
}

/// Where Longshot is known to keep things, and whatever its launcher says besides.
pub(crate) fn roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> =
        crate::platform::home_dir().map(|h| h.join("Games").join("Longshot")).into_iter().collect();
    out.extend(oj_savefile::default_data_dir());
    // (one above the newer launcher's `data`, in case it is renamed)
    out.extend(oj_savefile::launcher_install_data().map(|d| match d.parent() {
        Some(above) if cfg!(windows) => above.to_path_buf(),
        _ => d,
    }));
    if let Some(settings) = oj_savefile::launcher_settings_dir() {
        out.extend(recorded_folders(&settings));
        // Some installs keep versions and profiles in the launcher's settings folder itself [I: one player's report].
        out.push(settings);
    }
    // Wherever Longshot's programs have been seen running from.
    out.extend(crate::seen::folders());
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.clone()));
    out
}

static KEPT: Mutex<Option<(Instant, Arc<Found>)>> = Mutex::new(None);

/// Has [`installed`] look again, as when there is somewhere new to look.
pub(crate) fn forget() {
    *KEPT.lock().unwrap() = None;
}

/// What lies under [`roots`], looked for again every so often.
pub(crate) fn installed() -> Arc<Found> {
    let mut kept = KEPT.lock().unwrap();
    match &*kept {
        Some((at, found)) if at.elapsed() < KEPT_FOR => found.clone(),
        _ => {
            let found = Arc::new(scan(&roots()));
            *kept = Some((Instant::now(), found.clone()));
            found
        }
    }
}

/// The save folder in a folder the player chose, however it is laid out inside.
pub(crate) fn saves_in(chosen: &Path) -> Option<PathBuf> {
    oj_savefile::resolve_save_dir(chosen).or_else(|| oj_savefile::most_active(scan(&[chosen.to_path_buf()]).saves))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oj-discover-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn finds_a_game_and_saves_under_names_it_has_never_seen() {
        let root = temp("renamed");
        let game = root.join("kept").join("editions").join("abc").join("made").join("main");
        file(&game.join("data").join("longshot_romfs.idx"));
        let saves = root.join("kept").join("players").join("me").join("progress").join("user0");
        file(&saves.join("slot_00").join("progress.sav"));
        // Copies and scratch folders are not what is in use.
        file(&root.join("save-backups").join("old").join("slot_00").join("progress.sav"));
        file(&root.join("cache").join("build").join("data").join("longshot_romfs.idx"));
        let found = scan(std::slice::from_ref(&root));
        assert_eq!(found.games, [game]);
        assert_eq!(found.saves, std::slice::from_ref(&saves));
        assert_eq!(saves_in(&root), Some(saves));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn follows_any_folder_a_launcher_writes_down() {
        let root = temp("records");
        let (moved, work) = (root.join("moved"), root.join("work"));
        std::fs::create_dir_all(&moved).unwrap();
        std::fs::create_dir_all(&work).unwrap();
        let settings = root.join("settings");
        std::fs::create_dir_all(settings.join("places")).unwrap();
        let quoted = |p: &Path| serde_json::to_string(p).unwrap();
        std::fs::write(
            settings.join("places").join("a.json"),
            format!(r#"{{"someNewKey":[{{"at":{}}}],"work":{},"x":"not/absolute"}}"#, quoted(&moved), quoted(&work)),
        )
        .unwrap();
        assert_eq!(recorded_folders(&settings), [moved]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_an_install_kept_in_the_launchers_own_folder() {
        assert!(oj_savefile::launcher_settings_dir().is_none_or(|d| roots().contains(&d)));
        let root = temp("launcher-home").join("LongshotLauncher");
        let game = root.join("versions").join("nightly-859-9b7aaea4").join("builds").join("default");
        file(&game.join("data").join("longshot_romfs.idx"));
        let user = root.join("profiles").join("default").join("saves").join("save").join("user0");
        file(&user.join("slot_00").join("progress.sav"));
        assert_eq!(crate::game_dir::newest_build(&root), Some(game.clone()));
        assert_eq!(scan(std::slice::from_ref(&root)).games, [game]);
        assert_eq!(oj_savefile::resolve_save_dir(&root), Some(user));
        std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn the_long_path_prefix_is_dropped() {
        assert_eq!(plain(PathBuf::from(r"\\?\C:\a")), PathBuf::from(r"C:\a"));
        assert_eq!(plain(PathBuf::from(r"\\?\UNC\a\b")), PathBuf::from(r"\\?\UNC\a\b"));
    }
}
