//! Demo data for headless previews (`--snap out.png --scene <name>`); never used in the real app.

use crate::{Detail, Page, Prefs, State};
use savesync_core::model::*;
use savesync_core::sync::{EngineStatus, Phase, SourceState, SourceStatus, SyncReport};

pub const SCENES: &[(&str, fn(&mut State))] = &[
    ("connect", |s| {
        s.booted = true;
        // Not this machine's host name in a screenshot.
        s.device_name = rune::TextEdit::new("Gaming PC");
    }),
    ("library", |s| fill(s, Page::Library)),
    ("game", |s| {
        fill(s, Page::Library);
        let g = s.games[1].clone();
        s.page = Page::Game(g.id.clone());
        s.detail = Some(Detail { snapshots: snapshots(&g.id), game: g, expanded: None, files: None });
    }),
    ("device", |s| fill(s, Page::Device)),
    ("launchers", |s| {
        fill(s, Page::Launchers);
        s.apps = Some(apps());
    }),
    ("settings", |s| {
        fill(s, Page::Settings);
        s.status.device_name = "Steam Deck".into();
        s.device_name = rune::TextEdit::new("Steam Deck");
        s.decky = Some(crate::decky::Decky {
            plugins: "/home/deck/homebrew/plugins".into(),
            installed: Some("0.1.0".into()),
            latest: Some(crate::decky::Release { version: "0.2.0".into(), url: String::new(), sha256: String::new() }),
            ..Default::default()
        });
    }),
    // Game Mode before the Decky plugin is installed, with an error from a closed password window.
    ("game-mode", |s| {
        fill(s, Page::Settings);
        s.decky = Some(crate::decky::Decky {
            plugins: "/home/deck/homebrew/plugins".into(),
            error: Some("Not installed: the password window was closed.".into()),
            ..Default::default()
        });
    }),
    ("activity", |s| {
        fill(s, Page::Activity);
        s.activity = activity();
    }),
    ("confirm", |s| {
        fill(s, Page::Library);
        s.confirm = Some(crate::Confirm {
            title: "Restore this checkpoint?".into(),
            message: "The save from 30 Nov 2026, 21:14 becomes the current one and your devices download it on their next sync. Nothing is lost.".into(),
            confirm: "Restore".into(),
            danger: false,
            action: crate::ConfirmAction::Restore(String::new(), String::new()),
        });
    }),
];

const H: i64 = 3_600_000;

/// Development only: `SAVESYNC_DEMO_COVERS=<dir>` loads `<dir>/<game id>.img` as covers in the
/// demo scenes, so `--snap` previews show real artwork. Returns true when it loaded any.
pub fn load_demo_covers(s: &mut State) -> bool {
    let Some(dir) = std::env::var_os("SAVESYNC_DEMO_COVERS") else { return false };
    if !s.covers.is_empty() || s.games.is_empty() {
        return false;
    }
    let Some(cache) = &s.images else { return false };
    let dir = std::path::PathBuf::from(dir);
    for g in &s.games {
        if let Ok(bytes) = std::fs::read(dir.join(format!("{}.img", g.id))) {
            let img = cache.load(bytes);
            let _ = img.wait();
            s.covers.insert(g.id.clone(), img);
        }
    }
    !s.covers.is_empty()
}

fn src(device: &str, platform: &str, kind: &str, label: &str, root: &str, mode: SyncMode, ago: i64, now: i64) -> SourceInfo {
    SourceInfo {
        device_id: device.into(),
        device_name: match device {
            "pc" => "Gaming PC".into(),
            "deck" => "Steam Deck".into(),
            _ => "ThinkPad".into(),
        },
        platform: platform.into(),
        local_id: format!("{device}-{kind}-{label}"),
        kind: kind.into(),
        label: label.into(),
        root: root.into(),
        mode,
        last_seen: now - ago,
    }
}

fn game(id: &str, title: &str, system: &str, size: u64, ago: i64, snaps: u32, sources: Vec<SourceInfo>, now: i64) -> Game {
    Game {
        id: id.into(),
        title: title.into(),
        system: system.into(),
        keys: vec![],
        steam_appid: None,
        head: Some(format!("{id}-head")),
        head_size: size,
        head_files: 3,
        created_at: now - 40 * 24 * H,
        updated_at: now - ago,
        snapshot_count: snaps,
        cover: None,
        retention: None,
        sources,
        last_device: Some("Steam Deck".into()),
    }
}

fn fill(s: &mut State, page: Page) {
    let now = savesync_core::now_ms();
    s.now = now;
    s.booted = true;
    s.games_loaded = true;
    s.page = page;
    let eden = "~/.local/share/eden/nand/user/save/0000000000000000/8F1C…/0100F2C0115B6000";
    let lichii = "/home/deck/.local/share/lichii/nand/user/save/0000000000000000/A93B…/0100F2C0115B6000";
    s.games = vec![
        game("hades", "Hades", "pc", 184_320, H / 6, 9, vec![
            src("pc", "windows", "steam-cloud", "Steam Cloud", "C:/Program Files (x86)/Steam/userdata/1122/1145360/remote", SyncMode::Backup, H / 6, now),
            src("deck", "steamdeck", "steam", "Steam (Proton)", "/home/deck/.local/share/Steam/steamapps/common/Hades", SyncMode::Sync, H, now),
        ], now),
        game("totk", "The Legend of Zelda: Tears of the Kingdom", "switch", 2_457_600, 2 * H, 14, vec![
            src("pc", "windows", "eden", "Eden", eden, SyncMode::Sync, 2 * H, now),
            src("deck", "steamdeck", "lichii", "Lichii", lichii, SyncMode::Sync, 3 * H, now),
        ], now),
        game("mm", "The Legend of Zelda: Majora's Mask", "n64", 131_072, 26 * H, 5, vec![
            src("pc", "windows", "recomp", "Zelda 64: Recompiled", "C:/Users/felix/AppData/Local/Zelda64Recompiled/saves", SyncMode::Sync, 26 * H, now),
            src("deck", "steamdeck", "retroarch", "RetroArch · Mupen64Plus-Next", "/home/deck/.config/retroarch/saves/Mupen64Plus-Next", SyncMode::Sync, 30 * H, now),
        ], now),
        game("stardew", "Stardew Valley", "pc", 1_048_576, 3 * 24 * H, 7, vec![
            src("pc", "windows", "pc", "Hydra", "C:/Users/felix/AppData/Roaming/StardewValley/Saves", SyncMode::Sync, 3 * 24 * H, now),
        ], now),
        game("odyssey", "Super Mario Odyssey", "switch", 655_360, 5 * 24 * H, 4, vec![src("pc", "windows", "eden", "Eden", eden, SyncMode::Sync, 5 * 24 * H, now)], now),
        game("unleashed", "Sonic Unleashed", "x360", 9_000, 6 * 24 * H, 3, vec![src("pc", "windows", "recomp", "Unleashed Recompiled", "C:/Users/felix/AppData/Roaming/UnleashedRecomp/save", SyncMode::Sync, 6 * 24 * H, now)], now),
        game("celeste", "Celeste", "pc", 24_576, 9 * 24 * H, 3, vec![src("deck", "steamdeck", "steam-cloud", "Steam Cloud", "/home/deck/.local/share/Steam/userdata/1122/504230/remote", SyncMode::Backup, 9 * 24 * H, now)], now),
        game("smw", "Super Mario World", "snes", 2_048, 12 * 24 * H, 2, vec![src("deck", "steamdeck", "retroarch", "RetroArch · Snes9x", "/home/deck/.config/retroarch/saves/Snes9x", SyncMode::Sync, 12 * 24 * H, now)], now),
        game("balatro", "Balatro", "pc", 61_440, 15 * 24 * H, 6, vec![src("pc", "windows", "pc", "AnkerGames", "C:/Users/felix/AppData/Roaming/Balatro", SyncMode::Sync, 15 * 24 * H, now)], now),
        game("eldenring", "ELDEN RING", "pc", 28_311_552, 20 * 24 * H, 8, vec![src("pc", "windows", "steam", "Steam", "C:/Users/felix/AppData/Roaming/EldenRing", SyncMode::Backup, 20 * 24 * H, now)], now),
    ];
    let status = |id: &str, title: &str, system: &str, label: &str, root: &str, state: SourceState, mode: SyncMode, msg: Option<&str>, ago: i64| SourceStatus {
        id: format!("src-{id}-{label}"),
        game_id: Some(id.into()),
        title: title.into(),
        system: system.into(),
        // The kinds the adapters give, so the Launchers page counts them.
        kind: match label {
            "Steam Cloud" => "steam-cloud".into(),
            l if l.ends_with("Recompiled") => "recomp".into(),
            l => l.to_lowercase(),
        },
        label: label.into(),
        root: root.into(),
        mode,
        default_mode: mode,
        state,
        message: msg.map(String::from),
        last_sync: Some(now - ago),
        files: 3,
        size: 120_000,
        potential: false,
    };
    s.status = EngineStatus {
        phase: Phase::Idle,
        paired: true,
        paused: false,
        server_url: Some("http://nas.local:7283".into()),
        server_name: Some("Home NAS".into()),
        device_name: "Gaming PC".into(),
        last_run: Some(now - 2 * 60_000),
        last_error: None,
        progress: None,
        watching: 23,
        sources: vec![
            status("hades", "Hades", "pc", "Steam Cloud", "C:/Program Files (x86)/Steam/userdata/1122/1145360/remote", SourceState::Synced, SyncMode::Backup, None, H / 6),
            status("totk", "The Legend of Zelda: Tears of the Kingdom", "switch", "Eden", eden, SourceState::Downloaded, SyncMode::Sync, None, 2 * H),
            status("odyssey", "Super Mario Odyssey", "switch", "Eden", eden, SourceState::Synced, SyncMode::Sync, None, 5 * 24 * H),
            status("mm", "The Legend of Zelda: Majora's Mask", "n64", "Zelda 64: Recompiled", "C:/Users/felix/AppData/Local/Zelda64Recompiled/saves", SourceState::Conflict, SyncMode::Sync,
                Some("Both sides changed; this device had the newer save. The other one is kept in the history."), 26 * H),
            status("stardew", "Stardew Valley", "pc", "Hydra", "C:/Users/felix/AppData/Roaming/StardewValley/Saves", SourceState::Synced, SyncMode::Sync, None, 3 * 24 * H),
            status("unleashed", "Sonic Unleashed", "x360", "Unleashed Recompiled", "C:/Users/felix/AppData/Roaming/UnleashedRecomp/save", SourceState::Synced, SyncMode::Sync, None, 6 * 24 * H),
            status("balatro", "Balatro", "pc", "AnkerGames", "C:/Users/felix/AppData/Roaming/Balatro", SourceState::Uploaded, SyncMode::Sync, None, 15 * 24 * H),
            status("eldenring", "ELDEN RING", "pc", "Steam", "C:/Users/felix/AppData/Roaming/EldenRing", SourceState::Behind, SyncMode::Backup,
                Some("A newer save from another device is available (backup mode)."), 20 * 24 * H),
        ],
        report: Some(SyncReport::default()),
    };
    s.prefs = Some(Prefs {
        device_name: "Gaming PC".into(),
        interval_minutes: 15,
        watch: true,
        paused: false,
        autostart: true,
        custom: vec![],
        library_dirs: [("hydra".to_string(), vec!["D:/Games/Hydra".into()])].into_iter().collect(),
        language: None,
        tray_icon: None,
    });
}

fn snapshots(game: &str) -> Vec<Snapshot> {
    let now = savesync_core::now_ms();
    let mk = |i: usize, ago: i64, dev: &str, label: &str, kind: SnapshotKind, pinned: bool, note: Option<&str>| Snapshot {
        id: format!("{game}-{i}"),
        game_id: game.into(),
        parent: None,
        created_at: now - ago,
        device_id: None,
        device_name: Some(dev.into()),
        source_kind: None,
        source_label: Some(label.into()),
        kind,
        label: note.map(String::from),
        pinned,
        file_count: 3,
        total_size: 2_457_600 - i as u64 * 12_000,
        digest: String::new(),
        is_head: i == 0,
    };
    vec![
        mk(0, 2 * H, "Steam Deck", "Lichii", SnapshotKind::Auto, false, None),
        mk(1, 5 * H, "Gaming PC", "Eden", SnapshotKind::Auto, false, None),
        mk(2, 9 * H, "Steam Deck", "Lichii", SnapshotKind::Conflict, false, Some("Conflict: older save from Steam Deck (kept for safety)")),
        mk(3, 26 * H, "Gaming PC", "Eden", SnapshotKind::Auto, true, Some("Before the final boss")),
        mk(4, 3 * 24 * H, "Gaming PC", "Eden", SnapshotKind::Auto, false, None),
    ]
}

fn activity() -> Vec<Activity> {
    let now = savesync_core::now_ms();
    let a = |id: i64, ago: i64, kind: &str, title: &str, msg: &str| Activity {
        id,
        at: now - ago,
        kind: kind.into(),
        game_id: Some("totk".into()),
        game_title: Some(title.into()),
        device_name: None,
        message: msg.into(),
    };
    vec![
        a(6, 2 * H, "upload", "The Legend of Zelda: Tears of the Kingdom", "New checkpoint from Steam Deck (Lichii)"),
        a(5, 2 * H + 60_000, "download", "The Legend of Zelda: Tears of the Kingdom", "Gaming PC downloaded the latest save (Eden)"),
        a(4, 9 * H, "conflict", "The Legend of Zelda: Tears of the Kingdom", "Conflict on Steam Deck (Lichii) resolved, nothing lost"),
        a(3, 26 * H, "restore", "The Legend of Zelda: Majora's Mask", "Restored checkpoint from 28 Nov 2026, 19:02"),
        a(2, 3 * 24 * H, "upload", "Stardew Valley", "New checkpoint from Gaming PC (Hydra)"),
        a(1, 5 * 24 * H, "new", "Super Mario Odyssey", "Found Super Mario Odyssey (Eden)"),
    ]
}

/// The Launchers page of a Windows gaming PC: some found, one folder set by hand, one wrong
/// folder, one turned off.
fn apps() -> Vec<savesync_core::adapters::apps::App> {
    let mut list = savesync_core::adapters::apps::catalog();
    list.retain(|a| !matches!(a.id.as_str(), "heroic" | "lutris" | "bottles" | "wine"));
    for a in &mut list {
        let found: &[&str] = match a.id.as_str() {
            "steam" => &["C:/Program Files (x86)/Steam"],
            "hydra" => &["C:/Users/felix/Downloads"],
            "ankergames" => &["D:/AnkerGames"],
            "retroarch" => &["C:/RetroArch-Win64/saves"],
            "eden" => &["C:/Users/felix/AppData/Roaming/eden"],
            "recomp" => &["C:/Users/felix/AppData/Local/Zelda64Recompiled/saves", "C:/Users/felix/AppData/Roaming/UnleashedRecomp/save"],
            _ => &[],
        };
        a.found = found.iter().map(Into::into).collect();
        a.added = match a.id.as_str() {
            "hydra" => vec![("D:/Games/Hydra".into(), true)],
            "dolphin" => vec![("C:/Users/felix/Documents/Dolphin Emulator".into(), true)],
            "ryujinx" => vec![("D:/Emulators/Ryujinx".into(), false)],
            _ => vec![],
        };
        a.enabled = a.id != "yuzu";
    }
    list
}
