//! Formatting helpers, same wording as the web console.

use savesync_core::model::{SnapshotKind, SyncMode};
use savesync_core::sync::SourceState;

pub fn time_ago(ms: Option<i64>, now: i64) -> String {
    let Some(ms) = ms.filter(|m| *m > 0) else { return "never".into() };
    let s = (now - ms) / 1000;
    let a = s.abs();
    let (n, unit) = match a {
        0..=44 => return "just now".into(),
        45..=3599 => ((a + 30) / 60, "minute"),
        3600..=86_399 => ((a + 1800) / 3600, "hour"),
        86_400..=2_591_999 => ((a + 43_200) / 86_400, "day"),
        2_592_000..=31_535_999 => (a / 2_592_000, "month"),
        _ => (a / 31_536_000, "year"),
    };
    let n = n.max(1);
    let plural = if n == 1 { "" } else { "s" };
    if s >= 0 { format!("{n} {unit}{plural} ago") } else { format!("in {n} {unit}{plural}") }
}

pub fn date_time(ms: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|d| d.format("%-d %b %Y, %H:%M").to_string())
        .unwrap_or_default()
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
    if v < 10.0 { format!("{v:.1} {}", units[i]) } else { format!("{} {}", v.round(), units[i]) }
}

pub fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

pub fn kind_label(k: SnapshotKind) -> &'static str {
    match k {
        SnapshotKind::Auto => "Auto",
        SnapshotKind::Manual => "Manual",
        SnapshotKind::Restore => "Restored",
        SnapshotKind::Conflict => "Conflict copy",
        SnapshotKind::Import => "Imported",
    }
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

pub fn state_label(s: SourceState) -> &'static str {
    match s {
        SourceState::Synced => "Up to date",
        SourceState::Uploaded => "Uploaded",
        SourceState::Downloaded => "Downloaded",
        SourceState::Conflict => "Conflict resolved",
        SourceState::Behind => "Newer save available",
        SourceState::Empty => "No save yet",
        SourceState::Off => "Off",
        SourceState::Paused => "Paused",
        SourceState::Error => "Error",
    }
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
