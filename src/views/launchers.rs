//! Launchers and emulators: which ones SaveSync found here and where, each with a switch and,
//! when nothing was found, a folder to choose.

use super::{page, page_head};
use crate::bridge::Cmd;
use crate::i18n::{t, tf, tn};
use crate::ui::{self, ty, Pal, Variant};
use crate::State;
use rune::{col, el, row, text, El, FileDialogOptions, Tx};
use savesync_core::adapters::apps::{self, App, Group};
use std::collections::HashMap;

/// Found folders shown per row; the rest are counted.
const SHOWN: usize = 3;

pub fn view(s: &State, p: &Pal) -> El {
    let Some(list) = &s.apps else {
        return page(p).child(page_head(p, &t("Launchers and emulators"), &t("Looking for launchers and emulators…")));
    };
    let here = list.iter().filter(|a| a.is_here()).count();
    let sub = tf("{found} of {total} found on this device", &[("found", &here.to_string()), ("total", &list.len().to_string())]);
    let saves = apps::counts(s.status.sources.iter().filter(|x| !x.potential).map(|x| (x.kind.as_str(), x.label.as_str())));

    let mut out = page(p)
        .child(page_head(p, &t("Launchers and emulators"), &sub))
        .child(ui::para(t("Turn off what you do not use. Saves already on the server stay there."), ty::BODY, p.text2));
    for (group, title) in [(Group::Launcher, t("Launchers")), (Group::Emulator, t("Emulators")), (Group::Other, t("Other"))] {
        let mut in_group: Vec<&App> = list.iter().filter(|a| a.group == group).collect();
        // The ones that are here first, in the order of the list.
        in_group.sort_by_key(|a| !a.is_here());
        // Not found and no folder set by hand: behind "Show".
        let missing = in_group.iter().filter(|a| hidden(a)).count();
        let mut c = ui::card(p).child(row().px(20.0).pt(16.0).pb(10.0).child(ui::section_title(p, &title)));
        for app in in_group.into_iter().filter(|a| s.apps_all || !hidden(a)) {
            c = c.child(ui::divider(p)).child(app_row(p, app, &saves));
        }
        if missing > 0 {
            let label = if s.apps_all { t("Hide") } else { t("Show") };
            c = c.child(ui::divider(p)).child(
                row().w_full().px(20.0).py(10.0).gap(10.0).center_y()
                    .child(text(tn(missing as u64, "{n} not found", "{n} not found")).font(ty::SMALL).color(p.text3).grow(1.0))
                    .child(ui::button(p, &format!("apps-all-{title}"), &label, Variant::Ghost).h(28.0).on_press(|s: &mut State| s.apps_all = !s.apps_all)),
            );
        }
        out = out.child(c);
    }
    out
}

fn hidden(app: &App) -> bool {
    !app.is_here() && app.added.is_empty()
}

fn app_row(p: &Pal, app: &App, saves: &HashMap<String, usize>) -> El {
    let count = saves.get(&app.id).copied().unwrap_or(0);
    let wrong = app.added.iter().any(|(_, ok)| !ok);
    let mut status = if !app.enabled {
        t("Off")
    } else if count > 0 {
        tn(count as u64, "{n} save found", "{n} saves found")
    } else if app.is_here() {
        t("Found, no saves yet")
    } else {
        t("Not found")
    };
    let (icon, color) = match () {
        _ if !app.enabled => ("pause", p.text3),
        _ if wrong => ("alert", p.warn),
        _ if app.is_here() => ("check", p.ok),
        _ => ("search", p.text3),
    };
    // What to choose, in the same line.
    if !app.is_here() && app.can_add {
        if let Some(h) = hint(app) {
            status = format!("{status} · {h}");
        }
    }

    let mut name = row().gap(8.0).center_y().child(text(app.name.clone()).font(ty::BODY_M).color(if app.enabled { p.text } else { p.text2 }));
    if let Some(sys) = &app.system {
        name = name.child(text(ui::system_short(sys)).font(ty::SMALL_M).color(ui::system_color(sys)));
    }
    let mut info = col().grow(1.0).min_w(0.0).gap(3.0).child(name).child(ui::para(status, ty::SMALL, p.text2));

    for dir in app.found.iter().take(SHOWN) {
        info = info.child(text(dir.display().to_string()).font(ty::MONO).color(p.text3).truncate_head());
    }
    if app.found.len() > SHOWN {
        let more = (app.found.len() - SHOWN) as u64;
        info = info.child(text(tn(more, "and {n} more folder", "and {n} more folders")).font(ty::SMALL).color(p.text3));
    }
    for (dir, ok) in &app.added {
        let (id, d) = (app.id.clone(), dir.clone());
        let mut line = row().gap(8.0).center_y().child(text(dir.display().to_string()).font(ty::MONO).color(p.text2).truncate_head().grow(1.0));
        if !ok {
            line = line.child(ui::badge(p, &t("Wrong folder"), Some(p.warn), None));
        }
        line = line.child(
            el().size(24.0, 24.0).center().radius(7.0).hover_fill(p.hover).cursor(rune::Cursor::Pointer)
                .child(ui::icon("x", 13.0, p.text3))
                .on_press(move |s: &mut State| s.send(Cmd::RemoveAppDir(id.clone(), d.clone()))),
        );
        info = info.child(line);
    }

    let mut actions = row().gap(14.0).center_y();
    if app.can_add {
        let (id, name) = (app.id.clone(), app.name.clone());
        let label = if app.is_here() { t("Add folder") } else { t("Choose folder") };
        actions = actions.child(
            ui::button(p, &format!("app-dir-{}", app.id), &label, Variant::Secondary).h(30.0).on_press_tx(move |_: &mut State, tx: &mut Tx| {
                let id = id.clone();
                let opts = FileDialogOptions { title: tf("Choose the folder for {name}", &[("name", &name)]), ..Default::default() };
                tx.open_folder(opts, move |s: &mut State, result, _| {
                    if let Ok(Some(path)) = result {
                        s.send(Cmd::AddAppDir(id.clone(), path));
                    }
                });
            }),
        );
    }
    let (id, on) = (app.id.clone(), app.enabled);
    actions = actions.child(ui::switch(p, &format!("app-on-{}", app.id), &app.name, on).on_press(move |s: &mut State| {
        // Right away, before the engine answers.
        if let Some(a) = s.apps.iter_mut().flatten().find(|a| a.id == id) {
            a.enabled = !on;
        }
        s.send(Cmd::SetAppEnabled(id.clone(), !on));
    }));

    row().w_full().px(20.0).py(14.0).gap(14.0)
        .child(el().pt(1.0).child(ui::icon(icon, 16.0, color)))
        .child(info)
        .child(actions)
}

/// Which folder to choose for a launcher or emulator that was not found.
fn hint(app: &App) -> Option<String> {
    Some(match app.id.as_str() {
        "steam" => t("The Steam folder, with steamapps in it."),
        "hydra" | "ankergames" => t("The folder your games are installed in."),
        "heroic" | "lutris" | "bottles" | "wine" => t("A Wine prefix, or a folder of them."),
        "retroarch" => t("RetroArch's saves folder."),
        "ryujinx" => t("The data folder, with bis in it."),
        "emudeck" => t("The Emulation folder."),
        "dolphin" => t("The user folder, with Wii and GC in it."),
        "primehack" => t("The user folder, with Wii in it."),
        "recomp" => return None,
        _ if app.system.as_deref() == Some("switch") => t("The data folder, with nand in it."),
        _ => t("The folder with its saves."),
    })
}
