//! A Nintendo Switch Pro Controller, which XInput doesn't see. Its input reports are read as they come over HID;
//! nothing is ever written to it, so it stays in whatever mode Windows or the game put it in.
//!
//! The layouts [V: SDL 3.2.0 `SDL_hidapi_switch.c` and dekuNukeM's `bluetooth_hid_notes.md`; report 0x30 with centred
//! sticks also read from a real Pro Controller over Bluetooth]:
//!
//! ```text
//! 0x3F (simple, sent on changes)  1: face buttons, L R ZL ZR   2: - + sticks Home Capture   3: D-pad as a hat
//!                                 4..12: left x, y, right x, y as u16, centre 0x8000, y down
//! 0x21 0x30 0x31 (full)           3: right side   4: shared   5: left side
//!                                 6..9 and 9..12: each stick as two 12-bit values, centre about 2048, y up
//! ```

#![cfg_attr(not(windows), allow(dead_code))]

use crate::controller::{button::*, Pad};

/// How far a stick travels from its centre in a full report, without the controller's own calibration (reading that
/// would mean writing to the controller).
const FULL_TRAVEL: f32 = 1400.0;

fn bits(byte: u8, map: &[(u8, u32)]) -> u32 {
    map.iter().filter(|(bit, _)| byte & bit != 0).fold(0, |all, (_, b)| all | b)
}

/// One input report as a reading, or None for any other report.
pub(crate) fn parse(r: &[u8]) -> Option<Pad> {
    if r.len() < 12 {
        return None;
    }
    // Face buttons go by where they are: Nintendo's B is at the bottom (XInput's A), its A on the right.
    let (buttons, left, right) = match r[0] {
        0x3f => {
            let face = bits(
                r[1],
                &[(1, SOUTH), (2, EAST), (4, WEST), (8, NORTH), (0x10, LB), (0x20, RB), (0x40, LT), (0x80, RT)],
            );
            let shared = bits(r[2], &[(1, VIEW), (2, START), (4, L3), (8, R3), (0x10, HOME), (0x20, CAPTURE)]);
            let hat = [UP, UP | RIGHT, RIGHT, DOWN | RIGHT, DOWN, DOWN | LEFT, LEFT, UP | LEFT];
            let pad = hat.get(usize::from(r[3])).copied().unwrap_or(0);
            let axis =
                |at: usize| ((f32::from(u16::from_le_bytes([r[at], r[at + 1]])) - 32768.0) / 24000.0).clamp(-1.0, 1.0);
            (face | shared | pad, (axis(4), -axis(6)), (axis(8), -axis(10)))
        }
        0x21 | 0x30 | 0x31 => {
            let side = bits(r[3], &[(1, WEST), (2, NORTH), (4, SOUTH), (8, EAST), (0x40, RB), (0x80, RT)]);
            let shared = bits(r[4], &[(1, VIEW), (2, START), (4, R3), (8, L3), (0x10, HOME), (0x20, CAPTURE)]);
            let other = bits(r[5], &[(1, DOWN), (2, UP), (4, RIGHT), (8, LEFT), (0x40, LB), (0x80, LT)]);
            let axis = |v: u16| ((f32::from(v) - 2048.0) / FULL_TRAVEL).clamp(-1.0, 1.0);
            let stick = |at: usize| {
                let x = u16::from(r[at]) | u16::from(r[at + 1] & 0x0f) << 8;
                let y = u16::from(r[at + 1] >> 4) | u16::from(r[at + 2]) << 4;
                (axis(x), axis(y))
            };
            (side | shared | other, stick(6), stick(9))
        }
        _ => return None,
    };
    let pull = |b: u32| if buttons & b != 0 { 1.0 } else { 0.0 };
    Some(Pad { buttons, left, right, triggers: (pull(LT), pull(RT)), nintendo: true })
}

/// The connected Pro Controllers, found again whenever they come back, and the names of other game controllers seen
/// (which the app can't read).
#[cfg(windows)]
#[derive(Default)]
pub(crate) struct Source {
    api: Option<hidapi::HidApi>,
    open: Vec<Open>,
    others: Vec<String>,
    looked: Option<std::time::Instant>,
}

#[cfg(windows)]
struct Open {
    path: std::ffi::CString,
    device: hidapi::HidDevice,
    last: Option<Pad>,
}

#[cfg(windows)]
impl Source {
    const NINTENDO: u16 = 0x057e;
    const PRO_CONTROLLER: u16 = 0x2009;

    fn find(&mut self) {
        if self.looked.is_some_and(|at| at.elapsed().as_secs() < 3) {
            return;
        }
        self.looked = Some(std::time::Instant::now());
        match &mut self.api {
            Some(api) => {
                let _ = api.refresh_devices();
            }
            None => self.api = hidapi::HidApi::new().ok(),
        }
        let Some(api) = &self.api else { return };
        let mut others = Vec::new();
        for d in api.device_list() {
            if d.vendor_id() == Self::NINTENDO && d.product_id() == Self::PRO_CONTROLLER {
                if !self.open.iter().any(|o| o.path.as_c_str() == d.path()) {
                    if let Ok(device) = d.open_device(api) {
                        self.open.push(Open { path: d.path().to_owned(), device, last: None });
                    }
                }
            // A joystick or gamepad. Those XInput already covers have "IG_" in their path.
            } else if d.usage_page() == 1
                && matches!(d.usage(), 4 | 5)
                && !d.path().to_string_lossy().to_ascii_uppercase().contains("IG_")
            {
                let name = d.product_string().map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Unnamed controller");
                if !others.iter().any(|n| n == name) {
                    others.push(name.to_string());
                }
            }
        }
        self.others = others;
    }

    /// The newest reading of each Pro Controller, in a steady order; None for one that hasn't sent anything yet.
    pub(crate) fn read(&mut self) -> Vec<Option<Pad>> {
        self.find();
        let mut report = [0u8; 400];
        self.open.retain_mut(|o| {
            // Take everything waiting; the bound keeps a fast controller from holding the loop here.
            for _ in 0..32 {
                match o.device.read_timeout(&mut report, 0) {
                    Ok(0) => break,
                    Ok(n) => o.last = parse(&report[..n]).or(o.last),
                    Err(_) => return false,
                }
            }
            true
        });
        self.open.iter().map(|o| o.last).collect()
    }

    pub(crate) fn others(&self) -> &[String] {
        &self.others
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_full_report() {
        // Centred sticks, as a real Pro Controller sent them; 0x80 in the shared byte is not a button.
        let mut r = [0x30, 0, 0x80, 0, 0x80, 0, 0x01, 0x18, 0x80, 0x01, 0x18, 0x80];
        let idle = parse(&r).unwrap();
        assert_eq!(idle.buttons, 0);
        assert!(idle.left.0.abs() < 0.01 && idle.left.1.abs() < 0.01 && idle.nintendo);
        (r[3], r[4], r[5]) = (0x08, 0x05, 0x82);
        assert_eq!(parse(&r).unwrap().buttons, EAST | VIEW | R3 | UP | LT);
        // Left stick all the way up.
        (r[7], r[8]) = (0x08, 0xe0);
        assert!(parse(&r).unwrap().left.1 > 0.9);
    }

    #[test]
    fn reads_a_simple_report() {
        let r = [0x3f, 0x82, 0x09, 4, 0, 0x80, 0, 0, 0, 0x80, 0, 0x80];
        let p = parse(&r).unwrap();
        assert_eq!(p.buttons, EAST | RT | VIEW | R3 | DOWN);
        // The left stick's y of 0 is all the way up.
        assert!(p.left.0.abs() < 0.01 && p.left.1 > 0.9 && p.right.1.abs() < 0.01);
    }

    #[test]
    fn ignores_other_reports() {
        assert_eq!(parse(&[0x81; 64]), None);
        assert_eq!(parse(&[0x30, 0, 0]), None);
    }
}
