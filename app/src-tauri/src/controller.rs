//! Controlling the app with a controller: a button combo that brings the window up over the game and puts it away
//! again (or, if the player prefers, hands control back to the game and leaves the window on screen), and the presses
//! that move around the app while it has control. The controller is only read (Windows XInput, or a Switch Pro
//! Controller's HID reports); the game still receives everything too, and nothing is sent to it.

#![cfg_attr(not(windows), allow(dead_code))]

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

/// Button bits. The low sixteen are as XInput numbers them, with the face buttons named by where they are; `HOME`,
/// `CAPTURE` and the triggers are the app's own.
pub(crate) mod button {
    pub const UP: u32 = 0x0001;
    pub const DOWN: u32 = 0x0002;
    pub const LEFT: u32 = 0x0004;
    pub const RIGHT: u32 = 0x0008;
    pub const START: u32 = 0x0010;
    pub const VIEW: u32 = 0x0020;
    pub const L3: u32 = 0x0040;
    pub const R3: u32 = 0x0080;
    pub const LB: u32 = 0x0100;
    pub const RB: u32 = 0x0200;
    pub const HOME: u32 = 0x0400;
    pub const CAPTURE: u32 = 0x0800;
    pub const SOUTH: u32 = 0x1000;
    pub const EAST: u32 = 0x2000;
    pub const WEST: u32 = 0x4000;
    pub const NORTH: u32 = 0x8000;
    pub const LT: u32 = 0x1_0000;
    pub const RT: u32 = 0x2_0000;
    pub const ALL: u32 = 0x3_ffff;
}

/// The combo until the player records their own: the button printed X and a left stick click. X is at the top of a
/// Nintendo controller and on the left of an Xbox one.
fn default_combo(nintendo: bool) -> u32 {
    button::L3 | if nintendo { button::NORTH } else { button::WEST }
}

/// Whether these buttons can open and close the app: two or more together, or Home or Capture alone, which games
/// don't play with. One ordinary button would fire all the time.
fn usable_combo(mask: u32) -> bool {
    mask & !button::ALL == 0 && (mask.count_ones() >= 2 || mask == button::HOME || mask == button::CAPTURE)
}

/// One reading of a controller. Sticks and triggers run from -1 (or 0) to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Pad {
    pub buttons: u32,
    pub left: (f32, f32),
    pub right: (f32, f32),
    pub triggers: (f32, f32),
    /// Nintendo's labels put A on the right and B at the bottom, the other way round from Xbox's.
    pub nintendo: bool,
}

impl Pad {
    /// Whether anything is being pressed or pushed.
    fn busy(&self) -> bool {
        let pushed = |s: (f32, f32)| s.0.abs() > MOVE_AT || s.1.abs() > MOVE_AT;
        self.buttons != 0 || pushed(self.left) || pushed(self.right)
    }
}

/// Records a new combo: everything held between the first press and letting go of it all.
#[derive(Debug, Default)]
pub(crate) struct Recorder {
    /// Set once nothing is held, so the press that asked for a recording is not part of it.
    armed: bool,
    held: u32,
}

impl Recorder {
    pub(crate) fn update(&mut self, buttons: u32) -> Option<u32> {
        if !self.armed {
            self.armed = buttons == 0;
            return None;
        }
        self.held |= buttons;
        (buttons == 0 && self.held != 0).then_some(self.held)
    }
}

/// What a reading asks the app to do.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Action {
    /// The combo: take control, or give it up. Handled here, never sent to the page.
    Toggle,
    /// The combo just brought the app up, so the page should show where the controller is.
    Take,
    /// The D-pad, or (`stick`) the left stick pushed one way.
    Move {
        dir: Dir,
        stick: bool,
    },
    /// The left stick as it is, for the pointer on maps. `y` is positive upwards.
    Stick {
        x: f32,
        y: f32,
    },
    Select,
    Back,
    /// The previous (-1) or next (1) tab, age or floor.
    Switch {
        step: i8,
    },
    /// The right stick and triggers, for maps. `zoom` is positive to come closer.
    Map {
        x: f32,
        y: f32,
        zoom: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// A held direction repeats: after this long, then this often.
const FIRST_REPEAT: Duration = Duration::from_millis(350);
const NEXT_REPEAT: Duration = Duration::from_millis(110);
/// How far a stick has to be pushed to count.
const MOVE_AT: f32 = 0.55;
const MAP_DEAD: f32 = 0.2;

/// Which way the D-pad or else the left stick points, and whether it was the stick.
fn direction(p: &Pad) -> Option<(Dir, bool)> {
    use button::*;
    for (bit, dir) in [(UP, Dir::Up), (DOWN, Dir::Down), (LEFT, Dir::Left), (RIGHT, Dir::Right)] {
        if p.buttons & bit != 0 {
            return Some((dir, false));
        }
    }
    let (x, y) = p.left;
    if x.abs().max(y.abs()) <= MOVE_AT {
        None
    } else if y.abs() >= x.abs() {
        Some((if y > 0.0 { Dir::Up } else { Dir::Down }, true))
    } else {
        Some((if x > 0.0 { Dir::Right } else { Dir::Left }, true))
    }
}

/// Turns readings into actions, remembering what was already held.
#[derive(Debug, Default)]
pub(crate) struct Tracker {
    held: u32,
    /// The combo fired and its buttons are not all up again: nothing else counts until they are.
    swallow: bool,
    moving: Option<((Dir, bool), Instant)>,
}

impl Tracker {
    /// `active` is whether the app is up to be controlled; otherwise only the combo is listened for.
    pub(crate) fn update(&mut self, p: Pad, combo: u32, active: bool, now: Instant) -> Vec<Action> {
        use button::*;
        let pressed = p.buttons & !self.held;
        self.held = p.buttons;
        if self.swallow {
            self.swallow = p.buttons & combo != 0;
            return vec![];
        }
        if p.buttons & combo == combo && pressed & combo != 0 {
            self.swallow = true;
            self.moving = None;
            return vec![Action::Toggle];
        }
        if !active {
            self.moving = None;
            return vec![];
        }
        let mut out = vec![];
        match (direction(&p), self.moving) {
            (None, _) => self.moving = None,
            (Some(d), Some((was, at))) if d == was => {
                if now >= at {
                    out.push(Action::Move { dir: d.0, stick: d.1 });
                    self.moving = Some((d, now + NEXT_REPEAT));
                }
            }
            (Some(d), _) => {
                out.push(Action::Move { dir: d.0, stick: d.1 });
                self.moving = Some((d, now + FIRST_REPEAT));
            }
        }
        for (bit, action) in [
            (if p.nintendo { EAST } else { SOUTH }, Action::Select),
            (if p.nintendo { SOUTH } else { EAST }, Action::Back),
            (LB, Action::Switch { step: -1 }),
            (RB, Action::Switch { step: 1 }),
        ] {
            if pressed & bit != 0 {
                out.push(action);
            }
        }
        let dead = |v: f32| if v.abs() < MAP_DEAD { 0.0 } else { v };
        // (a round dead zone, so the pointer can head off at any angle)
        if p.left.0.hypot(p.left.1) >= MAP_DEAD {
            out.push(Action::Stick { x: p.left.0, y: p.left.1 });
        }
        let (x, y, zoom) = (dead(p.right.0), dead(p.right.1), dead(p.triggers.1 - p.triggers.0));
        if x != 0.0 || y != 0.0 || zoom != 0.0 {
            out.push(Action::Map { x, y, zoom });
        }
        out
    }
}

/// How long a recording waits for buttons.
const RECORD_FOR: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
struct Config {
    enabled: bool,
    /// The player's own combo; 0 for the default.
    combo: u32,
    /// Whether giving up control leaves the window on screen over the game instead of minimising it.
    stay: bool,
    /// The controller to listen to (a [`Device`]'s id), or whichever is being used.
    choice: Option<String>,
    /// Since when a new combo has been recording.
    recording: Option<Instant>,
    /// The player's own "keep on top" setting, put back when the controller puts the window away.
    pinned: bool,
}

static CONFIG: Mutex<Config> =
    Mutex::new(Config { enabled: false, combo: 0, stay: false, choice: None, recording: None, pinned: false });

/// One controller found, for the settings page.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Device {
    /// "switch:N" or "xbox:N".
    id: String,
    name: String,
    /// "xbox" or "nintendo".
    kind: &'static str,
    /// Whether it has sent anything yet.
    ready: bool,
    held: u32,
}

/// What is connected and which one is in use.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct Status {
    devices: Vec<Device>,
    /// The id of the controller being listened to.
    active: Option<String>,
    /// Game controllers seen that the app can't read.
    others: Vec<String>,
}

static STATUS: Mutex<Status> = Mutex::new(Status { devices: Vec::new(), active: None, others: Vec::new() });

/// Which of the readings to listen to: the chosen controller if the player chose one, otherwise whichever is being
/// pressed (the first listed wins, which is a Pro Controller: a program that presents it as an Xbox controller too may
/// swap its buttons), staying with the last one while all are idle.
fn pick(found: &[(&str, Option<Pad>)], choice: Option<&str>, last: Option<&str>) -> Option<usize> {
    let ready = || (0..found.len()).filter(|i| found[*i].1.is_some());
    if let Some(choice) = choice {
        return ready().find(|i| found[*i].0 == choice);
    }
    ready()
        .find(|i| found[*i].1.is_some_and(|p| p.busy()))
        .or_else(|| ready().find(|i| Some(found[*i].0) == last))
        .or_else(|| ready().next())
}

/// What a recording ended with: the buttons held (none when nothing was pressed in time) and whether they will do.
#[derive(Debug, Clone, Copy, Serialize)]
struct Recorded {
    buttons: u32,
    ok: bool,
}

/// Whether the app has the controller, told to the page whenever it changes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct Control {
    controlling: bool,
    /// The window stays on screen when it doesn't.
    stay: bool,
    /// The controller in use has Nintendo's labels.
    nintendo: bool,
}

/// Remembers the player's "keep on top" choice.
pub(crate) fn note_pinned(on: bool) {
    CONFIG.lock().unwrap().pinned = on;
}

/// Switches controller support on or off with the player's choices. Returns whether this system supports it.
#[tauri::command]
pub(crate) fn set_controller(enabled: bool, combo: u32, stay: bool, choice: Option<String>) -> Result<bool, String> {
    if combo != 0 && !usable_combo(combo) {
        return Err("use two or more buttons, or Home or Capture alone".into());
    }
    let mut c = CONFIG.lock().unwrap();
    (c.enabled, c.combo, c.stay, c.choice) = (enabled && cfg!(windows), combo, stay, choice);
    Ok(cfg!(windows))
}

/// Starts or cancels recording a new combo; the result arrives as a `controller-recorded` event.
#[tauri::command]
pub(crate) fn record_combo(on: bool) {
    CONFIG.lock().unwrap().recording = on.then(Instant::now);
}

#[tauri::command]
pub(crate) fn controller_status() -> Status {
    STATUS.lock().unwrap().clone()
}

#[cfg(windows)]
mod xinput {
    use super::{button, Pad};
    use windows_sys::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};

    /// The reading of the controller in one of XInput's four places, if one is there.
    pub(super) fn read(user: u32) -> Option<Pad> {
        // SAFETY: XINPUT_STATE is plain numbers, so all zeroes is a valid value, and XInputGetState only writes into
        // the one it is given.
        let (code, state) = unsafe {
            let mut state: XINPUT_STATE = std::mem::zeroed();
            (XInputGetState(user, &mut state), state)
        };
        let g = state.Gamepad;
        let axis = |v: i16| (f32::from(v) / 32767.0).clamp(-1.0, 1.0);
        let triggers = (f32::from(g.bLeftTrigger) / 255.0, f32::from(g.bRightTrigger) / 255.0);
        let pulled = |v: f32, b: u32| if v > 0.5 { b } else { 0 };
        (code == 0).then(|| Pad {
            buttons: u32::from(g.wButtons) & !(button::HOME | button::CAPTURE)
                | pulled(triggers.0, button::LT)
                | pulled(triggers.1, button::RT),
            left: (axis(g.sThumbLX), axis(g.sThumbLY)),
            right: (axis(g.sThumbRX), axis(g.sThumbRY)),
            triggers,
            nintendo: false,
        })
    }
}

/// One controller as just read.
#[cfg(windows)]
struct Found {
    id: String,
    name: String,
    nintendo: bool,
    pad: Option<Pad>,
}

/// Reads every connected controller.
#[cfg(windows)]
#[derive(Default)]
struct Pads {
    switch: crate::switch_pad::Source,
    xbox: [Option<Pad>; 4],
    /// Not before this: asking after empty XInput places is comparatively slow.
    look_after: Option<Instant>,
}

#[cfg(windows)]
impl Pads {
    /// Every controller, Pro Controllers first.
    fn read(&mut self) -> Vec<Found> {
        let look = self.look_after.is_none_or(|at| Instant::now() >= at);
        if look {
            self.look_after = Some(Instant::now() + Duration::from_secs(1));
        }
        for (user, slot) in (0u32..).zip(&mut self.xbox) {
            if look || slot.is_some() {
                *slot = xinput::read(user);
            }
        }
        let switches = self.switch.read();
        let several = switches.len() > 1;
        let nintendo = switches.into_iter().enumerate().map(|(n, pad)| Found {
            id: format!("switch:{n}"),
            name: if several { format!("Switch Pro Controller {}", n + 1) } else { "Switch Pro Controller".into() },
            nintendo: true,
            pad,
        });
        let xbox = self.xbox.iter().enumerate().filter(|(_, p)| p.is_some()).map(|(n, pad)| Found {
            id: format!("xbox:{n}"),
            name: format!("Xbox-style controller {}", n + 1),
            nintendo: false,
            pad: *pad,
        });
        nintendo.chain(xbox).collect()
    }
}

/// The window of whatever the player was in before the app, to give the keyboard back to.
#[cfg(windows)]
mod focus {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
    };

    #[derive(Default)]
    pub(super) struct Other(Option<usize>);

    impl Other {
        pub(super) fn note(&mut self) {
            // SAFETY: both calls only look; GetWindowThreadProcessId writes the one number it is given.
            unsafe {
                let window = GetForegroundWindow();
                if window.is_null() {
                    return;
                }
                let mut process = 0;
                GetWindowThreadProcessId(window, &mut process);
                if process != std::process::id() {
                    self.0 = Some(window as usize);
                }
            }
        }

        /// Makes that window the one in front again, as clicking it would. Nothing else about it is touched.
        pub(super) fn give_back(&self) {
            let Some(window) = self.0.map(|w| w as HWND) else { return };
            // SAFETY: a handle that is no longer a window is refused by both calls.
            unsafe {
                if IsWindow(window) != 0 {
                    SetForegroundWindow(window);
                }
            }
        }
    }
}

/// Watches the controllers for as long as the app runs.
#[cfg(windows)]
pub(crate) fn watch(app: tauri::AppHandle) {
    use tauri::{Emitter, Manager};

    std::thread::spawn(move || {
        let mut pads = Pads::default();
        let mut tracker = Tracker::default();
        let mut recorder: Option<Recorder> = None;
        let mut other = focus::Other::default();
        let mut last: Option<String> = None;
        // True from the combo taking control until it gives it up, so the controller works even if Windows would not
        // hand the window the keyboard.
        let mut opened = false;
        // Control was given up with the window left on screen; the combo, or clicking the window, takes it back.
        let mut released = false;
        let mut was_focused = false;
        // The window is on top because the controller put it there.
        let mut raised = false;
        let mut told: Option<Control> = None;
        loop {
            let (enabled, own_combo, stay, choice, recording, pinned) = {
                let c = CONFIG.lock().unwrap();
                (c.enabled, c.combo, c.stay, c.choice.clone(), c.recording, c.pinned)
            };
            let window = app.get_webview_window("main");
            let (true, Some(window)) = (enabled, window.clone()) else {
                if let Some(window) = window.filter(|_| raised) {
                    let _ = window.set_always_on_top(pinned);
                }
                pads = Pads::default();
                tracker = Tracker::default();
                (recorder, told, opened, released, raised) = (None, None, false, false, false);
                *STATUS.lock().unwrap() = Status::default();
                std::thread::sleep(Duration::from_millis(500));
                continue;
            };
            other.note();
            let found = pads.read();
            let readings: Vec<_> = found.iter().map(|f| (f.id.as_str(), f.pad)).collect();
            let chosen = pick(&readings, choice.as_deref(), last.as_deref()).map(|i| &found[i]);
            let active_id = chosen.map(|f| f.id.clone());
            if active_id.is_some() && active_id != last {
                tracker = Tracker::default();
                last = active_id.clone();
            }
            *STATUS.lock().unwrap() = Status {
                devices: found
                    .iter()
                    .map(|f| Device {
                        id: f.id.clone(),
                        name: f.name.clone(),
                        kind: if f.nintendo { "nintendo" } else { "xbox" },
                        ready: f.pad.is_some(),
                        held: f.pad.map_or(0, |p| p.buttons),
                    })
                    .collect(),
                active: active_id,
                others: pads.switch.others().to_vec(),
            };
            let up = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
            let focused = window.is_focused().unwrap_or(false);
            // Clicking the window takes control back.
            released &= up && stay && !(focused && !was_focused);
            was_focused = focused;
            opened &= up;
            let active = up && !released && (opened || focused);
            let control = Control { controlling: active, stay, nintendo: chosen.is_some_and(|f| f.nintendo) };
            if told != Some(control) && window.emit("controller-state", control).is_ok() {
                told = Some(control);
            }
            let pad = chosen.and_then(|f| f.pad);
            if let Some(since) = recording {
                let done = recorder.get_or_insert_with(Recorder::default).update(pad.map_or(0, |p| p.buttons));
                if done.is_some() || since.elapsed() >= RECORD_FOR {
                    let buttons = done.unwrap_or(0);
                    CONFIG.lock().unwrap().recording = None;
                    let _ = window.emit("controller-recorded", Recorded { buttons, ok: usable_combo(buttons) });
                }
                // Nothing is acted on while recording.
                tracker = Tracker::default();
                std::thread::sleep(Duration::from_millis(16));
                continue;
            }
            recorder = None;
            let Some(pad) = pad else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            let combo = if own_combo == 0 { default_combo(pad.nintendo) } else { own_combo };
            for action in tracker.update(pad, combo, active, Instant::now()) {
                if action != Action::Toggle {
                    let _ = window.emit("controller", action);
                } else if !active {
                    (opened, released, raised) = (true, false, true);
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_always_on_top(true);
                    let _ = window.set_focus();
                    let _ = window.emit("controller", Action::Take);
                } else if stay {
                    (opened, released, raised) = (false, true, true);
                    let _ = window.set_always_on_top(true);
                    other.give_back();
                } else {
                    (opened, raised) = (false, false);
                    let _ = window.set_always_on_top(pinned);
                    let _ = window.minimize();
                }
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });
}

#[cfg(not(windows))]
pub(crate) fn watch(_app: tauri::AppHandle) {}

#[cfg(test)]
mod tests {
    use super::button::*;
    use super::*;

    fn pad(buttons: u32) -> Pad {
        Pad { buttons, ..Default::default() }
    }

    #[test]
    fn the_combo_toggles_once_and_its_buttons_do_nothing_else() {
        let (mut t, now) = (Tracker::default(), Instant::now());
        assert_eq!(t.update(pad(VIEW), VIEW | R3, false, now), vec![]);
        assert_eq!(t.update(pad(VIEW | R3), VIEW | R3, false, now), vec![Action::Toggle]);
        assert_eq!(t.update(pad(VIEW | R3 | SOUTH), VIEW | R3, true, now), vec![]);
        assert_eq!(t.update(pad(R3), VIEW | R3, true, now), vec![]);
        assert_eq!(t.update(pad(0), VIEW | R3, true, now), vec![]);
        assert_eq!(t.update(pad(VIEW | R3), VIEW | R3, true, now), vec![Action::Toggle]);
    }

    #[test]
    fn nothing_but_the_combo_counts_while_the_app_is_away() {
        let (mut t, now) = (Tracker::default(), Instant::now());
        let mut p = pad(SOUTH | DOWN);
        p.right = (1.0, 0.0);
        assert_eq!(t.update(p, VIEW | R3, false, now), vec![]);
    }

    #[test]
    fn a_held_direction_repeats_after_a_pause_and_a_button_counts_once() {
        let (mut t, start) = (Tracker::default(), Instant::now());
        let down = Action::Move { dir: Dir::Down, stick: false };
        assert_eq!(t.update(pad(DOWN | SOUTH), VIEW | R3, true, start), vec![down, Action::Select]);
        assert_eq!(t.update(pad(DOWN | SOUTH), VIEW | R3, true, start + Duration::from_millis(200)), vec![]);
        assert_eq!(t.update(pad(DOWN | SOUTH), VIEW | R3, true, start + FIRST_REPEAT), vec![down]);
        assert_eq!(t.update(pad(0), VIEW | R3, true, start + FIRST_REPEAT), vec![]);
    }

    #[test]
    fn sticks_have_a_dead_zone_and_the_triggers_zoom() {
        let (mut t, now) = (Tracker::default(), Instant::now());
        let mut p = Pad { right: (0.1, -0.1), left: (0.3, 0.0), ..Default::default() };
        // Half way: the pointer on a map moves, but nothing jumps.
        assert_eq!(t.update(p, VIEW | R3, true, now), vec![Action::Stick { x: 0.3, y: 0.0 }]);
        (p.left, p.triggers) = ((0.0, -1.0), (0.0, 1.0));
        assert_eq!(
            t.update(p, VIEW | R3, true, now),
            vec![
                Action::Move { dir: Dir::Down, stick: true },
                Action::Stick { x: 0.0, y: -1.0 },
                Action::Map { x: 0.0, y: 0.0, zoom: 1.0 }
            ]
        );
    }

    #[test]
    fn the_chosen_controller_is_the_only_one_heard() {
        let (idle, pressing) = (Some(pad(0)), Some(pad(SOUTH)));
        let found = [("switch:0", idle), ("xbox:0", pressing), ("xbox:1", None)];
        assert_eq!(pick(&found, None, None), Some(1));
        assert_eq!(pick(&found, Some("switch:0"), None), Some(0));
        assert_eq!(pick(&found, Some("xbox:1"), None), None);
        assert_eq!(pick(&found, Some("xbox:3"), Some("switch:0")), None);
        // All idle: stay with the last one; with both pressing, the Pro Controller goes first.
        assert_eq!(pick(&[("switch:0", idle), ("xbox:0", idle)], None, Some("xbox:0")), Some(1));
        assert_eq!(pick(&[("switch:0", pressing), ("xbox:0", pressing)], None, Some("xbox:0")), Some(0));
    }

    #[test]
    fn the_default_combo_is_the_button_printed_x_and_a_left_stick_click() {
        assert_eq!(default_combo(true), NORTH | L3);
        assert_eq!(default_combo(false), WEST | L3);
        assert!(usable_combo(default_combo(true)) && usable_combo(default_combo(false)));
    }

    #[test]
    fn a_nintendo_controller_goes_by_its_own_labels() {
        let (mut t, now) = (Tracker::default(), Instant::now());
        let on_the_right = Pad { buttons: EAST, nintendo: true, ..Default::default() };
        assert_eq!(t.update(on_the_right, VIEW | R3, true, now), vec![Action::Select]);
    }

    #[test]
    fn records_everything_held_until_it_is_all_let_go() {
        let mut r = Recorder::default();
        // The press that asked for the recording doesn't count.
        for held in [SOUTH, 0, VIEW, VIEW | LT, LT] {
            assert_eq!(r.update(held), None);
        }
        assert_eq!(r.update(0), Some(VIEW | LT));
    }

    #[test]
    fn one_ordinary_button_is_not_a_combo() {
        assert!(usable_combo(VIEW | R3) && usable_combo(HOME) && usable_combo(CAPTURE) && usable_combo(LB | RB | LT));
        assert!(!usable_combo(0) && !usable_combo(SOUTH) && !usable_combo(VIEW | 0x10_0000));
    }
}
