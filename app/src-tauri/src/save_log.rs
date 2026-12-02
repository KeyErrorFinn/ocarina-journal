//! The log of what each game save changed.

use crate::storage::{load_json, store_json};
use serde::{Deserialize, Serialize};
use std::time::UNIX_EPOCH;

/// One save the game wrote, and what it changed since the slot's previous save: found chests, Gold Skulltulas and so
/// on, rupees, and where Link saved. Made by comparing the saves themselves, so it needs neither the bridge nor the app
/// to be open while playing (the app compares when it next reads the saves).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SaveEvent {
    pub(crate) wall_ms: u64,
    pub(crate) slot: String,
    /// The game's map name where Link saved (`KokiriForest_Child`), and its place name.
    pub(crate) map: Option<String>,
    pub(crate) place: Option<String>,
    pub(crate) age: Option<String>,
    /// Category id -> how many more the slot has (only increases).
    pub(crate) gains: std::collections::BTreeMap<String, u32>,
    pub(crate) rupees: i64,
}

/// What the app last saw of each slot.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct SeenSlot {
    pub(crate) modified_ms: u64,
    pub(crate) have: std::collections::BTreeMap<String, u32>,
    pub(crate) rupees: i64,
    pub(crate) place: Option<String>,
}

pub(crate) const MAX_SAVE_EVENTS: usize = 2000;

/// Compares every slot in `report` with what was seen before and logs each slot that changed. Returns the whole log
/// when something was added. The first look at a slot only records it.
pub(crate) fn note_saves(save_dir: &std::path::Path, report: &serde_json::Value) -> Option<Vec<SaveEvent>> {
    let mut seen: std::collections::BTreeMap<String, SeenSlot> = load_json("saves_seen.json");
    let mut added = vec![];
    for s in report["slots"].as_array()? {
        let Some(slot) = s["slot"].as_str() else { continue };
        let modified_ms = std::fs::metadata(save_dir.join(slot).join("progress.sav"))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as u64);
        let have: std::collections::BTreeMap<String, u32> = s["totals"]
            .as_object()
            .map(|t| t.iter().filter_map(|(k, v)| Some((k.clone(), v.get(0)?.as_u64()? as u32))).collect())
            .unwrap_or_default();
        let now = SeenSlot {
            modified_ms,
            have,
            rupees: s["rupees"].as_i64().unwrap_or(0),
            place: s["place"]["name"].as_str().map(String::from),
        };
        match seen.get(slot) {
            Some(before) if before.modified_ms < now.modified_ms => {
                let gains: std::collections::BTreeMap<String, u32> = now
                    .have
                    .iter()
                    .filter_map(|(k, v)| {
                        v.checked_sub(*before.have.get(k).unwrap_or(&0)).filter(|d| *d > 0).map(|d| (k.clone(), d))
                    })
                    .collect();
                let rupees = now.rupees - before.rupees;
                // The game rewrites untouched slots now and then; only real changes go in the log.
                if !gains.is_empty() || rupees != 0 || now.place != before.place {
                    added.push(SaveEvent {
                        wall_ms: now.modified_ms,
                        slot: slot.into(),
                        map: s["place"]["area"].as_str().filter(|m| !m.is_empty()).map(String::from),
                        place: now.place.clone(),
                        age: s["age"].as_str().map(String::from),
                        gains,
                        rupees,
                    });
                }
                seen.insert(slot.into(), now);
            }
            Some(_) => {}
            None => {
                seen.insert(slot.into(), now);
            }
        }
    }
    store_json("saves_seen.json", &seen);
    if added.is_empty() {
        return None;
    }
    let mut log: Vec<SaveEvent> = load_json("save_log.json");
    log.extend(added);
    log.sort_by_key(|a| std::cmp::Reverse(a.wall_ms));
    log.truncate(MAX_SAVE_EVENTS);
    store_json("save_log.json", &log);
    Some(log)
}
