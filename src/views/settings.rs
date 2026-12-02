//! Settings for this device: name, how often to sync, autostart, pause, the Decky plugin for Game
//! Mode, disconnect.

use super::{page, page_head};
use crate::bridge::{Cmd, PrefsPatch};
use crate::i18n::{t, tf};
use crate::ui::{self, ty, Pal, Variant};
use crate::{Confirm, ConfirmAction, State};
use rune::{col, row, text, El, Tx};
use savesync_core::i18n::Lang;

pub fn view(s: &State, p: &Pal) -> El {
    let mut out = page(p).max_w(860.0).child(page_head(p, &t("Settings"), &t("This device and how it syncs.")));
    let Some(prefs) = &s.prefs else { return out };

    let name = row().w_full().gap(10.0).center_y()
        .child(ui::input(p, &s.device_name, "device-name", &t("Device name")).grow(1.0).on_edit(|s: &mut State| &mut s.device_name)
            .on_submit(|s: &mut State, _| save_name(s)))
        .child(ui::button(p, "save-name", &t("Save"), Variant::Secondary).on_press(save_name));

    let interval = ui::segmented::<State>(
        p,
        "interval",
        match prefs.interval_minutes {
            0..=7 => "5",
            8..=20 => "15",
            21..=45 => "30",
            _ => "60",
        },
        &[("5", t("5 min")), ("15", t("15 min")), ("30", t("30 min")), ("60", t("1 hour"))],
        |v| {
            Box::new(move |s: &mut State, _| {
                let m: u32 = v.parse().unwrap_or(15);
                if let Some(p) = &mut s.prefs {
                    p.interval_minutes = m;
                }
                s.send(Cmd::SetPrefs(PrefsPatch { interval_minutes: Some(m), ..Default::default() }));
            })
        },
    );

    let device = ui::card(p).padding(22.0).gap(18.0)
        .child(ui::section_title(p, &t("This device")))
        .child(col().gap(6.0).child(ui::caps(p, &t("Device name"))).child(name))
        .child(toggle(p, "watch", &t("Sync right after a game saves"), &t("Watches save folders and uploads about 20 seconds after the last write."), prefs.watch, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { watch: Some(v), ..Default::default() }))
        }))
        .child(
            row().w_full().gap(16.0).center_y()
                .child(col().grow(1.0).min_w(0.0).gap(2.0)
                    .child(text(t("Full check every")).font(ty::BODY_M).color(p.text))
                    .child(ui::para(t("Catches saves that changed while SaveSync wasn't watching."), ty::SMALL, p.text3)))
                .child(interval),
        )
        .child(toggle(p, "autostart", &t("Start with my computer"), &t("Runs quietly in the tray."), prefs.autostart, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { autostart: Some(v), ..Default::default() }))
        }))
        .child(tray_icon(p, prefs.tray_icon.as_deref()))
        .child(toggle(p, "paused", &t("Pause syncing"), &t("Nothing is uploaded or downloaded until you resume."), prefs.paused, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { paused: Some(v), ..Default::default() }))
        }));

    let url = s.status.server_url.clone().unwrap_or_default();
    let server = ui::card(p).padding(22.0).gap(14.0)
        .child(ui::section_title(p, &t("Server")))
        .child(
            row().w_full().gap(10.0).center_y().flex_wrap()
                .child(col().grow(1.0).min_w(0.0)
                    .child(text(tf("Connected to {server}", &[("server", &s.status.server_name.clone().unwrap_or_else(|| "SaveSync".into()))])).font(ty::BODY_M).color(p.text))
                    .child(text(url.clone()).font(ty::MONO).color(p.text3).truncate()))
                .child(ui::button(p, "web-console", &t("Web console"), Variant::Secondary).on_press_tx(move |_: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&url);
                }))
                .child(ui::button(p, "disconnect", &t("Disconnect"), Variant::Danger).on_press(|s: &mut State| {
                    s.confirm = Some(Confirm {
                        title: t("Disconnect this device?"),
                        message: t("Syncing stops. Your saves stay on this device and on the server."),
                        confirm: t("Disconnect"),
                        danger: true,
                        action: ConfirmAction::Unpair,
                    })
                })),
        )
        .child(ui::para(t("Checkpoint rules, devices and passwords are managed in the web console."), ty::SMALL, p.text3));

    out = out.child(device).child(language(s, p));
    if let Some(card) = game_mode(s, p) {
        out = out.child(card);
    }
    out.child(server)
}

/// The Decky plugin: SaveSync in Game Mode on a Steam Deck or another handheld.
fn game_mode(s: &State, p: &Pal) -> Option<El> {
    let intro = t("The SaveSync plugin for Decky Loader puts SaveSync in the Quick Access menu. It syncs when a game starts and when it closes, so the newest save is there before you play.");
    let mut card = ui::card(p).padding(22.0).gap(14.0).child(ui::section_title(p, &t("Game Mode"))).child(ui::para(intro, ty::SMALL, p.text3));

    let Some(d) = &s.decky else {
        // A Steam Deck without Decky Loader: say what to do first.
        if !savesync_core::config::is_steam_deck() {
            return None;
        }
        return Some(card.child(
            row().w_full().gap(10.0).center_y().flex_wrap()
                .child(col().grow(1.0).min_w(0.0)
                    .child(text(t("Decky Loader is not installed")).font(ty::BODY_M).color(p.text))
                    .child(ui::para(t("Install it first, then come back here."), ty::SMALL, p.text3)))
                .child(ui::button(p, "decky-loader", &t("Get Decky Loader"), Variant::Secondary).on_press_tx(|_: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url("https://decky.xyz");
                })),
        ));
    };

    let (title, detail) = match (&d.installed, d.update()) {
        (None, _) => (t("Not installed"), t("It takes a few seconds.")),
        (Some(v), Some(u)) => (tf("Version {v} is ready", &[("v", &u.version)]), tf("Version {v} is installed.", &[("v", v)])),
        (Some(v), None) if d.latest.is_some() => (tf("Version {v} is installed", &[("v", v)]), t("It is up to date.")),
        (Some(v), None) => (tf("Version {v} is installed", &[("v", v)]), String::new()),
    };
    let action = if d.installing {
        ui::button(p, "decky-action", &t("Installing…"), Variant::Secondary)
    } else if d.installed.is_none() {
        ui::button(p, "decky-action", &t("Install"), Variant::Primary).on_press(|s: &mut State| s.send(Cmd::DeckyInstall))
    } else if let Some(u) = d.update() {
        ui::button(p, "decky-action", &tf("Update to {v}", &[("v", &u.version)]), Variant::Primary).on_press(|s: &mut State| s.send(Cmd::DeckyInstall))
    } else if d.checking {
        ui::button(p, "decky-action", &t("Checking…"), Variant::Secondary)
    } else {
        ui::button(p, "decky-action", &t("Check for updates"), Variant::Secondary).on_press(|s: &mut State| s.send(Cmd::DeckyCheck(true)))
    };
    let mut texts = col().grow(1.0).min_w(0.0).gap(2.0).child(text(title).font(ty::BODY_M).color(p.text));
    if !detail.is_empty() {
        texts = texts.child(ui::para(detail, ty::SMALL, p.text3));
    }
    card = card.child(row().w_full().gap(10.0).center_y().flex_wrap().child(texts).child(action));
    if let Some(e) = &d.error {
        card = card.child(ui::para(crate::i18n::msg(e), ty::SMALL, p.danger));
    }
    Some(card.child(ui::para(
        t("Installing asks for your password once, as Decky keeps its plugins in a protected folder. The plugin only comes from the SaveSync releases on GitHub and is checked before it is installed. It also looks for updates by itself, in Game Mode."),
        ty::SMALL,
        p.text3,
    )))
}

/// The tray icon: the logo in color, or white or black to fit the taskbar.
fn tray_icon(p: &Pal, current: Option<&str>) -> El {
    let current = match current {
        Some("white") => "white",
        Some("black") => "black",
        _ => "color",
    };
    let choice = ui::segmented::<State>(
        p,
        "tray-icon",
        current,
        &[("color", t("Color")), ("white", t("White")), ("black", t("Black"))],
        |v| {
            Box::new(move |s: &mut State, _| {
                let value = if v == "color" { String::new() } else { v.to_string() };
                if let Some(p) = &mut s.prefs {
                    p.tray_icon = (!value.is_empty()).then(|| value.clone());
                }
                s.send(Cmd::SetPrefs(PrefsPatch { tray_icon: Some(value), ..Default::default() }));
            })
        },
    );
    row().w_full().gap(16.0).center_y()
        .child(col().grow(1.0).min_w(0.0).gap(2.0)
            .child(text(t("Tray icon")).font(ty::BODY_M).color(p.text))
            .child(ui::para(t("White or black can fit your taskbar better. It turns while SaveSync syncs."), ty::SMALL, p.text3)))
        .child(choice)
}

/// Language: the system's, or one picked here. It changes at once.
fn language(s: &State, p: &Pal) -> El {
    let current = s.prefs.as_ref().and_then(|p| p.language.clone());
    let system = crate::i18n::system();
    let mut options: Vec<(Option<Lang>, String)> = vec![(None, tf("Automatic ({language})", &[("language", system.name())]))];
    options.extend(Lang::ALL.into_iter().map(|l| (Some(l), l.name().to_string())));
    let mut chips = row().w_full().gap(8.0).flex_wrap();
    for (lang, label) in options {
        let active = lang.map(|l| l.code().to_string()) == current;
        let mut chip = row()
            .key(format!("lang-{}", lang.map(|l| l.code()).unwrap_or("auto")))
            .role("radio")
            .label(label.as_str())
            .checked(active)
            .h(30.0)
            .px(12.0)
            .center()
            .radius(99.0)
            .cursor(rune::Cursor::Pointer)
            .child(text(label).font(ty::SMALL_M).color(if active { p.text } else { p.text2 }))
            .on_press(move |s: &mut State| {
                crate::i18n::set(lang.unwrap_or_else(crate::i18n::system));
                let code = lang.map(|l| l.code().to_string());
                if let Some(p) = &mut s.prefs {
                    p.language = code.clone();
                }
                s.send(Cmd::SetPrefs(PrefsPatch { language: Some(code.unwrap_or_default()), ..Default::default() }));
            });
        chip = if active { chip.fill(p.accent.alpha(0.18)).border(1.0, p.accent) } else { chip.fill(p.surface2).border(1.0, p.border).hover_fill(p.hover) };
        chips = chips.child(chip);
    }
    ui::card(p).padding(22.0).gap(14.0)
        .child(ui::section_title(p, &t("Language")))
        .child(ui::para(t("Automatic follows the language of this computer."), ty::SMALL, p.text3))
        .child(chips)
}

fn save_name(s: &mut State) {
    let name = s.device_name.text.trim().to_string();
    if !name.is_empty() {
        s.send(Cmd::SetPrefs(PrefsPatch { device_name: Some(name), ..Default::default() }));
        s.notify(t("Saved"), crate::Tone::Ok);
    }
}

fn toggle(p: &Pal, key: &str, label: &str, desc: &str, on: bool, set: fn(&mut State, bool)) -> El {
    let k = key.to_string();
    ui::toggle_row(p, key, label, desc, on).on_press(move |s: &mut State| {
        if let Some(prefs) = &mut s.prefs {
            match k.as_str() {
                "watch" => prefs.watch = !on,
                "autostart" => prefs.autostart = !on,
                "paused" => prefs.paused = !on,
                _ => {}
            }
        }
        set(s, !on)
    })
}
