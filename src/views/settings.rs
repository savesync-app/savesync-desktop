//! Settings for this device: name, how often to sync, autostart, pause, disconnect.

use super::{page, page_head};
use crate::bridge::{Cmd, PrefsPatch};
use crate::ui::{self, ty, Pal, Variant};
use crate::{Confirm, ConfirmAction, State};
use rune::{col, row, text, El, Tx};

pub fn view(s: &State, p: &Pal) -> El {
    let mut out = page(p).max_w(860.0).child(page_head(p, "Settings", "This device and how it syncs."));
    let Some(prefs) = &s.prefs else { return out };

    let name = row().w_full().gap(10.0).center_y()
        .child(ui::input(p, &s.device_name, "device-name", "Device name").grow(1.0).on_edit(|s: &mut State| &mut s.device_name)
            .on_submit(|s: &mut State, _| save_name(s)))
        .child(ui::button(p, "save-name", "Save", Variant::Secondary).on_press(save_name));

    let interval = ui::segmented::<State>(
        p,
        "interval",
        match prefs.interval_minutes {
            0..=7 => "5",
            8..=20 => "15",
            21..=45 => "30",
            _ => "60",
        },
        &[("5", "5 min"), ("15", "15 min"), ("30", "30 min"), ("60", "1 hour")],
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
        .child(ui::section_title(p, "This device"))
        .child(col().gap(6.0).child(ui::caps(p, "Device name")).child(name))
        .child(toggle(p, "watch", "Sync right after a game saves", "Watches save folders and uploads about 20 seconds after the last write.", prefs.watch, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { watch: Some(v), ..Default::default() }))
        }))
        .child(
            row().w_full().gap(16.0).center_y()
                .child(col().grow(1.0).min_w(0.0).gap(2.0)
                    .child(text("Full check every").font(ty::BODY_M).color(p.text))
                    .child(ui::para("Catches saves that changed while SaveSync wasn't watching.", ty::SMALL, p.text3)))
                .child(interval),
        )
        .child(toggle(p, "autostart", "Start with my computer", "Runs quietly in the tray.", prefs.autostart, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { autostart: Some(v), ..Default::default() }))
        }))
        .child(toggle(p, "paused", "Pause syncing", "Nothing is uploaded or downloaded until you resume.", prefs.paused, |s, v| {
            s.send(Cmd::SetPrefs(PrefsPatch { paused: Some(v), ..Default::default() }))
        }));

    let url = s.status.server_url.clone().unwrap_or_default();
    let server = ui::card(p).padding(22.0).gap(14.0)
        .child(ui::section_title(p, "Server"))
        .child(
            row().w_full().gap(10.0).center_y().flex_wrap()
                .child(col().grow(1.0).min_w(0.0)
                    .child(text(format!("Connected to {}", s.status.server_name.clone().unwrap_or_else(|| "SaveSync".into()))).font(ty::BODY_M).color(p.text))
                    .child(text(url.clone()).font(ty::MONO).color(p.text3).truncate()))
                .child(ui::button(p, "web-console", "Web console", Variant::Secondary).on_press_tx(move |_: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&url);
                }))
                .child(ui::button(p, "disconnect", "Disconnect", Variant::Danger).on_press(|s: &mut State| {
                    s.confirm = Some(Confirm {
                        title: "Disconnect this device?".into(),
                        message: "Syncing stops. Your saves stay on this device and on the server.".into(),
                        confirm: "Disconnect".into(),
                        danger: true,
                        action: ConfirmAction::Unpair,
                    })
                })),
        )
        .child(ui::para("Checkpoint rules, devices and passwords are managed in the web console.", ty::SMALL, p.text3));

    out = out.child(device).child(server);
    out
}

fn save_name(s: &mut State) {
    let name = s.device_name.text.trim().to_string();
    if !name.is_empty() {
        s.send(Cmd::SetPrefs(PrefsPatch { device_name: Some(name), ..Default::default() }));
        s.notify("Saved".into(), crate::Tone::Ok);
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
