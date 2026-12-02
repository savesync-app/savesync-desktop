//! SaveSync desktop: a native Rust app built with the Rune UI framework.
//!
//! The UI (this crate) runs on Rune's main thread; the sync engine from `savesync-core`
//! runs on a Tokio thread (see `bridge.rs`). Closing the window keeps SaveSync syncing in
//! the tray. `--minimized` starts it hidden (used by autostart).
//!
//! Headless previews for development: `savesync-desktop --snap out.png --scene library`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod bridge;
mod decky;
mod demo;
mod fmt;
mod i18n;
#[cfg(test)]
mod scroll_tests;
mod tray;
mod ui;
mod views;

use bridge::{Cmd, Cmds};
use rune::{App, AppSpec, Image, ImageCache, TextEdit, Tray, TrayEvent, TrayItem, TraySpec, Tx};
use savesync_core::config::CustomSource;
use savesync_core::model::{Activity, FileEntry, Game, Snapshot};
use savesync_core::sync::EngineStatus;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Debug)]
pub enum Page {
    Library,
    Game(String),
    Device,
    Launchers,
    Activity,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Ok,
    Info,
    Danger,
}

pub struct Toast {
    pub text: String,
    pub tone: Tone,
    pub until: Instant,
}

pub enum ConfirmAction {
    Restore(String, String),
    DeleteSnapshot(String, String),
    Unpair,
}

pub struct Confirm {
    pub title: String,
    pub message: String,
    pub confirm: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

#[derive(Clone, Debug, Default)]
pub struct Prefs {
    pub device_name: String,
    pub interval_minutes: u32,
    pub watch: bool,
    pub paused: bool,
    pub autostart: bool,
    pub custom: Vec<CustomSource>,
    pub library_dirs: BTreeMap<String, Vec<PathBuf>>,
    /// The language picked in Settings; None: the system's.
    pub language: Option<String>,
    /// The tray icon: `black`, `color` for the logo, None for white.
    pub tray_icon: Option<String>,
}

pub struct Detail {
    pub game: Game,
    pub snapshots: Vec<Snapshot>,
    pub expanded: Option<String>,
    /// Files of the expanded checkpoint.
    pub files: Option<(String, Vec<FileEntry>)>,
}

pub struct State {
    pub booted: bool,
    pub page: Page,
    pub status: EngineStatus,
    pub games: Vec<Game>,
    pub games_loaded: bool,
    pub detail: Option<Detail>,
    pub activity: Vec<Activity>,
    pub images: Option<ImageCache>,
    pub covers: HashMap<String, Image>,
    covers_requested: HashSet<(String, i64)>,
    pub search: TextEdit,
    pub system_filter: String,
    pub sort: &'static str,
    pub server: TextEdit,
    pub secret: TextEdit,
    pub device_name: TextEdit,
    pub connecting: bool,
    pub connect_error: Option<String>,
    pub prefs: Option<Prefs>,
    /// Every launcher and emulator, once the Launchers page asked for them.
    pub apps: Option<Vec<savesync_core::adapters::apps::App>>,
    /// The Launchers page also lists the ones that were not found.
    pub apps_all: bool,
    pub folder_title: TextEdit,
    pub folder_system: &'static str,
    pub adding_folder: bool,
    pub device_group: &'static str,
    pub toast: Option<Toast>,
    pub confirm: Option<Confirm>,
    pub syncing_game: Option<String>,
    pub last_download: Option<PathBuf>,
    pub now: i64,
    /// The Decky plugin, when Decky Loader is on this machine.
    pub decky: Option<decky::Decky>,
    /// The plugin version the toast already told about.
    pub decky_told: Option<String>,
    cmds: Option<Cmds>,
}

impl State {
    fn new(cmds: Option<Cmds>) -> Self {
        State {
            booted: cmds.is_none(),
            page: Page::Library,
            status: EngineStatus::default(),
            games: Vec::new(),
            games_loaded: false,
            detail: None,
            activity: Vec::new(),
            images: None,
            covers: HashMap::new(),
            covers_requested: HashSet::new(),
            search: TextEdit::new(""),
            system_filter: "all".into(),
            sort: "recent",
            server: TextEdit::new(""),
            secret: TextEdit::new(""),
            device_name: TextEdit::new(savesync_core::config::hostname().unwrap_or_default()),
            connecting: false,
            connect_error: None,
            prefs: None,
            apps: None,
            apps_all: false,
            folder_title: TextEdit::new(""),
            folder_system: "pc",
            adding_folder: false,
            device_group: "launcher",
            toast: None,
            confirm: None,
            syncing_game: None,
            last_download: None,
            now: savesync_core::now_ms(),
            decky: None,
            decky_told: None,
            cmds,
        }
    }

    pub fn send(&self, cmd: Cmd) {
        if let Some(c) = &self.cmds {
            let _ = c.send(cmd);
        }
    }

    pub fn notify(&mut self, text: String, tone: Tone) {
        let secs = if tone == Tone::Danger { 7 } else { 4 };
        self.toast = Some(Toast { text, tone, until: Instant::now() + Duration::from_secs(secs) });
    }

    pub fn go(&mut self, page: Page) {
        match &page {
            Page::Game(id) => {
                if self.detail.as_ref().map(|d| &d.game.id) != Some(id) {
                    self.detail = self.games.iter().find(|g| &g.id == id).map(|g| Detail {
                        game: g.clone(),
                        snapshots: Vec::new(),
                        expanded: None,
                        files: None,
                    });
                }
                self.send(Cmd::LoadGame(id.clone()));
            }
            Page::Activity => self.send(Cmd::LoadActivity),
            Page::Launchers => self.send(Cmd::LoadApps),
            Page::Library => self.send(Cmd::LoadGames),
            Page::Settings => self.send(Cmd::DeckyCheck(false)),
            _ => {}
        }
        self.page = page;
    }

    pub fn set_games(&mut self, games: Vec<Game>) {
        for g in &games {
            if let Some(v) = g.cover {
                if self.covers_requested.insert((g.id.clone(), v)) {
                    self.send(Cmd::Cover(g.id.clone(), v));
                }
            }
        }
        self.games = games;
        self.games_loaded = true;
    }

    pub fn set_cover(&mut self, id: String, bytes: Vec<u8>) {
        if let Some(cache) = &self.images {
            self.covers.insert(id, cache.load(bytes));
        }
    }

    pub fn set_detail(&mut self, game: Game, snapshots: Vec<Snapshot>) {
        if let Some(v) = game.cover {
            if self.covers_requested.insert((game.id.clone(), v)) {
                self.send(Cmd::Cover(game.id.clone(), v));
            }
        }
        if let Some(g) = self.games.iter_mut().find(|g| g.id == game.id) {
            *g = game.clone();
        }
        match &mut self.detail {
            Some(d) if d.game.id == game.id => {
                d.game = game;
                d.snapshots = snapshots;
            }
            _ => self.detail = Some(Detail { game, snapshots, expanded: None, files: None }),
        }
    }

    pub fn sync(&mut self, game: Option<String>) {
        self.syncing_game = game.clone();
        self.send(Cmd::Sync(game));
    }
}

/// Redraw relative times now and then, and expire the toast.
fn poll(s: &mut State, _t: f64, tx: &mut Tx) -> bool {
    let mut changed = cfg!(debug_assertions) && demo::load_demo_covers(s);
    if let Some(t) = &s.toast {
        let now = Instant::now();
        if now >= t.until {
            s.toast = None;
            changed = true;
        } else {
            tx.wake_after(t.until - now);
        }
    }
    let now = savesync_core::now_ms();
    if now - s.now > 30_000 {
        s.now = now;
        changed = true;
    }
    tx.wake_after(Duration::from_secs(30));
    changed
}

fn setup(s: &mut State, waker: rune::Waker) {
    s.images = Some(ImageCache::new(waker));
}

const HEADLESS_FLAGS: &[&str] = &["--snap", "--tree", "--script", "--list-scenes", "--list-windows", "--trace", "--strip", "--video", "--html"];

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_env("SAVESYNC_LOG").unwrap_or_else(|_| "info".into()))
        .init();
    let args: Vec<String> = std::env::args().collect();
    let headless = args.iter().any(|a| HEADLESS_FLAGS.contains(&a.as_str()));
    // The Wayland app id: the desktop entry is app.savesync.SaveSync.desktop.
    rune::set_app_id("app.savesync.SaveSync");
    // One SaveSync at a time: starting it again (the menu while it runs in the tray) opens the
    // window of the one that runs, instead of a second app with a second tray icon.
    if !headless && !rune::single_instance("app.savesync.SaveSync") {
        return;
    }
    // The window's own icon, for the taskbar on Windows and on Linux when no desktop entry
    // matches (a run from the tarball or from cargo). res/icon.png is res/logo.svg at 256 px.
    if let Err(e) = rune::set_app_icon(include_bytes!("../res/icon.png")) {
        tracing::warn!("app icon: {e}");
    }
    let minimized = args.iter().any(|a| a == "--minimized");
    let config = (!headless).then(|| savesync_core::config::AppPaths::detect().load_config().ok()).flatten();
    // The language picked in Settings, else the system's. Previews (`--snap`) are English, as the
    // README's pictures are; SAVESYNC_LANG=de shows them in another language.
    let lang = match std::env::var("SAVESYNC_LANG").ok().and_then(|c| savesync_core::i18n::Lang::from_code(&c)) {
        Some(l) => l,
        None if headless => savesync_core::i18n::Lang::En,
        None => i18n::resolve(config.as_ref().and_then(|c| c.language.as_deref())),
    };
    i18n::set(lang);
    if headless {
        // "Automatic" in a preview stands for its language, not the one of this computer.
        i18n::pin_system(lang);
    }

    let spec = AppSpec {
        min_size: Some((900.0, 600.0)),
        setup: Some(setup),
        poll: Some(poll),
        scenes: demo::SCENES,
        ..AppSpec::new("SaveSync", (1280.0, 820.0), || State::new(None), views::view)
    };
    let mut app = App::new(spec);
    if !headless {
        app = app.keep_running();
        if minimized {
            app = app.windowless();
        }
    }
    let handle = app.handle();

    // The engine runs on its own thread; headless previews use demo data instead.
    let cmds = (!headless).then(|| bridge::start(handle.clone()));
    let app = app.init({
        let cmds = cmds.clone();
        move || State::new(cmds)
    });

    // Tray: keeps SaveSync reachable while the window is closed.
    if !headless {
        // The setting's look from the start, so the colored logo does not flash first.
        let style = tray::Style::from_setting(config.as_ref().and_then(|c| c.tray_icon.as_deref()));
        tray::set_style(style);
        let h = handle.clone();
        let cmds = cmds.clone();
        let spec = TraySpec::new("app.savesync.desktop", "SaveSync", tray::icon(style, 0))
            .tooltip("SaveSync")
            .menu(vec![
                TrayItem::action("open", i18n::t("Open SaveSync")),
                TrayItem::action("sync", i18n::t("Sync now")),
                TrayItem::Separator,
                TrayItem::action("quit", i18n::t("Quit SaveSync")),
            ]);
        match Tray::new(spec, move |event| match event {
            TrayEvent::Activate { token } => match token {
                Some(t) => h.activate(t),
                None => h.open(),
            },
            TrayEvent::Menu(id) => match id.as_str() {
                "open" => h.open(),
                "sync" => {
                    if let Some(c) = &cmds {
                        let _ = c.send(Cmd::Sync(None));
                    }
                }
                "quit" => h.quit(),
                _ => {}
            },
            _ => {}
        }) {
            Ok(tray) => tray::run(tray),
            Err(e) => tracing::warn!("tray icon unavailable: {e}"),
        }
    }

    app.run();
    tray::stop();
}

