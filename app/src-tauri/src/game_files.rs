//! Reads from the player's game folder: the report, maps, tapestry, lore, rumours, sounds and bean soil.

use crate::platform;
use crate::save_log::note_saves;
use crate::settings::{current_save_dir, save_dir};
use crate::storage::{data_dir, write_atomic};
use crate::{emit, Shared};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Clone)]
pub(crate) struct ReportFile {
    pub(crate) modified_ms: u64,
    pub(crate) report: serde_json::Value,
}

/// Built once per change of the saves; building the catalogue reads the game's files (about half a second).
#[derive(Default)]
pub(crate) struct ReportCache {
    pub(crate) game: Option<(std::path::PathBuf, Arc<oj_gamedata::Game>)>,
    pub(crate) built: Option<(std::path::PathBuf, u64, ReportFile)>,
}

pub(crate) struct Reports(pub(crate) Mutex<ReportCache>);

/// The game folder: `OJ_GAME`, the running game's folder, else the newest build under `~/Games/Longshot` (directly, or inside a channel folder such as `stable/`).
pub(crate) fn find_game_dir(running: Option<&str>) -> Option<std::path::PathBuf> {
    let ok = |p: &std::path::Path| p.join("romfs").join("GameData").is_dir() || p.join("GameData").is_dir();
    if let Some(p) = std::env::var_os("OJ_GAME").map(std::path::PathBuf::from).filter(|p| ok(p)) {
        return Some(p);
    }
    if let Some(p) = running.map(std::path::PathBuf::from).filter(|p| ok(p)) {
        return Some(p);
    }
    newest_build(&platform::home_dir()?.join("Games").join("Longshot"))
}

pub(crate) fn newest_build(root: &std::path::Path) -> Option<std::path::PathBuf> {
    let ok = |p: &std::path::Path| p.join("romfs").join("GameData").is_dir() || p.join("GameData").is_dir();
    if ok(root) {
        return Some(root.to_path_buf());
    }
    // Builds sit either directly under the root (`v3.0.0-rc.4`) or one level deeper, under a release channel
    // (`stable/v3.1.1`); look at both and take the most recently changed.
    let subdirs = |p: &std::path::Path| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
    };
    let mut dirs = Vec::new();
    for first in subdirs(root) {
        if ok(&first) {
            dirs.push(first);
        } else {
            dirs.extend(subdirs(&first).into_iter().filter(|p| ok(p)));
        }
    }
    dirs.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    dirs.pop()
}

pub(crate) fn newest_save_ms(dir: &std::path::Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::metadata(e.path().join("progress.sav")).and_then(|m| m.modified()).ok())
        .filter_map(|m| m.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .max()
        .unwrap_or(0)
}

/// A hand-made report file, used when the game folder cannot be read (`OJ_REPORT`, or the app folder under LOCALAPPDATA).
pub(crate) fn report_file() -> Option<ReportFile> {
    let path = std::env::var_os("OJ_REPORT")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(data_dir()?.join("report.json")))?;
    let modified_ms =
        std::fs::metadata(&path).and_then(|m| m.modified()).ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
    Some(ReportFile { modified_ms, report: serde_json::from_slice(&std::fs::read(&path).ok()?).ok()? })
}

pub(crate) fn build_report(cache: &mut ReportCache, game_dir: Option<&str>) -> Result<Option<ReportFile>, String> {
    let saves = save_dir(game_dir).ok_or("no Longshot save folder found")?;
    let stamp = newest_save_ms(&saves);
    let dir =
        find_game_dir(game_dir).ok_or("no Longshot game folder found (set OJ_GAME to the folder that holds romfs)")?;
    if let Some((d, s, r)) = &cache.built {
        if *d == dir && *s == stamp {
            return Ok(Some(r.clone()));
        }
    }
    let game = match &cache.game {
        Some((d, g)) if *d == dir => g.clone(),
        _ => {
            let g = Arc::new(oj_gamedata::Game::open(&dir).map_err(|e| e.to_string())?);
            cache.game = Some((dir.clone(), g.clone()));
            g
        }
    };
    let rep = game.report(&saves, None).map_err(|e| e.to_string())?;
    let file = ReportFile { modified_ms: stamp, report: serde_json::to_value(rep).map_err(|e| e.to_string())? };
    cache.built = Some((dir, stamp, file.clone()));
    Ok(Some(file))
}

/// The save report: every collectible with its name, area and position, made here from the player's own game files
/// (read-only). Falls back to a report file if the game folder cannot be read. `Err` says why nothing could be built.
#[tauri::command]
pub(crate) async fn get_report(app: AppHandle) -> Result<Option<ReportFile>, String> {
    report_of(&app).await
}

pub(crate) async fn report_of(app: &AppHandle) -> Result<Option<ReportFile>, String> {
    let game_dir = app.state::<Shared>().0.lock().unwrap().game_dir.clone();
    let handle = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let reports = handle.state::<Reports>();
        let mut cache = reports.0.lock().unwrap();
        build_report(&mut cache, game_dir.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?;
    match res {
        Ok(r) => {
            if let (Some(file), Some(dir)) = (&r, current_save_dir(app)) {
                if let Some(log) = note_saves(&dir, &file.report) {
                    let snap = {
                        let shared = app.state::<Shared>();
                        let mut s = shared.0.lock().unwrap();
                        s.save_log = log;
                        s.clone()
                    };
                    emit(app, &snap);
                }
            }
            Ok(r)
        }
        Err(e) => report_file().map(Some).ok_or(e),
    }
}

/// The game's own map pictures and where things fall on them, read from the player's game folder. Decoded pictures
/// are cached under the app's folder in LOCALAPPDATA (they never leave the PC and are not part of the app).
#[derive(Default)]
pub(crate) struct Maps(
    pub(crate) Mutex<Option<(std::path::PathBuf, Arc<oj_gamedata::files::GameFiles>, serde_json::Value)>>,
);

pub(crate) fn map_source(
    app: &AppHandle,
) -> Result<(std::path::PathBuf, Arc<oj_gamedata::files::GameFiles>, serde_json::Value), String> {
    let game_dir = app.state::<Shared>().0.lock().unwrap().game_dir.clone();
    let dir = find_game_dir(game_dir.as_deref())
        .ok_or("no Longshot game folder found (set OJ_GAME to the folder that holds romfs)")?;
    let maps = app.state::<Maps>();
    let mut slot = maps.0.lock().unwrap();
    if let Some((d, f, i)) = slot.as_ref().filter(|(d, _, _)| *d == dir) {
        return Ok((d.clone(), f.clone(), i.clone()));
    }
    let files = Arc::new(oj_gamedata::files::GameFiles::open(&dir).map_err(|e| e.to_string())?);
    let index = serde_json::to_value(oj_gamedata::maps::map_index(&files).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    *slot = Some((dir.clone(), files.clone(), index.clone()));
    Ok((dir, files, index))
}

#[tauri::command]
pub(crate) async fn get_map_index(app: AppHandle) -> Result<serde_json::Value, String> {
    map_index_of(app).await
}

pub(crate) async fn map_index_of(app: AppHandle) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || map_source(&app).map(|(_, _, i)| i))
        .await
        .map_err(|e| e.to_string())?
}

/// The Threads of Time tapestry's sections, from the same game folder as the maps.
#[tauri::command]
pub(crate) async fn get_tapestry(app: AppHandle) -> Result<oj_gamedata::tapestry::Tapestry, String> {
    tapestry_of(app).await
}

pub(crate) async fn tapestry_of(app: AppHandle) -> Result<oj_gamedata::tapestry::Tapestry, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, files, _) = map_source(&app)?;
        oj_gamedata::tapestry::tapestry_index(&files).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) async fn get_lore(app: AppHandle) -> Result<oj_gamedata::lore::Lore, String> {
    lore_of(app).await
}

pub(crate) async fn lore_of(app: AppHandle) -> Result<oj_gamedata::lore::Lore, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, files, _) = map_source(&app)?;
        oj_gamedata::lore::lore(&files).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// One of the game's ocarina sounds (a note, or the game's recording of a song) as WAV bytes, decoded from the player's
/// own game files. Only ocarina sounds can be asked for (see `oj_gamedata::sound::allowed`).
#[tauri::command]
pub(crate) async fn get_sound(app: AppHandle, name: String, whole: bool) -> Result<tauri::ipc::Response, String> {
    sound_of(app, name, whole).await.map(tauri::ipc::Response::new)
}

pub(crate) async fn sound_of(app: AppHandle, name: String, whole: bool) -> Result<Vec<u8>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, files, _) = map_source(&app)?;
        // Notes are long sustained recordings; four seconds is plenty for a held note. Songs (`whole`) play to the end.
        let secs = if whole { 60.0 } else { 4.0 };
        oj_gamedata::sound::wav(&files, &name, secs).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) async fn get_rumors(app: AppHandle) -> Result<Vec<oj_gamedata::rumors::Rumor>, String> {
    rumors_of(app).await
}

pub(crate) async fn rumors_of(app: AppHandle) -> Result<Vec<oj_gamedata::rumors::Rumor>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, files, _) = map_source(&app)?;
        oj_gamedata::rumors::rumors(&files).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Magic bean soft soil, where each is and the route of the ride that grows from it.
#[tauri::command]
pub(crate) async fn get_bean_soil(app: AppHandle) -> Result<Vec<oj_gamedata::beans::BeanSpot>, String> {
    bean_soil_of(app).await
}

pub(crate) async fn bean_soil_of(app: AppHandle) -> Result<Vec<oj_gamedata::beans::BeanSpot>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, files, _) = map_source(&app)?;
        oj_gamedata::beans::bean_spots(&files).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// One picture (`world`, `field/<texture>`, `floor/<dungeon>/<floor>`, `tapestry/<layer>`) as JPEG or PNG bytes.
#[tauri::command]
pub(crate) async fn get_map_image(app: AppHandle, name: String) -> Result<tauri::ipc::Response, String> {
    map_image_of(app, name).await.map(tauri::ipc::Response::new)
}

pub(crate) async fn map_image_of(app: AppHandle, name: String) -> Result<Vec<u8>, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let (dir, files, _) = map_source(&app)?;
        let build = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let file = data_dir()
            .map(|d| {
                d.join("maps").join(build.replace(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-', "_"))
            })
            .map(|d| {
                d.join(format!(
                    "{}.{}",
                    name.replace('/', "~"),
                    if oj_gamedata::maps::is_painting(&name) { "jpg" } else { "png" }
                ))
            });
        if let Some(bytes) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
            return Ok(bytes);
        }
        let (bytes, _) = oj_gamedata::maps::map_file(&files, &name).map_err(|e| e.to_string())?;
        if let Some(f) = file {
            if f.parent().is_some_and(|p| std::fs::create_dir_all(p).is_ok()) {
                write_atomic(&f, &bytes);
            }
        }
        Ok(bytes)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_builds_directly_under_the_root_and_inside_a_channel_folder() {
        let root = std::env::temp_dir().join(format!("oj-builds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // The newest build is the one made last; wait so the folder times differ on coarse filesystems.
        let make = |rel: &str| {
            std::thread::sleep(std::time::Duration::from_millis(1_100));
            std::fs::create_dir_all(root.join(rel).join("romfs").join("GameData")).unwrap();
        };
        make("v3.0.0-rc.4");
        assert_eq!(newest_build(&root), Some(root.join("v3.0.0-rc.4")));
        make("stable/v3.1.1");
        assert_eq!(newest_build(&root), Some(root.join("stable").join("v3.1.1")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Builds the report from the real install on this PC. Opt in with `OJ_TEST_REAL=1` (it reads your game and saves,
    /// read-only, and needs them to exist).
    #[test]
    fn builds_and_caches_the_report_from_a_real_install() {
        if std::env::var_os("OJ_TEST_REAL").is_none() {
            return;
        }
        let mut cache = ReportCache::default();
        let first = build_report(&mut cache, None).expect("builds").expect("a report");
        assert_eq!(first.report["generator"], "oj-gamedata");
        assert!(first.report["slots"].as_array().is_some_and(|s| !s.is_empty()));
        let cats = first.report["categories"].as_array().unwrap();
        assert!(cats.iter().any(|c| c["id"] == "skulltulas" && c["of"] == 100));
        let started = std::time::Instant::now();
        let second = build_report(&mut cache, None).unwrap().unwrap();
        assert_eq!(second.modified_ms, first.modified_ms);
        assert!(started.elapsed() < std::time::Duration::from_millis(200), "second call should hit the cache");
    }
}
