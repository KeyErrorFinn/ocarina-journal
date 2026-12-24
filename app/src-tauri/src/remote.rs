//! The second screen: the server, its pairing state, and the window title count.

use crate::game_files::{
    bean_soil_of, lore_of, map_image_of, map_index_of, report_of, rumors_of, sound_of, tapestry_of,
};
use crate::settings::{persist_settings, remote_choice};
use crate::storage::{data_dir, load_json, store_json};
use crate::ui_state;
use crate::{emit, now_ms, LiveState, Shared};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// What the Settings page shows about the second screen.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct RemoteInfo {
    pub(crate) enabled: bool,
    /// Reachable from other devices on the network (otherwise only from this PC).
    pub(crate) lan: bool,
    /// The address to open.
    pub(crate) url: Option<String>,
    /// The same address with the pairing code in it: what the QR code holds. The page uses the code once and removes it
    /// from the address bar; the 4-digit code is never in it.
    pub(crate) link: Option<String>,
    /// The pairing code, `ABCD-EFGH`.
    pub(crate) code: Option<String>,
    /// When the 4-digit code stops being the current one (milliseconds since 1970). The code itself is not part of the
    /// state: the Settings page asks for it (`get_remote_pin`) only while the player has it shown.
    pub(crate) pin_ends_ms: Option<u64>,
    /// Screens that have paired.
    pub(crate) screens: Vec<RemoteScreen>,
    pub(crate) error: Option<String>,
}

/// A paired screen as it is kept between runs (the cookie's token is never kept, only its hash).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SavedScreen {
    pub(crate) id: String,
    pub(crate) token_hash: String,
    pub(crate) name: String,
    pub(crate) addr: String,
    pub(crate) since_ms: u64,
    /// Last time it used the page, in milliseconds since 1970 (0 in a file from before this was kept).
    #[serde(default)]
    pub(crate) last_seen_ms: u64,
}

pub(crate) const SESSIONS_FILE: &str = "remote_sessions.json";

pub(crate) fn load_sessions() -> Vec<oj_remote::SavedSession> {
    load_json::<Vec<SavedScreen>>(SESSIONS_FILE)
        .into_iter()
        .map(|x| oj_remote::SavedSession {
            id: x.id,
            token_hash: x.token_hash,
            name: x.name,
            addr: x.addr,
            since_ms: x.since_ms,
            last_seen_ms: if x.last_seen_ms == 0 { now_ms() } else { x.last_seen_ms },
        })
        .collect()
}

/// Keeps the paired screens so they are still paired the next time the app runs. Written only when the list changed.
pub(crate) fn save_sessions(server: &oj_remote::Server) {
    static LAST: Mutex<String> = Mutex::new(String::new());
    let list: Vec<SavedScreen> = server
        .saved_sessions()
        .into_iter()
        .map(|x| SavedScreen {
            id: x.id,
            token_hash: x.token_hash,
            name: x.name,
            addr: x.addr,
            since_ms: x.since_ms,
            last_seen_ms: x.last_seen_ms,
        })
        .collect();
    let json = serde_json::to_string(&list).unwrap_or_default();
    let mut last = LAST.lock().unwrap();
    if *last != json {
        store_json(SESSIONS_FILE, &list);
        *last = json;
    }
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct RemoteScreen {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) addr: String,
    pub(crate) since_ms: u64,
    pub(crate) online: bool,
}

#[derive(Default)]
pub(crate) struct RemoteSlot(pub(crate) Mutex<Option<Arc<oj_remote::Server>>>);

/// The running second-screen server, if any. Callers use the copy and leave the slot unlocked, so nothing they ask of
/// the server can end up waiting for the slot.
pub(crate) fn running_remote(app: &AppHandle) -> Option<Arc<oj_remote::Server>> {
    app.state::<RemoteSlot>().0.lock().unwrap().clone()
}

/// Desktop-only check of the network this server actually listens on. No pairing data or paths are returned.
#[tauri::command]
pub(crate) async fn check_lan_firewall(app: AppHandle) -> Option<serde_json::Value> {
    let addr = running_remote(&app)?.addr();
    if addr.ip().is_loopback() {
        return None;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let powershell = std::path::PathBuf::from(std::env::var_os("SystemRoot")?)
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let mut command = std::process::Command::new(powershell);
        command
            .args(["-NoProfile", "-NonInteractive", "-Command", include_str!("windows_firewall.ps1")])
            .env("OJ_FIREWALL_ADDR", addr.ip().to_string())
            .env("OJ_FIREWALL_PORT", addr.port().to_string())
            .env("OJ_FIREWALL_EXE", std::env::current_exe().ok()?)
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        let output = tokio::time::timeout(
            Duration::from_secs(10),
            tokio::process::Command::from(command).kill_on_drop(true).output(),
        )
        .await
        .ok()?
        .ok()?;
        if output.status.success() {
            return serde_json::from_slice(&output.stdout).ok();
        }
    }
    None
}

/// The state a browser on another device gets: no folder paths, no pipe name, no error text that could hold one.
pub(crate) fn remote_view(s: &LiveState) -> serde_json::Value {
    let mut v = s.clone();
    v.save_dir = None;
    v.game_dir = None;
    v.game_folder = None;
    v.pipe = String::new();
    v.last_error = None;
    v.remote = RemoteInfo::default();
    v.update = None;
    v.update_check_auto = false;
    serde_json::to_value(v).unwrap_or(serde_json::Value::Null)
}

pub(crate) struct RemoteBackend(pub(crate) AppHandle);

/// Updates only the app's shared progress file; game files, saves and desktop settings are unreachable here.
#[tauri::command]
pub(crate) fn sync_ui(
    app: AppHandle,
    key: String,
    value: serde_json::Value,
    initialize: bool,
) -> Result<ui_state::UiState, String> {
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        let mut next = s.ui_state.clone();
        next.apply(&key, value, initialize)?;
        if next.revision != s.ui_state.revision {
            let path = data_dir().ok_or("App data folder is unavailable.")?.join("shared_progress.json");
            let bytes = serde_json::to_vec(&next).map_err(|_| "Could not encode shared progress.")?;
            let temp = path.with_extension("tmp");
            std::fs::write(&temp, bytes).map_err(|_| "Could not save shared progress.")?;
            std::fs::rename(temp, path).map_err(|_| "Could not save shared progress.")?;
            s.ui_state = next;
        }
        s.clone()
    };
    emit(&app, &snap);
    Ok(snap.ui_state)
}

impl oj_remote::Backend for RemoteBackend {
    fn call(
        &self,
        cmd: String,
        args: serde_json::Value,
    ) -> futures::future::BoxFuture<'static, Result<oj_remote::Reply, String>> {
        use oj_remote::Reply;
        let app = self.0.clone();
        let name = args.get("name").and_then(|v| v.as_str()).map(str::to_string);
        let whole = args.get("whole").and_then(|v| v.as_bool()).unwrap_or(false);
        Box::pin(async move {
            let json = |v: Result<serde_json::Value, serde_json::Error>| v.map(Reply::Json).map_err(|e| e.to_string());
            match cmd.as_str() {
                "get_state" => Ok(Reply::Json(remote_view(&app.state::<Shared>().0.lock().unwrap()))),
                "sync_ui" => json(serde_json::to_value(sync_ui(
                    app,
                    args.get("key").and_then(|v| v.as_str()).ok_or("Missing progress key.")?.into(),
                    args.get("value").cloned().ok_or("Missing progress value.")?,
                    args.get("initialize").and_then(|v| v.as_bool()).unwrap_or(false),
                )?)),
                "get_report" => json(serde_json::to_value(report_of(&app).await?)),
                "get_map_index" => Ok(Reply::Json(map_index_of(app).await?)),
                "get_tapestry" => json(serde_json::to_value(tapestry_of(app).await?)),
                "get_lore" => json(serde_json::to_value(lore_of(app).await?)),
                "get_rumors" => json(serde_json::to_value(rumors_of(app).await?)),
                "get_bean_soil" => json(serde_json::to_value(bean_soil_of(app).await?)),
                "get_map_image" => map_image_of(app, name.ok_or("name is missing")?).await.map(Reply::Bytes),
                "get_sound" => sound_of(app, name.ok_or("name is missing")?, whole).await.map(Reply::Bytes),
                _ => Err("No such command.".into()),
            }
        })
    }
    fn state(&self) -> serde_json::Value {
        remote_view(&self.0.state::<Shared>().0.lock().unwrap())
    }
}

/// The app's own built page, served to the second screen.
pub(crate) struct AppPage(pub(crate) AppHandle);

impl oj_remote::Assets for AppPage {
    fn get(&self, path: &str) -> Option<(Vec<u8>, String)> {
        let asset = self.0.asset_resolver().get(path.to_string())?;
        Some((asset.bytes.to_vec(), asset.mime_type))
    }
}

/// Refreshes what the Settings page shows about the second screen from the running server.
pub(crate) fn refresh_remote(app: &AppHandle, error: Option<String>) {
    let info = match running_remote(app) {
        Some(server) => {
            save_sessions(&server);
            let addr = server.addr();
            let pin_ends_ms = server.pin().1;
            RemoteInfo {
                enabled: true,
                lan: !addr.ip().is_loopback(),
                url: Some(format!("http://{addr}/")),
                link: Some(format!("http://{addr}/?code={}", server.code().replace('-', ""))),
                code: Some(server.code()),
                pin_ends_ms: Some(pin_ends_ms),
                screens: server
                    .screens()
                    .into_iter()
                    .map(|x| RemoteScreen {
                        id: x.id,
                        name: x.name,
                        addr: x.addr,
                        since_ms: x.since_ms,
                        online: x.online,
                    })
                    .collect(),
                error,
            }
        }
        None => RemoteInfo { error, ..Default::default() },
    };
    let snap = {
        let shared = app.state::<Shared>();
        let mut s = shared.0.lock().unwrap();
        s.remote = info;
        s.clone()
    };
    emit(app, &snap);
    set_window_title(app, &snap.remote);
}

/// The window's name says how many screens have the page open, while the second screen is on.
pub(crate) fn set_window_title(app: &AppHandle, remote: &RemoteInfo) {
    let open = remote.screens.iter().filter(|x| x.online).count();
    let title = if remote.enabled {
        format!("Ocarina Journal · {open} {} connected", if open == 1 { "device" } else { "devices" })
    } else {
        "Ocarina Journal".to_string()
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&title);
    }
}

/// The player's choice for the second screen, from the Settings page: starts or stops it, and remembers the choice so it
/// comes back the next time the app starts.
#[tauri::command]
pub(crate) async fn set_remote(app: AppHandle, enabled: bool, lan: bool) -> Result<(), String> {
    let started = start_remote(&app, enabled, lan).await;
    if started.is_ok() {
        *remote_choice().lock().unwrap() = (enabled, enabled && lan);
        persist_settings();
    }
    started
}

/// Starts or stops the second screen. `lan` listens on this PC's private network address (never on every address);
/// without it only this PC can reach it.
pub(crate) async fn start_remote(app: &AppHandle, enabled: bool, lan: bool) -> Result<(), String> {
    let app = app.clone();
    // Stop first, so the port is free again for a restart with the other choice.
    let old = app.state::<RemoteSlot>().0.lock().unwrap().take();
    drop(old);
    if !enabled {
        refresh_remote(&app, None);
        return Ok(());
    }
    let bind = if lan {
        match crate::lan::private_lan_ip() {
            Some(ip) => ip,
            None => {
                let msg = "No private network address found (this PC isn't on a home or office network).".to_string();
                refresh_remote(&app, Some(msg.clone()));
                return Err(msg);
            }
        }
    } else {
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    };
    let changed = {
        let app = app.clone();
        Arc::new(move || refresh_remote(&app, None))
    };
    match oj_remote::start(oj_remote::Config {
        bind,
        port: 8765,
        backend: Arc::new(RemoteBackend(app.clone())),
        assets: Arc::new(AppPage(app.clone())),
        sessions: load_sessions(),
        idle_life: Duration::from_secs(7 * 24 * 60 * 60),
        on_change: changed,
    })
    .await
    {
        Ok(server) => {
            *app.state::<RemoteSlot>().0.lock().unwrap() = Some(Arc::new(server));
            refresh_remote(&app, None);
            Ok(())
        }
        Err(e) => {
            let msg = format!("Couldn't start the second screen: {e}");
            refresh_remote(&app, Some(msg.clone()));
            Err(msg)
        }
    }
}

/// A new pairing code; every paired screen has to pair again. (`async` so it never runs on the window's own thread.)
#[tauri::command]
pub(crate) async fn rotate_remote_code(app: AppHandle) {
    if let Some(server) = running_remote(&app) {
        server.rotate_code();
    }
    refresh_remote(&app, None);
}

/// The 4-digit code, for the Settings page while the player has it shown. Only the app's own window can ask.
#[tauri::command]
pub(crate) async fn get_remote_pin(app: AppHandle) -> Option<String> {
    running_remote(&app).map(|server| server.pin().0)
}

/// Signs one paired screen out; it has to pair again. `id` is the one the Settings page got from the list.
#[tauri::command]
pub(crate) async fn disconnect_remote_screen(app: AppHandle, id: String) {
    if let Some(server) = running_remote(&app) {
        server.disconnect(&id);
    }
    refresh_remote(&app, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_never_gets_folders_pipe_names_or_error_text() {
        let s = LiveState {
            save_dir: Some(r"C:\Users\me\saves".into()),
            game_dir: Some(r"D:\Games\Longshot".into()),
            pipe: "longshot-secret".into(),
            last_error: Some(r"could not open C:\Users\me\saves".into()),
            update_check_auto: true,
            ..Default::default()
        };
        let seen = remote_view(&s).to_string();
        for private in ["Users", "Games", "longshot-secret", "could not open"] {
            assert!(!seen.contains(private), "{private} reached a browser");
        }
    }
}
