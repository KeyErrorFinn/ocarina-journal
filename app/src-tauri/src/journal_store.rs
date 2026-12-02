//! The journal and finished days, kept on disk.

use crate::storage::{data_dir, write_atomic};
use oj_journal::{Journal, Snapshot, Totals};
use serde::{Deserialize, Serialize};

/// A finished journal day. The day runs from 05:00 to 04:59, like the original app's.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct DaySummary {
    pub(crate) date: String,
    pub(crate) start_ms: u64,
    pub(crate) totals: Totals,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct JournalFile {
    pub(crate) day_start_ms: u64,
    pub(crate) snapshot: Snapshot,
}

pub(crate) const MAX_DAYS: usize = 120;

/// Start of the journal day containing `now_ms`, in local time.
pub(crate) fn day_start_ms(now_ms: u64) -> u64 {
    day_start_in(now_ms, jiff::tz::TimeZone::system())
}

pub(crate) fn day_start_in(now_ms: u64, zone: jiff::tz::TimeZone) -> u64 {
    let Some(now) = i64::try_from(now_ms).ok().and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok()) else {
        return now_ms;
    };
    let now = now.to_zoned_datetime(zone.clone());
    let date = if now.hour() < 5 { now.date().yesterday().ok() } else { Some(now.date()) };
    date.and_then(|d| zone.to_ambiguous_zoned_datetime(d.at(5, 0, 0, 0)).compatible().ok())
        .and_then(|start| u64::try_from(start.timestamp().as_millisecond()).ok())
        .unwrap_or(now_ms)
}

pub(crate) fn date_of(ms: u64) -> String {
    i64::try_from(ms)
        .ok()
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok())
        .map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub(crate) fn load_history() -> Vec<DaySummary> {
    data_dir()
        .and_then(|d| std::fs::read(d.join("history.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub(crate) fn save_history(h: &[DaySummary]) {
    if let (Some(d), Ok(b)) = (data_dir(), serde_json::to_vec(h)) {
        write_atomic(&d.join("history.json"), &b);
    }
}

pub(crate) fn save_journal(day_start_ms: u64, snapshot: &Snapshot) {
    if let Some(d) = data_dir() {
        if let Ok(b) = serde_json::to_vec(&JournalFile { day_start_ms, snapshot: snapshot.clone() }) {
            write_atomic(&d.join("journal.json"), &b);
        }
    }
}

/// Resumes today's journal from disk, or archives an older one into the history.
pub(crate) fn load_journal(now_ms: u64, history: &mut Vec<DaySummary>) -> (Journal, u64) {
    let today = day_start_ms(now_ms);
    let saved: Option<JournalFile> = data_dir()
        .and_then(|d| std::fs::read(d.join("journal.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok());
    match saved {
        Some(f) if f.day_start_ms == today => (Journal::from_snapshot(f.snapshot), today),
        Some(f) => {
            archive(history, f.day_start_ms, &f.snapshot.totals);
            (Journal::new(), today)
        }
        None => (Journal::new(), today),
    }
}

pub(crate) fn archive(history: &mut Vec<DaySummary>, start_ms: u64, totals: &Totals) {
    if totals.play_secs < 1.0 {
        return;
    }
    history.retain(|d| d.start_ms != start_ms);
    history.insert(0, DaySummary { date: date_of(start_ms), start_ms, totals: totals.clone() });
    history.truncate(MAX_DAYS);
    save_history(history);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_days_follow_local_calendar_across_daylight_saving() {
        let zone = jiff::tz::TimeZone::get("Europe/London").unwrap();
        for (month, day, hours) in [(3, 29, 23), (10, 25, 25)] {
            let date = jiff::civil::date(2026, month, day);
            let before = zone.to_ambiguous_zoned_datetime(date.at(4, 59, 0, 0)).compatible().unwrap();
            let after = zone.to_ambiguous_zoned_datetime(date.at(5, 0, 0, 0)).compatible().unwrap();
            let previous = day_start_in(before.timestamp().as_millisecond() as u64, zone.clone());
            let current = day_start_in(after.timestamp().as_millisecond() as u64, zone.clone());
            assert_eq!(current, after.timestamp().as_millisecond() as u64);
            assert_eq!(current - previous, hours * 60 * 60 * 1_000);
        }
    }
}
