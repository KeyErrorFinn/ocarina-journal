use std::sync::{atomic::Ordering, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use game_files::{find_game_dir, Maps, ReportCache, Reports};
use journal_store::{archive, day_start_ms, load_history, load_journal, save_journal, DaySummary};
use oj_bridge::{spawn, BridgeEvent, Config, LocalConnector};
use oj_journal::{Journal, Snapshot};
use oj_protocol::Game;
use oj_savefile::SlotSummary;
use remote::{remote_view, running_remote, start_remote, RemoteInfo, RemoteSlot};
use save_log::SaveEvent;
use serde::Serialize;
use settings::{auto_update_check, game_dir_is_chosen, remote_choice, save_dir, save_dir_is_chosen};
use storage::load_json;
use sysinfo::{ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter, Manager, State};
use update_check::run_update_check;

mod bridge_setup;
mod controller;
mod discover;
mod game_dir;
mod game_files;
mod journal_store;
mod lan;
mod platform;
mod remote;
mod save_log;
mod seen;
mod settings;
mod storage;
mod switch_pad;
mod ui_state;
mod update;
mod update_check;
mod window;

/// How the app is getting its data (see docs/research/COMPANION_APP_ARCHITECTURE.md).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    /// The bridge answers: live data.
    Live,
    /// Longshot is running but its control pipe is not available (the bridge was not enabled at launch).
    BridgeOff,
    /// The game is not running: only saved data.
    #[default]
    Offline,
}

/// Everything the UI shows; sent whole on each change (it is small).
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct LiveState {
    ui_state: ui_state::UiState,
    /// Linux launches use HOS_CONTROL in the process environment, not the persistent Windows env-file switch.
    bridge_config_supported: bool,
    mode: Mode,
    connected: bool,
    game_running: bool,
    pipe: String,
    version: Option<String>,
    game: Option<Game>,
    samples_dropped: u64,
    last_error: Option<String>,
    journal: Snapshot,
    save_dir: Option<String>,
    /// True when `save_dir` is the folder the player chose, not the one found automatically.
    save_dir_chosen: bool,
    saves: Vec<SlotSummary>,
    /// Whether the player asked for a check at every start.
    /// This app's own version.
    app_version: String,
    /// The second screen (a paired browser on the same network).
    remote: RemoteInfo,
    update_check_auto: bool,
    /// What the last update check found (not kept between runs).
    update: Option<update::UpdateInfo>,
    /// The running game's folder, when it is running.
    game_dir: Option<String>,
    /// The game folder in use, and whether the player chose it.
    game_folder: Option<String>,
    game_folder_chosen: bool,
    /// Earlier days, newest first (kept on disk).
    history: Vec<DaySummary>,
    /// What each game save changed, newest first (kept on disk). Works without the bridge.
    save_log: Vec<SaveEvent>,
}

impl LiveState {
    fn update_mode(&mut self) {
        self.mode = if self.connected {
            Mode::Live
        } else if self.game_running {
            Mode::BridgeOff
        } else {
            Mode::Offline
        };
    }
}

pub(crate) struct Shared(pub(crate) Arc<Mutex<LiveState>>);

#[tauri::command]
fn get_state(state: State<'_, Shared>) -> LiveState {
    state.0.lock().unwrap().clone()
}

/// The pipe name must match Longshot's `HOS_CONTROL` value. Override with `OJ_PIPE`.
pub(crate) fn pipe_name() -> String {
    platform::bridge_endpoint()
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub(crate) fn emit(handle: &AppHandle, s: &LiveState) {
    let _ = handle.emit("live-state", s);
    if let Some(server) = running_remote(handle) {
        server.push(&remote_view(s));
    }
}

/// Samples arrive about ten times a second; the UI does not need every one.
const EMIT_EVERY: Duration = Duration::from_millis(250);
/// How often to look for the game process and re-read the saves.
const POLL_EVERY: Duration = Duration::from_secs(3);

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Shared(Arc::new(Mutex::new(LiveState {
            ui_state: load_json("shared_progress.json"),
            bridge_config_supported: cfg!(windows),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            pipe: pipe_name(),
            ..Default::default()
        }))))
        .manage(Reports(Mutex::new(ReportCache::default())))
        .manage(Maps::default())
        .manage(RemoteSlot::default())
        .invoke_handler(tauri::generate_handler![
            get_state,
            remote::sync_ui,
            game_files::get_report,
            game_files::get_map_index,
            game_files::get_map_image,
            game_files::get_tapestry,
            game_files::get_lore,
            game_files::get_rumors,
            game_files::get_bean_soil,
            game_files::get_sound,
            bridge_setup::preview_enable_bridge,
            bridge_setup::apply_enable_bridge,
            bridge_setup::launch_game,
            settings::set_save_dir,
            settings::pick_folder,
            settings::set_game_dir,
            settings::get_linux_launcher,
            settings::choose_linux_launcher,
            update_check::check_for_update,
            update_check::set_auto_update_check,
            update_check::open_release_page,
            remote::set_remote,
            remote::check_lan_firewall,
            remote::rotate_remote_code,
            remote::disconnect_remote_screen,
            remote::get_remote_pin,
            window::set_pinned,
            window::set_frame,
            window::drag_window,
            window::quit_app,
            controller::set_controller,
            controller::record_combo,
            controller::controller_status
        ])
        .setup(|app| {
            let shared = app.state::<Shared>().0.clone();
            let auto = auto_update_check().load(Ordering::Relaxed);
            shared.lock().unwrap().update_check_auto = auto;
            if auto {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let _ = run_update_check(&handle).await;
                });
            }

            // The second screen comes back the way the player left it.
            let (remote_on, remote_lan) = *remote_choice().lock().unwrap();
            if remote_on {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let _ = start_remote(&handle, true, remote_lan).await;
                });
            }

            controller::watch(app.handle().clone());

            // Bridge client: live samples feed the journal.
            {
                let handle = app.handle().clone();
                let shared = shared.clone();
                tauri::async_runtime::spawn(async move {
                    let (bridge, mut rx) = spawn(LocalConnector { name: pipe_name() }, Config::default());
                    let mut history = load_history();
                    let (mut journal, mut day) = load_journal(now_ms(), &mut history);
                    {
                        let mut s = shared.lock().unwrap();
                        s.journal = journal.snapshot();
                        s.history = history.clone();
                        s.save_log = load_json("save_log.json");
                    }
                    let mut last_save = Instant::now();
                    let mut last_emit = Instant::now() - EMIT_EVERY;
                    while let Some(ev) = rx.recv().await {
                        let mut is_sample = false;
                        let snapshot = {
                            let mut s = shared.lock().unwrap();
                            match ev {
                                BridgeEvent::Connected(status) => {
                                    s.connected = true;
                                    s.last_error = None;
                                    s.version = status.and_then(|st| st.version);
                                }
                                BridgeEvent::Disconnected => {
                                    seen::mounted(None);
                                    s.connected = false;
                                    s.game = None;
                                    save_journal(day, &journal.snapshot());
                                }
                                BridgeEvent::Sample { game, .. } => {
                                    is_sample = true;
                                    let now = now_ms();
                                    let today = day_start_ms(now);
                                    if today != day {
                                        archive(&mut history, day, &journal.snapshot().totals);
                                        journal = Journal::new();
                                        day = today;
                                        s.history = history.clone();
                                    }
                                    journal.push_sample(now, &game);
                                    if last_save.elapsed() >= Duration::from_secs(10) {
                                        save_journal(day, &journal.snapshot());
                                        last_save = Instant::now();
                                    }
                                    s.journal = journal.snapshot();
                                    s.game = Some(*game);
                                }
                                BridgeEvent::ServerError { error, message } => {
                                    s.last_error = Some(message.unwrap_or(error));
                                }
                                BridgeEvent::Saves(path) => seen::mounted(Some(&path)),
                                BridgeEvent::Map(_) | BridgeEvent::Other { .. } => {}
                            }
                            s.samples_dropped = bridge.stats.samples_dropped.load(Ordering::Relaxed);
                            s.update_mode();
                            (!is_sample || last_emit.elapsed() >= EMIT_EVERY).then(|| s.clone())
                        };
                        if let Some(snap) = snapshot {
                            last_emit = Instant::now();
                            emit(&handle, &snap);
                        }
                    }
                });
            }

            // Poller: is the game running, and what do its saves say?
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    loop {
                        // Looked up each round, so a folder chosen in the menu (or a new game build) takes effect.
                        let game_dir = handle.state::<Shared>().0.lock().unwrap().game_dir.clone();
                        let save_dir = save_dir(game_dir.as_deref());
                        let running = tauri::async_runtime::spawn_blocking({
                            let dir = save_dir.clone();
                            move || {
                                let saves = dir.as_deref().map(oj_savefile::list_slots).unwrap_or_default();
                                // If the process list can't be read (System::new fails), the game counts as not
                                // detected for this round; the saves are still reported.
                                let Ok(mut sys) = System::new() else { return (false, saves, None) };
                                sys.refresh_processes(ProcessesToUpdate::All, true);
                                let mut found = Vec::new();
                                for p in sys.processes().values() {
                                    let name = p.name().to_string_lossy();
                                    if !platform::is_longshot_program(&name) {
                                        continue;
                                    }
                                    let exe = p.exe();
                                    let game = exe.and_then(game_dir::beside);
                                    if let Some(exe) = exe {
                                        // (where it runs from is where to look next time, whatever the folders are called)
                                        seen::program(exe, game.as_deref());
                                    }
                                    if platform::is_game_process(&name, game.is_some()) {
                                        found.push(exe.map(|e| e.to_path_buf()));
                                    }
                                }
                                let running = !found.is_empty();
                                let game_dir = found
                                    .iter()
                                    .flatten()
                                    .find_map(|exe| game_dir::beside(exe))
                                    // (else a builder's program, which leads to its version's builds)
                                    .or_else(|| found.iter().flatten().find_map(|exe| game_dir::of_process(exe)))
                                    .map(|p| p.display().to_string());
                                (running, saves, game_dir)
                            }
                        })
                        .await;
                        let in_use = tauri::async_runtime::spawn_blocking({
                            let known = running.as_ref().ok().and_then(|r| r.2.clone()).or(game_dir);
                            move || find_game_dir(known.as_deref()).map(|p| p.display().to_string())
                        })
                        .await
                        .ok()
                        .flatten();
                        if let Ok((running, saves, game_dir)) = running {
                            let snap = {
                                let shared = handle.state::<Shared>();
                                let mut s = shared.0.lock().unwrap();
                                s.game_running = running;
                                s.saves = saves;
                                if game_dir.is_some() {
                                    s.game_dir = game_dir;
                                }
                                s.game_folder = in_use;
                                s.game_folder_chosen = game_dir_is_chosen();
                                s.save_dir = save_dir.as_ref().map(|p| p.display().to_string());
                                s.save_dir_chosen = save_dir_is_chosen();
                                s.update_mode();
                                s.clone()
                            };
                            emit(&handle, &snap);
                        }
                        tokio::time::sleep(POLL_EVERY).await;
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Ocarina Journal");
}
