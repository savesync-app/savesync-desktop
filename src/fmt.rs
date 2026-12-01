//! Formatting helpers, same wording as the web console, in the app's language.

use crate::i18n::{t, tf, tn};
use savesync_core::model::{SnapshotKind, SyncMode};
use savesync_core::sync::SourceState;

pub fn time_ago(ms: Option<i64>, now: i64) -> String {
    let Some(ms) = ms.filter(|m| *m > 0) else { return t("never") };
    let s = (now - ms) / 1000;
    let a = s.abs();
    let (n, unit) = match a {
        0..=44 => return t("just now"),
        45..=3599 => ((a + 30) / 60, 0),
        3600..=86_399 => ((a + 1800) / 3600, 1),
        86_400..=2_591_999 => ((a + 43_200) / 86_400, 2),
        2_592_000..=31_535_999 => (a / 2_592_000, 3),
        _ => (a / 31_536_000, 4),
    };
    let n = n.max(1) as u64;
    match (s >= 0, unit) {
        (true, 0) => tn(n, "{n} minute ago", "{n} minutes ago"),
        (true, 1) => tn(n, "{n} hour ago", "{n} hours ago"),
        (true, 2) => tn(n, "{n} day ago", "{n} days ago"),
        (true, 3) => tn(n, "{n} month ago", "{n} months ago"),
        (true, _) => tn(n, "{n} year ago", "{n} years ago"),
        (false, 0) => tn(n, "in {n} minute", "in {n} minutes"),
        (false, 1) => tn(n, "in {n} hour", "in {n} hours"),
        (false, 2) => tn(n, "in {n} day", "in {n} days"),
        (false, 3) => tn(n, "in {n} month", "in {n} months"),
        (false, _) => tn(n, "in {n} year", "in {n} years"),
    }
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn date_time(ms: i64) -> String {
    use chrono::{Datelike, TimeZone};
    let Some(d) = chrono::Local.timestamp_millis_opt(ms).single() else { return String::new() };
    let month = t(MONTHS[d.month0() as usize]);
    tf(
        "{day} {month} {year}, {time}",
        &[("day", &d.day().to_string()), ("month", &month), ("year", &d.year().to_string()), ("time", &d.format("%H:%M").to_string())],
    )
}

pub fn bytes(n: u64) -> String {
    if n < 1024 {
        return format!("{n} B");
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut v = n as f64 / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if v < 10.0 {
        let v = format!("{v:.1}");
        // Every language but English writes a decimal comma.
        let v = if crate::i18n::current() == savesync_core::i18n::Lang::En { v } else { v.replace('.', ",") };
        format!("{v} {}", units[i])
    } else {
        format!("{} {}", v.round(), units[i])
    }
}

pub fn kind_label(k: SnapshotKind) -> String {
    t(match k {
        SnapshotKind::Auto => "Auto",
        SnapshotKind::Manual => "Manual",
        SnapshotKind::Restore => "Restored",
        SnapshotKind::Conflict => "Conflict copy",
        SnapshotKind::Import => "Imported",
    })
}

pub fn mode_value(m: SyncMode) -> &'static str {
    match m {
        SyncMode::Sync => "sync",
        SyncMode::Backup => "backup",
        SyncMode::Off => "off",
    }
}

pub fn mode_from(v: &str) -> SyncMode {
    match v {
        "backup" => SyncMode::Backup,
        "off" => SyncMode::Off,
        _ => SyncMode::Sync,
    }
}

pub fn state_label(s: SourceState) -> String {
    t(match s {
        SourceState::Synced => "Up to date",
        SourceState::Uploaded => "Uploaded",
        SourceState::Downloaded => "Downloaded",
        SourceState::Conflict => "Conflict resolved",
        SourceState::Behind => "Newer save available",
        SourceState::Empty => "No save yet",
        SourceState::Off => "Off",
        SourceState::Paused => "Paused",
        SourceState::Error => "Error",
    })
}

pub fn platform_label(p: &str) -> &str {
    match p {
        "windows" => "Windows",
        "linux" => "Linux",
        "steamdeck" => "Steam Deck",
        "macos" => "macOS",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_times() {
        let now = 10_000_000_000;
        assert_eq!(time_ago(Some(now - 10_000), now), "just now");
        assert_eq!(time_ago(Some(now - 60_000), now), "1 minute ago");
        assert_eq!(time_ago(Some(now - 3 * 3_600_000), now), "3 hours ago");
        assert_eq!(time_ago(None, now), "never");
        assert_eq!(bytes(1536), "1.5 KB");
    }
}
