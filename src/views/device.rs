//! This device: every save location found here, how it syncs, extra folders and launcher libraries.

use super::{page, page_head};
use crate::bridge::Cmd;
use crate::ui::{self, ty, Pal, Variant};
use crate::i18n::{t, tf, tn};
use crate::{fmt, Page, State};
use rune::{col, el, row, text, El, FileDialogOptions, Tx};
use savesync_core::sync::{SourceState, SourceStatus};

pub fn view(s: &State, p: &Pal) -> El {
    let st = &s.status;
    let sub = format!(
        "{} · {}{}",
        st.device_name,
        tn(st.sources.len() as u64, "{n} save location", "{n} save locations"),
        if st.watching > 0 { format!(" · {}", tn(st.watching as u64, "watching {n} folder", "watching {n} folders")) } else { String::new() }
    );
    let group = ui::segmented::<State>(p, "group", s.device_group, &[("launcher", t("By launcher")), ("state", t("By status"))], |v| {
        Box::new(move |s: &mut State, _| s.device_group = v)
    });
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(page_head(p, &t("This device"), &sub))
        .child(group)
        .child(ui::button(p, "add-folder", &t("Add folder"), Variant::Secondary).on_press(|s: &mut State| s.adding_folder = true))
        .child(ui::button(p, "dev-sync", &t("Sync now"), Variant::Primary).on_press(|s: &mut State| s.sync(None)));

    let mut out = page(p).child(head);
    if s.adding_folder {
        out = out.child(add_folder(s, p));
    }

    if st.sources.is_empty() {
        out = out.child(
            col().w_full().py(48.0).gap(8.0).center().radius(ui::R_LG).border(1.0, p.border_strong)
                .child(text(if st.phase == savesync_core::sync::Phase::Syncing { t("Scanning…") } else { t("No saves found yet") }).font(ty::H2).color(p.text))
                .child(col().w_full().max_w(520.0).child(ui::para(t("Found automatically: Steam (incl. Proton), Eden, Lichii, Eglantine, Citron, Sudachi, yuzu, Ryujinx, Hydra, AnkerGames, Heroic, Lutris, recomps and RetroArch."), ty::BODY, p.text2))),
        );
    }

    // Group sources.
    let mut groups: Vec<(String, Vec<&SourceStatus>)> = Vec::new();
    for src in &st.sources {
        let key = if s.device_group == "launcher" {
            src.label.split(" (").next().unwrap_or(&src.label).split(" · ").next().unwrap_or(&src.label).to_string()
        } else {
            fmt::state_label(src.state)
        };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(src),
            None => groups.push((key, vec![src])),
        }
    }
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, list) in groups {
        let mut c = ui::card(p).child(
            row().px(20.0).pt(16.0).pb(10.0).gap(10.0).center_y()
                .child(ui::section_title(p, &name))
                .child(text(list.len().to_string()).font(ty::SMALL).color(p.text3)),
        );
        for src in list {
            c = c.child(ui::divider(p)).child(source_row(s, p, src));
        }
        out = out.child(c);
    }

    out.child(libraries(s, p)).child(custom(s, p))
}

fn source_row(s: &State, p: &Pal, src: &SourceStatus) -> El {
    let (icon, color) = match src.state {
        SourceState::Synced | SourceState::Uploaded | SourceState::Downloaded => ("check", p.ok),
        SourceState::Conflict => ("alert", p.warn),
        SourceState::Behind => ("down", p.info),
        SourceState::Error => ("alert", p.danger),
        SourceState::Off | SourceState::Paused => ("pause", p.text3),
        SourceState::Empty => ("spark", p.text3),
    };
    let mut meta = vec![src.label.clone(), fmt::state_label(src.state)];
    if src.files > 0 {
        meta.push(fmt::bytes(src.size));
    }
    if src.last_sync.is_some() {
        meta.push(fmt::time_ago(src.last_sync, s.now));
    }
    let title = text(src.title.clone()).font(ty::BODY_M).color(p.text).truncate();
    let title = match &src.game_id {
        Some(id) => {
            let id = id.clone();
            title.cursor(rune::Cursor::Pointer).on_press(move |s: &mut State| s.go(Page::Game(id.clone())))
        }
        None => title,
    };
    let mut info = col().grow(1.0).min_w(0.0).gap(2.0)
        .child(row().gap(8.0).center_y().child(title).child(text(ui::system_short(&src.system)).font(ty::CAPS).color(ui::system_color(&src.system))))
        .child(text(meta.join(" · ")).font(ty::SMALL).color(p.text3).truncate());
    if let (Some(m), true) = (&src.message, matches!(src.state, SourceState::Error | SourceState::Conflict | SourceState::Behind)) {
        info = info.child(row().w_full().mt(4.0).px(10.0).py(6.0).radius(8.0).fill(color.alpha(0.14)).child(ui::para(crate::i18n::msg(m), ty::SMALL, color)));
    }
    let id = src.id.clone();
    let default = src.default_mode;
    let mode = ui::segmented::<State>(p, &format!("mode-{}", src.id), fmt::mode_value(src.mode), &[("sync", t("Sync")), ("backup", t("Backup")), ("off", t("Off"))], move |v| {
        let id = id.clone();
        Box::new(move |s: &mut State, _| {
            let m = fmt::mode_from(v);
            if let Some(x) = s.status.sources.iter_mut().find(|x| x.id == id) {
                x.mode = m;
            }
            s.send(Cmd::SetMode(id.clone(), if m == default { None } else { Some(m) }));
        })
    });
    let root = src.root.clone();
    row()
        .key(format!("src-{}", src.id))
        .w_full()
        .px(20.0)
        .py(12.0)
        .gap(14.0)
        .center_y()
        .child(ui::icon(icon, 18.0, color))
        .child(info)
        .child(
            el().key(format!("open-{}", src.id)).role("button").label("Open folder").size(30.0, 30.0).center().radius(8.0)
                .hover_fill(p.hover).cursor(rune::Cursor::Pointer)
                .child(ui::icon("folder", 16.0, p.text3))
                .on_press_tx(move |_: &mut State, tx: &mut Tx| {
                    let _ = tx.open_path(&root);
                }),
        )
        .child(mode)
}

const SYSTEMS: &[&str] = &["pc", "switch", "n64", "snes", "gba", "ps2", "x360"];

fn add_folder(s: &State, p: &Pal) -> El {
    let systems: Vec<(&'static str, String)> = SYSTEMS.iter().map(|id| (*id, ui::system_short(id).to_string())).collect();
    let systems = ui::segmented::<State>(p, "folder-system", s.folder_system, &systems, |v| Box::new(move |s: &mut State, _| s.folder_system = v));
    let ready = !s.folder_title.text.trim().is_empty();
    let mut choose = ui::button(p, "folder-choose", &t("Choose folder…"), Variant::Primary);
    if ready {
        choose = choose.on_press_tx(|s: &mut State, tx: &mut Tx| {
            let title = s.folder_title.text.trim().to_string();
            let opts = FileDialogOptions { title: tf("Where does {game} keep its saves?", &[("game", &title)]), ..Default::default() };
            tx.open_folder(opts, move |s: &mut State, result, _| {
                if let Ok(Some(path)) = result {
                    let system = s.folder_system.to_string();
                    s.send(Cmd::AddCustom { title: title.clone(), system, path });
                    s.adding_folder = false;
                    s.folder_title = rune::TextEdit::new("");
                    s.notify(tf("{game} added", &[("game", &title)]), crate::Tone::Ok);
                }
            });
        });
    } else {
        choose = choose.opacity(0.5);
    }
    ui::card(p).padding(20.0).gap(14.0)
        .child(ui::section_title(p, &t("Add a save folder")))
        .child(ui::para(t("For games SaveSync doesn't know yet. Use the same title and system on every device and the folders sync together."), ty::SMALL, p.text2))
        .child(ui::input(p, &s.folder_title, "folder-title", &t("Game title, e.g. Hollow Knight")).on_edit(|s: &mut State| &mut s.folder_title))
        .child(systems)
        .child(
            row().gap(10.0).justify_end()
                .child(ui::button(p, "folder-cancel", &t("Cancel"), Variant::Ghost).on_press(|s: &mut State| s.adding_folder = false))
                .child(choose),
        )
}

fn libraries(s: &State, p: &Pal) -> El {
    let Some(prefs) = &s.prefs else { return el() };
    let mut c = ui::card(p).padding(20.0).gap(14.0)
        .child(ui::section_title(p, &t("Launcher libraries")))
        .child(ui::para(t("Saves in AppData, Documents and Wine prefixes are found without this. Point SaveSync at your game folders so it can name the launcher and find saves kept inside a game's own folder."), ty::SMALL, p.text2));
    for (id, label) in [("hydra", "Hydra Launcher"), ("ankergames", "AnkerGames")] {
        let launcher = id.to_string();
        let mut block = col().padding(14.0).gap(8.0).radius(ui::R).fill(p.surface2).border(1.0, p.border).child(
            row().gap(10.0).center_y()
                .child(text(label).font(ty::BODY_M).color(p.text).grow(1.0))
                .child(ui::button(p, &format!("lib-add-{id}"), &t("Add folder"), Variant::Secondary).h(30.0).on_press_tx(move |_: &mut State, tx: &mut Tx| {
                    let launcher = launcher.clone();
                    let opts = FileDialogOptions { title: t("Choose the folder your games are installed in"), ..Default::default() };
                    tx.open_folder(opts, move |s: &mut State, result, _| {
                        if let Ok(Some(path)) = result {
                            s.send(Cmd::AddLibraryDir(launcher.clone(), path));
                        }
                    });
                })),
        );
        for dir in prefs.library_dirs.get(id).into_iter().flatten() {
            let (l, d) = (id.to_string(), dir.clone());
            block = block.child(
                row().gap(8.0).center_y()
                    .child(text(dir.display().to_string()).font(ty::MONO).color(p.text2).truncate_head().grow(1.0))
                    .child(
                        el().size(26.0, 26.0).center().radius(7.0).hover_fill(p.hover).cursor(rune::Cursor::Pointer)
                            .child(ui::icon("x", 14.0, p.text3))
                            .on_press(move |s: &mut State| s.send(Cmd::RemoveLibraryDir(l.clone(), d.clone()))),
                    ),
            );
        }
        c = c.child(block);
    }
    c
}

fn custom(s: &State, p: &Pal) -> El {
    let Some(prefs) = &s.prefs else { return el() };
    if prefs.custom.is_empty() {
        return el();
    }
    let mut c = ui::card(p).padding(20.0).gap(12.0).child(ui::section_title(p, &t("Folders added by hand")));
    for item in &prefs.custom {
        let id = item.id.clone();
        c = c.child(
            row().gap(10.0).center_y()
                .child(
                    col().grow(1.0).min_w(0.0)
                        .child(text(item.title.clone()).font(ty::BODY_M).color(p.text))
                        .child(text(item.path.display().to_string()).font(ty::MONO).color(p.text3).truncate_head()),
                )
                .child(
                    el().size(28.0, 28.0).center().radius(7.0).hover_fill(p.hover).cursor(rune::Cursor::Pointer)
                        .child(ui::icon("x", 14.0, p.text3))
                        .on_press(move |s: &mut State| s.send(Cmd::RemoveCustom(id.clone()))),
                ),
        );
    }
    c
}
