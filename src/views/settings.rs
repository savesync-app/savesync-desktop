//! Settings for this device: name, how often to sync, autostart, pause, disconnect.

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
    out.child(server)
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
