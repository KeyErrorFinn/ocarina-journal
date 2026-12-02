//! Finding the game folder. Longshot has put builds in several places [V: Longshot's source at commit 7efa670 and
//! LongshotLauncher's at 50f0cb2, `docs/paths.md`]: `Games/Longshot/<channel>/<version>`; the newer launcher's
//! `<data>/versions/<id>/builds/<build>`, where `<data>` is `%LOCALAPPDATA%\Longshot\data` unless chosen otherwise,
//! or `Longshot/data` beside a portable launcher; and a version folder run by itself, `builds/default`.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::discover;
use oj_gamedata::holds_game;

fn subdirs(p: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

/// The builds of a version folder.
fn version_builds(version: &Path) -> Vec<PathBuf> {
    subdirs(&version.join("builds"))
}

/// Every game folder under `root`, whichever of the layouts it holds.
fn builds_under(root: &Path) -> Vec<PathBuf> {
    if holds_game(root) {
        return vec![root.to_path_buf()];
    }
    let mut found = Vec::new();
    // Directly under it (`v3.0.0`) or one level deeper, under a channel (`stable/v3.1.1`).
    for first in subdirs(root) {
        if holds_game(&first) {
            found.push(first);
        } else {
            found.extend(subdirs(&first));
        }
    }
    // A version folder, a folder of them, or a launcher folder holding that.
    found.extend(version_builds(root));
    let data = [
        root.to_path_buf(),
        root.join("data"),
        root.join("Longshot"),
        root.join("Longshot").join("data"),
        root.join("LongshotLauncher-data"),
    ];
    for d in &data {
        found.extend(subdirs(&d.join("versions")).iter().flat_map(|v| version_builds(v)));
        found.extend(subdirs(&d.join("builds")).iter().flat_map(|c| subdirs(c)));
        found.extend(subdirs(&d.join("builds")));
    }
    found.retain(|p| holds_game(p));
    found
}

/// When a build was last made.
fn built(dir: &Path) -> Option<SystemTime> {
    ["data/image.bin", "image.bin"]
        .iter()
        .find_map(|f| std::fs::metadata(dir.join(f)).ok())
        .or_else(|| std::fs::metadata(dir).ok())?
        .modified()
        .ok()
}

fn newest(builds: Vec<PathBuf>) -> Option<PathBuf> {
    builds.into_iter().max_by_key(|p| built(p))
}

/// The newest game folder under `root`, or `root` itself when it is one. A layout not known here is searched for.
pub(crate) fn newest_build(root: &Path) -> Option<PathBuf> {
    newest(builds_under(root)).or_else(|| newest(discover::scan(&[root.to_path_buf()]).games))
}

/// The game folder a `longshot` program runs from: its own folder in the newest layout, or the one above its `bin`.
pub(crate) fn beside(exe: &Path) -> Option<PathBuf> {
    let beside = exe.parent()?;
    let above = beside.parent().filter(|_| beside.file_name().is_some_and(|n| n == "bin"));
    [Some(beside), above].into_iter().flatten().find(|d| oj_gamedata::holds_game(d)).map(Path::to_path_buf)
}

/// The game folder a running `longshot` program belongs to. The launcher's `Longshot.exe` in a version folder leads to
/// that version's builds.
pub(crate) fn of_process(exe: &Path) -> Option<PathBuf> {
    beside(exe).or_else(|| newest_build(exe.parent()?))
}

fn json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// When each version was last played, by the profiles under a launcher's data folder: the version a profile names and
/// its `last_played` [V: observed on a nightly install, 2026-12-02].
fn played(data: &Path) -> Vec<(String, SystemTime)> {
    subdirs(&data.join("profiles"))
        .iter()
        .filter_map(|p| {
            let v = json(&p.join("profile.json"))?;
            let at: jiff::Timestamp = v["last_played"].as_str()?.parse().ok()?;
            let at = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(at.as_second()).ok()?);
            Some((v["version"].as_str()?.to_string(), at))
        })
        .collect()
}

/// The build in use: the one made or played most recently.
fn current(builds: Vec<PathBuf>, played: &[(String, SystemTime)]) -> Option<PathBuf> {
    builds.into_iter().max_by_key(|build| {
        let last = played.iter().filter(|(id, _)| build.iter().any(|part| part == id.as_str())).map(|(_, at)| *at);
        last.chain(built(build)).max()
    })
}

/// The build in use anywhere Longshot is known, recorded or found to put one.
pub(crate) fn find_installed() -> Option<PathBuf> {
    let found = discover::installed();
    let roots = discover::roots();
    let mut builds: Vec<PathBuf> = roots.iter().flat_map(|r| builds_under(r)).collect();
    builds.extend(found.games.iter().cloned());
    builds.sort();
    builds.dedup();
    let profiles: Vec<_> = oj_savefile::launcher_install_data()
        .into_iter()
        .chain(roots.iter().cloned())
        .flat_map(|d| played(&d))
        .collect();
    current(builds, &profiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oj-gamedir-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn unpacked(dir: &Path) {
        std::fs::create_dir_all(dir.join("romfs").join("GameData")).unwrap();
    }

    fn indexed(dir: &Path) {
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("data").join("longshot_romfs.idx"), b"LSRI").unwrap();
    }

    #[test]
    fn finds_builds_in_each_layout() {
        for (name, build, from) in [
            ("direct", "v3.0.0", ""),
            ("channel", "stable/v3.1.1", ""),
            ("data", "versions/0123/builds/default", ""),
            ("portable", "Longshot/data/versions/0123/builds/default", ""),
            ("version", "builds/default", ""),
            ("itself", "data/versions/0123/builds/default", "data/versions/0123/builds/default"),
        ] {
            let root = temp(name);
            indexed(&root.join(build));
            assert_eq!(newest_build(&root.join(from)), Some(root.join(build)), "{name}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn the_build_made_last_wins() {
        let root = temp("newest");
        unpacked(&root.join("v3.0.0"));
        assert_eq!(newest_build(&root), Some(root.join("v3.0.0")));
        // Wait so the folder times differ on coarse filesystems.
        std::thread::sleep(std::time::Duration::from_millis(1_100));
        unpacked(&root.join("stable").join("v3.1.1"));
        assert_eq!(newest_build(&root), Some(root.join("stable").join("v3.1.1")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_running_game_is_found_from_either_place_of_its_program() {
        let root = temp("process");
        let new = root.join("new");
        indexed(&new);
        assert_eq!(of_process(&new.join("longshot.exe")), Some(new.clone()));
        let old = root.join("old");
        unpacked(&old);
        assert_eq!(of_process(&old.join("bin").join("longshot.exe")), Some(old));
        let version = root.join("version");
        indexed(&version.join("builds").join("default"));
        assert_eq!(of_process(&version.join("Longshot.exe")), Some(version.join("builds").join("default")));
        assert_eq!(of_process(&root.join("elsewhere").join("longshot.exe")), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_version_played_last_beats_one_built_later() {
        let root = temp("played");
        let (first, second) =
            (root.join("versions").join("aaa").join("b"), root.join("versions").join("bbb").join("b"));
        indexed(&first);
        std::thread::sleep(std::time::Duration::from_millis(1_100));
        indexed(&second);
        let builds = vec![first.clone(), second.clone()];
        assert_eq!(current(builds.clone(), &[]), Some(second));
        let profile = root.join("profiles").join("default");
        std::fs::create_dir_all(&profile).unwrap();
        std::fs::write(profile.join("profile.json"), r#"{"version":"aaa","last_played":"2099-01-01T00:00:00Z"}"#)
            .unwrap();
        assert_eq!(current(builds, &played(&root)), Some(first));
        std::fs::remove_dir_all(root).unwrap();
    }
}
