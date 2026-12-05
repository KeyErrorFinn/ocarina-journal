//! Where Longshot has actually been seen: the folders its programs ran from and the save folder the running game named.
//! These hold whatever Longshot calls its folders, and are kept in the app's own data folder so they are found again
//! while the game is closed. Nothing in them is written to.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::discover;
use crate::platform;
use crate::storage::{load_json, store_json};
use serde::{Deserialize, Serialize};

const FILE: &str = "seen.json";
/// How many of each to keep, the latest first.
const KEPT: usize = 8;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Seen {
    folders: Vec<PathBuf>,
    saves: Vec<PathBuf>,
}

fn seen() -> &'static Mutex<Seen> {
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(load_json(FILE)))
}

/// The save folder the connected game says it has mounted.
static MOUNTED: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Moves `item` to the front of `list`; false when it was there already.
fn note(list: &mut Vec<PathBuf>, item: PathBuf) -> bool {
    if list.first() == Some(&item) {
        return false;
    }
    list.retain(|p| *p != item);
    list.insert(0, item);
    list.truncate(KEPT);
    true
}

/// A folder that holds far more than Longshot, so searching it would say nothing and read much that isn't ours.
fn wide(dir: &Path) -> bool {
    const SHARED: [&str; 12] = [
        "users",
        "home",
        "downloads",
        "desktop",
        "documents",
        "games",
        "appdata",
        "local",
        "roaming",
        "programs",
        "program files",
        "program files (x86)",
    ];
    dir.parent().is_none()
        || platform::home_dir().is_some_and(|h| h == dir)
        || dir.file_name().is_some_and(|n| SHARED.iter().any(|s| n.eq_ignore_ascii_case(s)))
}

/// The folders worth searching because a Longshot program runs from `exe`. For a game (in the folder `game`) that is
/// the highest folder a few levels up that is still Longshot's own, which holds its other builds and its profiles. For
/// any other of its programs, such as a launcher kept beside its data, it is the program's folder, or the folders in it
/// named after Longshot when it sits somewhere shared.
fn places(exe: &Path, game: Option<&Path>) -> Vec<PathBuf> {
    if let Some(game) = game {
        return game.ancestors().take(5).take_while(|d| !wide(d)).last().map(Path::to_path_buf).into_iter().collect();
    }
    let Some(folder) = exe.parent() else { return Vec::new() };
    if !wide(folder) {
        return vec![folder.to_path_buf()];
    }
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().contains("longshot"))
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect()
}

/// Remembers where a running Longshot program, and the game it runs, are kept.
pub(crate) fn program(exe: &Path, game: Option<&Path>) {
    let found = places(exe, game);
    let mut seen = seen().lock().unwrap();
    let mut changed = false;
    for place in found {
        // (one already known keeps its place, so two programs running together don't rewrite the file every round)
        if !seen.folders.contains(&place) {
            changed |= note(&mut seen.folders, place);
        }
    }
    if changed {
        store_json(FILE, &*seen);
        drop(seen);
        discover::forget();
    }
}

/// Takes the save folder the connected game names, or forgets it when the game goes.
pub(crate) fn mounted(path: Option<&str>) {
    let path = path.map(|p| discover::plain(PathBuf::from(p))).filter(|p| p.is_absolute() && p.is_dir());
    if let Some(p) = &path {
        let mut seen = seen().lock().unwrap();
        if note(&mut seen.saves, p.clone()) {
            store_json(FILE, &*seen);
        }
    }
    *MOUNTED.lock().unwrap() = path;
}

/// The save folder of the game now running, once it holds a save.
pub(crate) fn mounted_saves() -> Option<PathBuf> {
    let path = MOUNTED.lock().unwrap().clone()?;
    oj_savefile::most_active([path])
}

/// Save folders games have named before.
pub(crate) fn saves() -> Vec<PathBuf> {
    seen().lock().unwrap().saves.clone()
}

/// Folders Longshot's programs have run from.
pub(crate) fn folders() -> Vec<PathBuf> {
    seen().lock().unwrap().folders.iter().filter(|p| p.is_dir()).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_game_leads_to_longshots_own_folder_however_it_is_laid_out() {
        let games = std::env::temp_dir().join("oj-seen").join("Games");
        let data = games.join("Anything").join("renamed");
        for build in [
            data.join("versions").join("abc").join("builds").join("default"),
            data.join("kept").join("abc").join("made").join("main"),
        ] {
            assert_eq!(places(&build.join("longshot-game.exe"), Some(&build)), std::slice::from_ref(&data));
        }
        // Nothing above a shared folder is searched.
        let shallow = games.join("Longshot").join("v3");
        assert_eq!(places(&shallow.join("longshot.exe"), Some(&shallow)), [games.join("Longshot")]);
    }

    #[test]
    fn a_launcher_somewhere_shared_leads_only_to_folders_named_after_longshot() {
        let root = std::env::temp_dir().join(format!("oj-seen-launcher-{}", std::process::id()));
        let downloads = root.join("Downloads");
        for d in ["Longshot", "holiday photos"] {
            std::fs::create_dir_all(downloads.join(d)).unwrap();
        }
        assert_eq!(places(&downloads.join("LongshotLauncher.exe"), None), [downloads.join("Longshot")]);
        let own = root.join("portable");
        assert_eq!(places(&own.join("LongshotLauncher.exe"), None), [own]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_latest_seen_comes_first_and_the_list_stays_short() {
        let mut list = Vec::new();
        for i in 0..20 {
            assert!(note(&mut list, PathBuf::from(i.to_string())));
        }
        assert!(!note(&mut list, PathBuf::from("19")));
        assert!(note(&mut list, PathBuf::from("15")));
        assert_eq!((list.len(), list[0].to_str()), (KEPT, Some("15")));
    }
}
