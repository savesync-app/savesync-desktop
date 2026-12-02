//! The bridge between Rune's UI thread and the sync engine.
//!
//! The engine (the same `savesync-core` the CLI agent and the Steam Deck plugin use) runs on
//! its own Tokio runtime thread. The UI sends [`Cmd`]s; results land back in the UI state
//! through `AppHandle::update`, which runs on the UI thread before the next frame.

use crate::i18n::{t, tf};
use crate::{autostart, decky, Prefs, State, Tone};
use rune::AppHandle;
use savesync_core::adapters::apps;
use savesync_core::config::{AppPaths, CustomSource};
use savesync_core::model::{Game, Snapshot, SyncMode, UpdateSnapshot};
use savesync_core::runner::{self, RunnerHandle};
use savesync_core::sync::{Engine, SyncFilter};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc;

pub enum Cmd {
    Sync(Option<String>),
    Pair { server: String, secret: String, name: String },
    Unpair,
    LoadGames,
    LoadGame(String),
    LoadFiles(String, String),
    LoadActivity,
    Cover(String, i64),
    Restore(String, String),
    Pin(String, String, bool),
    DeleteSnapshot(String, String),
    Download(String, String),
    SetMode(String, Option<SyncMode>),
    SetPrefs(PrefsPatch),
    AddCustom { title: String, system: String, path: PathBuf },
    RemoveCustom(String),
    /// Find every launcher and emulator, for the Launchers page.
    LoadApps,
    SetAppEnabled(String, bool),
    AddAppDir(String, PathBuf),
    RemoveAppDir(String, PathBuf),
    /// Look for Decky and the plugin; `true` also asks GitHub for a new version right away.
    DeckyCheck(bool),
    /// Install or update the Decky plugin.
    DeckyInstall,
}

#[derive(Default)]
pub struct PrefsPatch {
    pub device_name: Option<String>,
    pub interval_minutes: Option<u32>,
    pub watch: Option<bool>,
    pub paused: Option<bool>,
    pub autostart: Option<bool>,
    /// A language code, or "" for the system's.
    pub language: Option<String>,
    /// `black`, `color` for the logo, or "" for white.
    pub tray_icon: Option<String>,
}

pub type Cmds = mpsc::UnboundedSender<Cmd>;

fn prefs(engine: &Engine) -> Prefs {
    let c = engine.config();
    Prefs {
        device_name: c.device_name,
        interval_minutes: c.interval_minutes,
        watch: c.watch,
        paused: c.paused,
        autostart: autostart::is_enabled(),
        custom: c.custom,
        library_dirs: c.library_dirs,
        language: c.language,
        tray_icon: c.tray_icon,
    }
}


/// Looks for every launcher and emulator off the async threads: it reads many folders.
async fn load_apps(engine: &Engine, ui: &AppHandle<State>) {
    let config = engine.config();
    if let Ok(list) = tokio::task::spawn_blocking(move || apps::list(&config)).await {
        ui.update(move |s, _| s.apps = Some(list));
    }
}

fn tn_errors(n: u32) -> String {
    crate::i18n::tn(n as u64, "{n} save location failed, see This device", "{n} save locations failed, see This device")
}

fn msg(e: impl std::fmt::Display) -> String {
    format!("{e:#}")
}

/// Starts the engine thread and returns the command sender.
pub fn start(ui: AppHandle<State>) -> Cmds {
    let (tx, rx) = mpsc::unbounded_channel();
    std::thread::Builder::new()
        .name("savesync-engine".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio runtime");
            rt.block_on(run(ui, rx));
        })
        .expect("engine thread");
    tx
}

async fn run(ui: AppHandle<State>, mut rx: mpsc::UnboundedReceiver<Cmd>) {
    let engine = match Engine::load(AppPaths::detect()) {
        Ok(e) => e,
        Err(e) => {
            let m = msg(e);
            ui.update(move |s, _| s.notify(tf("Could not load the configuration: {error}", &[("error", &m)]), Tone::Danger));
            return;
        }
    };
    let runner = runner::spawn(engine.clone());

    let (status, p) = (engine.status(), prefs(&engine));
    ui.update(move |s, tx| {
        tx.instant();
        s.status = status;
        if !p.device_name.is_empty() {
            s.device_name = rune::TextEdit::new(p.device_name.clone());
        }
        s.prefs = Some(p);
        s.booted = true;
    });

    // Engine status → UI (and refresh the library after something changed).
    let mut events = engine.subscribe();
    let ui2 = ui.clone();
    tokio::spawn(async move {
        while let Ok(st) = events.recv().await {
            crate::tray::set_syncing(st.phase == savesync_core::sync::Phase::Syncing);
            let changed = st.phase == savesync_core::sync::Phase::Idle
                && st.report.as_ref().is_some_and(|r| r.uploaded + r.downloaded + r.conflicts > 0);
            ui2.update(move |s, _| {
                let was_paired = s.status.paired;
                s.status = st;
                if changed || (s.status.paired && !was_paired) {
                    s.send(Cmd::LoadGames);
                    if let crate::Page::Game(id) = &s.page {
                        s.send(Cmd::LoadGame(id.clone()));
                    }
                }
            });
        }
    });
    if engine.config().is_paired() {
        let _ = load_games(&engine, &ui).await;
    }

    // The Decky plugin: look now and every 6 hours.
    let ui3 = ui.clone();
    tokio::spawn(async move {
        loop {
            check_decky(&ui3, false).await;
            tokio::time::sleep(decky::CHECK_EVERY).await;
        }
    });

    while let Some(cmd) = rx.recv().await {
        let (engine, runner, ui) = (engine.clone(), runner.clone(), ui.clone());
        tokio::spawn(async move { handle(cmd, engine, runner, ui).await });
    }
}

/// Finds Decky and the installed plugin, and asks GitHub for the newest version when the last
/// answer is older than 6 hours or the user asked.
async fn check_decky(ui: &AppHandle<State>, asked: bool) {
    let Some(plugins) = decky::plugins_dir() else {
        ui.update(|s, _| s.decky = None);
        return;
    };
    let installed = decky::installed(&plugins);
    let (tx, rx) = tokio::sync::oneshot::channel();
    ui.update(move |s, _| {
        let d = s.decky.get_or_insert_with(Default::default);
        d.plugins = plugins;
        d.installed = installed;
        let stale = d.checked_at.is_none_or(|t| t.elapsed() >= decky::CHECK_EVERY);
        let go = (asked || stale) && !d.checking && !d.installing;
        if go {
            d.checking = true;
            if asked {
                d.error = None;
            }
        }
        let _ = tx.send(go);
    });
    if !rx.await.unwrap_or(false) {
        return;
    }
    let latest = decky::latest().await;
    ui.update(move |s, _| {
        let Some(d) = &mut s.decky else { return };
        d.checking = false;
        d.checked_at = Some(std::time::Instant::now());
        match latest {
            Ok(r) => d.latest = Some(r),
            // Only say so when someone pressed the button; a quiet check just tries again later.
            Err(e) if asked => d.error = Some(tf("Could not check for updates: {error}", &[("error", &crate::i18n::msg(&format!("{e:#}")))])),
            Err(e) => tracing::info!("Decky plugin update check: {e:#}"),
        }
        let news = d.update().map(|r| r.version.clone()).filter(|v| s.decky_told.as_ref() != Some(v));
        if let Some(v) = news {
            s.decky_told = Some(v.clone());
            s.notify(tf("Version {v} of the Steam Deck plugin is ready. Update it in Settings.", &[("v", &v)]), Tone::Info);
        }
    });
}

async fn install_decky(ui: &AppHandle<State>) {
    let (tx, rx) = tokio::sync::oneshot::channel();
    ui.update(move |s, _| {
        let job = s.decky.as_mut().filter(|d| !d.installing).map(|d| {
            d.installing = true;
            d.error = None;
            (d.plugins.clone(), d.latest.clone())
        });
        let _ = tx.send(job);
    });
    let Ok(Some((plugins, latest))) = rx.await else { return };
    let result = async {
        let release = match latest {
            Some(r) => r,
            None => decky::latest().await?,
        };
        decky::install(&release, &plugins).await
    }
    .await;
    let installed = decky::installed(&plugins);
    ui.update(move |s, _| {
        if let Some(d) = &mut s.decky {
            d.installing = false;
            d.installed = installed;
            if let Err(e) = &result {
                d.error = Some(format!("{e:#}"));
            }
        }
        if result.is_ok() {
            s.notify(t("Done. In Game Mode, find SaveSync in the Quick Access menu (the ••• button), under the plug icon."), Tone::Ok);
        }
    });
}

async fn load_games(engine: &Engine, ui: &AppHandle<State>) -> Result<(), String> {
    let client = engine.client().ok_or("not connected")?;
    let games = client.games().await.map_err(msg)?;
    ui.update(move |s, _| s.set_games(games));
    Ok(())
}

async fn handle(cmd: Cmd, engine: Arc<Engine>, runner: RunnerHandle, ui: AppHandle<State>) {
    let result: Result<(), String> = async {
        match cmd {
            Cmd::Sync(game) => {
                let filter = game.clone().map(SyncFilter::Game).unwrap_or(SyncFilter::All);
                let report = runner.sync(filter).await?;
                ui.update(move |s, _| {
                    s.syncing_game = None;
                    let changed = report.uploaded + report.downloaded + report.conflicts;
                    if changed > 0 {
                        s.notify(tf("Synced: {up} up, {down} down", &[("up", &report.uploaded.to_string()), ("down", &report.downloaded.to_string())]), Tone::Ok);
                    } else if report.errors > 0 {
                        s.notify(tn_errors(report.errors), Tone::Danger);
                    } else {
                        s.notify(t("Everything is up to date"), Tone::Ok);
                    }
                });
            }
            Cmd::Pair { server, secret, name } => {
                let name = Some(name).filter(|n| !n.trim().is_empty());
                match engine.pair(&server, &secret, name).await {
                    Ok(resp) => {
                        runner.kick(SyncFilter::All);
                        let p = prefs(&engine);
                        ui.update(move |s, _| {
                            s.connecting = false;
                            s.connect_error = None;
                            s.prefs = Some(p);
                            s.notify(tf("Connected to {server}. Looking for your saves…", &[("server", &resp.server_name)]), Tone::Ok);
                        });
                        load_games(&engine, &ui).await?;
                    }
                    Err(e) => {
                        let m = msg(e);
                        ui.update(move |s, _| {
                            s.connecting = false;
                            s.connect_error = Some(crate::i18n::msg(&m));
                        });
                    }
                }
            }
            Cmd::Unpair => {
                engine.unpair().map_err(msg)?;
                ui.update(|s, _| {
                    s.games.clear();
                    s.page = crate::Page::Library;
                });
            }
            Cmd::LoadGames => load_games(&engine, &ui).await?,
            Cmd::LoadGame(id) => {
                let client = engine.client().ok_or("not connected")?;
                let game: Game = client.get(&format!("/games/{id}")).await.map_err(msg)?;
                let snaps: Vec<Snapshot> = client.get(&format!("/games/{id}/snapshots")).await.map_err(msg)?;
                ui.update(move |s, _| s.set_detail(game, snaps));
            }
            Cmd::LoadFiles(game, snap) => {
                let client = engine.client().ok_or("not connected")?;
                let d = client.snapshot(&game, &snap).await.map_err(msg)?;
                ui.update(move |s, _| {
                    if let Some(detail) = &mut s.detail {
                        detail.files = Some((snap, d.files));
                    }
                });
            }
            Cmd::LoadActivity => {
                let client = engine.client().ok_or("not connected")?;
                let items = client.get("/activity?limit=150").await.map_err(msg)?;
                ui.update(move |s, _| s.activity = items);
            }
            Cmd::Cover(id, version) => {
                let client = engine.client().ok_or("not connected")?;
                if let Ok(bytes) = client.raw_bytes(&format!("/games/{id}/cover?v={version}")).await {
                    ui.update(move |s, _| s.set_cover(id, bytes));
                }
            }
            Cmd::Restore(game, snap) => {
                let client = engine.client().ok_or("not connected")?;
                client.restore(&game, &snap).await.map_err(msg)?;
                ui.update(|s, _| s.notify(t("Checkpoint restored. Downloading it here…"), Tone::Ok));
                runner.sync(SyncFilter::Game(game.clone())).await?;
                refresh_game(&engine, &ui, &game).await?;
            }
            Cmd::Pin(game, snap, pinned) => {
                let client = engine.client().ok_or("not connected")?;
                let body = serde_json::to_value(UpdateSnapshot { pinned: Some(pinned), label: None }).map_err(msg)?;
                client.raw("PATCH", &format!("/games/{game}/snapshots/{snap}"), Some(body)).await.map_err(msg)?;
                refresh_game(&engine, &ui, &game).await?;
            }
            Cmd::DeleteSnapshot(game, snap) => {
                let client = engine.client().ok_or("not connected")?;
                client.raw("DELETE", &format!("/games/{game}/snapshots/{snap}"), None).await.map_err(msg)?;
                ui.update(|s, _| s.notify(t("Checkpoint deleted"), Tone::Ok));
                refresh_game(&engine, &ui, &game).await?;
            }
            Cmd::Download(game, snap) => {
                let client = engine.client().ok_or("not connected")?;
                let g: Game = client.get(&format!("/games/{game}")).await.map_err(msg)?;
                let bytes = client.raw_bytes(&format!("/games/{game}/snapshots/{snap}/download")).await.map_err(msg)?;
                let dir = dirs::download_dir().or_else(dirs::home_dir).ok_or("no Downloads folder")?;
                let base = savesync_core::names::sanitize_dir_name(&g.title);
                let mut path = dir.join(format!("{base}.zip"));
                let mut i = 2;
                while path.exists() {
                    path = dir.join(format!("{base} ({i}).zip"));
                    i += 1;
                }
                tokio::fs::write(&path, bytes).await.map_err(msg)?;
                ui.update(move |s, _| {
                    s.last_download = Some(path.clone());
                    s.notify(tf("Saved to {path}", &[("path", &path.display().to_string())]), Tone::Ok);
                });
            }
            Cmd::SetMode(id, mode) => {
                engine.set_source_mode(&id, mode).map_err(msg)?;
                runner.kick(SyncFilter::Source(id));
            }
            Cmd::SetPrefs(p) => {
                if let Some(a) = p.autostart {
                    autostart::set(a).map_err(msg)?;
                }
                engine
                    .update_config(|c| {
                        if let Some(n) = p.device_name.filter(|n| !n.trim().is_empty()) {
                            c.device_name = n.trim().to_string();
                        }
                        if let Some(i) = p.interval_minutes {
                            c.interval_minutes = i.clamp(1, 24 * 60);
                        }
                        if let Some(w) = p.watch {
                            c.watch = w;
                        }
                        if let Some(x) = p.paused {
                            c.paused = x;
                        }
                        if let Some(l) = &p.language {
                            c.language = (!l.is_empty()).then(|| l.clone());
                        }
                        if let Some(icon) = &p.tray_icon {
                            c.tray_icon = (!icon.is_empty()).then(|| icon.clone());
                        }
                    })
                    .map_err(msg)?;
                runner.config_changed();
                let p = prefs(&engine);
                crate::tray::set_style(crate::tray::Style::from_setting(p.tray_icon.as_deref()));
                ui.update(move |s, _| s.prefs = Some(p));
            }
            Cmd::AddCustom { title, system, path } => {
                let custom = CustomSource {
                    id: savesync_core::adapters::source_id(&["custom", &title, &path.to_string_lossy()]),
                    title,
                    path,
                    system,
                    pattern: None,
                };
                engine.update_config(|c| c.custom.push(custom)).map_err(msg)?;
                runner.kick(SyncFilter::All);
                let p = prefs(&engine);
                ui.update(move |s, _| s.prefs = Some(p));
            }
            Cmd::RemoveCustom(id) => {
                engine.update_config(|c| c.custom.retain(|x| x.id != id)).map_err(msg)?;
                let p = prefs(&engine);
                ui.update(move |s, _| s.prefs = Some(p));
            }
            Cmd::LoadApps => load_apps(&engine, &ui).await,
            Cmd::SetAppEnabled(id, on) => {
                engine.update_config(|c| apps::set_enabled(c, &id, on)).map_err(msg)?;
                runner.kick(SyncFilter::All);
                load_apps(&engine, &ui).await;
            }
            Cmd::AddAppDir(id, path) => {
                engine.update_config(|c| apps::add_dir(c, &id, path)).map_err(msg)?;
                runner.kick(SyncFilter::All);
                load_apps(&engine, &ui).await;
            }
            Cmd::RemoveAppDir(id, path) => {
                engine.update_config(|c| apps::remove_dir(c, &id, &path)).map_err(msg)?;
                runner.kick(SyncFilter::All);
                load_apps(&engine, &ui).await;
            }
            Cmd::DeckyCheck(asked) => check_decky(&ui, asked).await,
            Cmd::DeckyInstall => install_decky(&ui).await,
        }
        Ok(())
    }
    .await;
    if let Err(e) = result {
        let offline = e.contains("not reachable");
        ui.update(move |s, _| {
            s.syncing_game = None;
            if !offline || s.status.phase != savesync_core::sync::Phase::Offline {
                s.notify(crate::i18n::msg(&e), Tone::Danger);
            }
        });
    }
}

async fn refresh_game(engine: &Engine, ui: &AppHandle<State>, id: &str) -> Result<(), String> {
    let client = engine.client().ok_or("not connected")?;
    let game: Game = client.get(&format!("/games/{id}")).await.map_err(msg)?;
    let snaps: Vec<Snapshot> = client.get(&format!("/games/{id}/snapshots")).await.map_err(msg)?;
    ui.update(move |s, _| s.set_detail(game, snaps));
    Ok(())
}
