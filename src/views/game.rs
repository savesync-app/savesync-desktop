//! One game: cover, stats, checkpoint timeline (restore, pin, download, delete) and where it is saved.

use super::cover;
use crate::bridge::Cmd;
use crate::ui::{self, ty, Pal, Variant};
use crate::i18n::{t, tf, tn};
use crate::{fmt, Confirm, ConfirmAction, Page, State};
use rune::{col, el, row, text, El};
use savesync_core::model::{Snapshot, SnapshotKind, SourceInfo, SyncMode};

pub fn view(s: &State, p: &Pal) -> El {
    let Some(d) = &s.detail else {
        return col().w_full().padding(40.0).child(text(t("Loading…")).font(ty::BODY).color(p.text3));
    };
    let g = &d.game;

    let back = row()
        .key("back")
        .role("link")
        .label(t("Back to library"))
        .gap(6.0)
        .center_y()
        .cursor(rune::Cursor::Pointer)
        .child(ui::icon("back", 16.0, p.text2))
        .child(text(t("Library")).font(ty::BODY_M).color(p.text2))
        .on_press(|s: &mut State| s.go(Page::Library));

    let mut badges = row().gap(8.0).child(ui::badge(p, ui::system_short(&g.system), None, Some(ui::system_color(&g.system))));
    if let Some(app) = g.steam_appid {
        badges = badges.child(ui::badge(p, &format!("Steam {app}"), None, None));
    }
    let devices = {
        let mut v: Vec<&str> = g.sources.iter().map(|x| x.device_id.as_str()).collect();
        v.sort();
        v.dedup();
        v.len()
    };
    let stats = row()
        .gap(30.0)
        .flex_wrap()
        .child(stat(p, &t("Current save"), &fmt::bytes(g.head_size), &tn(g.head_files as u64, "{n} file", "{n} files")))
        .child(stat(p, &t("Checkpoints"), &g.snapshot_count.to_string(), &t("kept on the server")))
        .child(stat(p, &t("Last change"), &fmt::time_ago(Some(g.updated_at), s.now), g.last_device.as_deref().unwrap_or("–")))
        .child(stat(p, &t("Devices"), &devices.to_string(), &tn(g.sources.len() as u64, "{n} location", "{n} locations")));

    let id = g.id.clone();
    let head_id = d.snapshots.iter().find(|x| x.is_head).map(|x| x.id.clone());
    let syncing = s.syncing_game.as_deref() == Some(g.id.as_str());
    let mut actions = row().gap(8.0).flex_wrap();
    if let Some(h) = head_id {
        let gid = id.clone();
        actions = actions.child(
            ui::button(p, "dl-current", &t("Download save"), Variant::Primary)
                .on_press(move |s: &mut State| s.send(Cmd::Download(gid.clone(), h.clone()))),
        );
    }
    let gid = id.clone();
    actions = actions.child(
        ui::button(p, "sync-game", &if syncing { t("Syncing…") } else { t("Sync now") }, Variant::Secondary)
            .on_press(move |s: &mut State| s.sync(Some(gid.clone()))),
    );

    let hero = row()
        .key("hero")
        .w_full()
        .gap(32.0)
        .items_end()
        .child(col().w(190.0).radius(ui::R_LG).shadow(24.0, 60.0, p.shadow).child(cover(s, p, g, ui::R_LG)))
        .child(
            col().grow(1.0).min_w(0.0).gap(12.0)
                .child(back)
                .child(badges)
                .child(text(g.title.clone()).font(ty::HERO).color(p.text).max_lines(3))
                .child(stats)
                .child(actions),
        );

    let (a, b) = ui::placeholder_colors(&g.title);
    let hero_band = col()
        .w_full()
        .linear_gradient(3.14159, [(0.0, a.alpha(0.35)), (0.55, b.alpha(0.12)), (1.0, p.bg.alpha(0.0))])
        .border(1.0, rune::Color::TRANSPARENT)
        .child(col().w_full().max_w(1400.0).self_center().pt(28.0).px(40.0).pb(32.0).child(hero));

    let body = row()
        .w_full()
        .max_w(1400.0)
        .self_center()
        .px(40.0)
        .pt(28.0)
        .pb(64.0)
        .gap(24.0)
        .items_start()
        .flex_wrap()
        .child(checkpoints(s, p, d).grow(1.0).min_w(460.0))
        .child(col().w(360.0).gap(16.0).child(sources(s, p, &g.sources)).child(hint(p)));

    col().w_full().child(hero_band).child(body)
}

fn stat(p: &Pal, label: &str, value: &str, sub: &str) -> El {
    col()
        .child(ui::caps(p, label))
        .child(text(value.to_string()).font(ty::STAT).color(p.text))
        .child(text(sub.to_string()).font(ty::SMALL).color(p.text2))
}

fn checkpoints(s: &State, p: &Pal, d: &crate::Detail) -> El {
    let head = row()
        .w_full()
        .px(22.0)
        .py(18.0)
        .center_y()
        .child(ui::section_title(p, &t("Checkpoints")).grow(1.0))
        .child(
            row().gap(6.0).center_y()
                .child(ui::icon("check", 14.0, p.ok))
                .child(text(retention_text(d)).font(ty::SMALL).color(p.text2)),
        );
    let mut list = col().w_full().py(8.0);
    if d.snapshots.is_empty() {
        list = list.child(text(t("Loading checkpoints…")).font(ty::BODY).color(p.text3).px(22.0).py(12.0));
    }
    let n = d.snapshots.len();
    for (i, snap) in d.snapshots.iter().enumerate() {
        list = list.child(checkpoint(s, p, d, snap, i == 0, i + 1 == n));
    }
    ui::card(p).child(head).child(ui::divider(p)).child(list)
}

fn retention_text(d: &crate::Detail) -> String {
    match d.game.retention {
        Some(r) => tf(
            "This game keeps the last {last}, {daily} daily, {weekly} weekly",
            &[("last", &r.keep_last.to_string()), ("daily", &r.keep_daily.to_string()), ("weekly", &r.keep_weekly.to_string())],
        ),
        None => t("Old checkpoints are cleaned up by the server's rules"),
    }
}

fn checkpoint(s: &State, p: &Pal, d: &crate::Detail, snap: &Snapshot, first: bool, last: bool) -> El {
    let gid = d.game.id.clone();
    let sid = snap.id.clone();
    let expanded = d.expanded.as_deref() == Some(snap.id.as_str());

    // Timeline rail and dot.
    let rail = col()
        .w(26.0)
        .self_stretch()
        .items_center()
        .child(el().w(2.0).h(17.0).fill(if first { rune::Color::TRANSPARENT } else { p.border }))
        .child(if snap.is_head {
            el().size(12.0, 12.0).radius(6.0).fill(p.accent).border(3.0, p.accent_soft)
        } else {
            el().size(12.0, 12.0).radius(6.0).fill(p.surface3).border(2.0, p.surface)
        })
        .child(el().w(2.0).grow(1.0).fill(if last { rune::Color::TRANSPARENT } else { p.border }));

    let mut line1 = row().gap(8.0).center_y().flex_wrap()
        .child(text(fmt::time_ago(Some(snap.created_at), s.now)).font(ty::BODY_M).color(p.text))
        .child(text(fmt::date_time(snap.created_at)).font(ty::SMALL).color(p.text3));
    if snap.is_head {
        line1 = line1.child(ui::badge(p, &t("Current"), Some(p.accent), None));
    }
    if snap.pinned {
        line1 = line1.child(ui::badge(p, &t("Pinned"), Some(p.info), None));
    }
    if snap.kind != SnapshotKind::Auto {
        let tone = if snap.kind == SnapshotKind::Conflict { Some(p.warn) } else { None };
        line1 = line1.child(ui::badge(p, &fmt::kind_label(snap.kind), tone, None));
    }
    let mut parts = vec![snap.device_name.clone().unwrap_or_else(|| t("Unknown device"))];
    if let Some(src) = &snap.source_label {
        parts.push(src.clone());
    }
    parts.push(fmt::bytes(snap.total_size));
    parts.push(tn(snap.file_count as u64, "{n} file", "{n} files"));
    let line2 = parts.join(" · ");
    let mut texts = col().gap(3.0).grow(1.0).min_w(0.0).child(line1).child(text(line2).font(ty::SMALL).color(p.text2));
    if let Some(label) = &snap.label {
        texts = texts.child(ui::para(crate::i18n::msg(label), ty::SMALL, p.text));
    }
    let (g2, s2) = (gid.clone(), sid.clone());
    let main = row()
        .key(format!("snap-main-{}", snap.id))
        .grow(1.0)
        .min_w(0.0)
        .px(10.0)
        .py(9.0)
        .radius(10.0)
        .hover_fill(p.hover)
        .cursor(rune::Cursor::Pointer)
        .child(texts)
        .on_press(move |s: &mut State| toggle(s, &g2, &s2));

    let mut tools = row().gap(2.0).pt(6.0);
    {
        let (g, sn, pinned) = (gid.clone(), sid.clone(), snap.pinned);
        tools = tools.child(tool(p, &format!("pin-{}", snap.id), "pin", &if pinned { t("Unpin") } else { t("Pin (keep forever)") }, if pinned { p.info } else { p.text3 })
            .on_press(move |s: &mut State| s.send(Cmd::Pin(g.clone(), sn.clone(), !pinned))));
    }
    {
        let (g, sn) = (gid.clone(), sid.clone());
        tools = tools.child(tool(p, &format!("dl-{}", snap.id), "download", &t("Download as ZIP"), p.text3)
            .on_press(move |s: &mut State| s.send(Cmd::Download(g.clone(), sn.clone()))));
    }
    if !snap.is_head {
        let (g, sn, when) = (gid.clone(), sid.clone(), fmt::date_time(snap.created_at));
        tools = tools.child(tool(p, &format!("restore-{}", snap.id), "restore", &t("Restore"), p.text3).on_press(move |s: &mut State| {
            s.confirm = Some(Confirm {
                title: t("Restore this checkpoint?"),
                message: tf("The save from {when} becomes the current one and your devices download it on their next sync. Nothing is lost: today's save stays in the history.", &[("when", &when)]),
                confirm: t("Restore"),
                danger: false,
                action: ConfirmAction::Restore(g.clone(), sn.clone()),
            })
        }));
        let (g, sn, when) = (gid.clone(), sid.clone(), fmt::date_time(snap.created_at));
        tools = tools.child(tool(p, &format!("del-{}", snap.id), "trash", &t("Delete"), p.text3).on_press(move |s: &mut State| {
            s.confirm = Some(Confirm {
                title: t("Delete checkpoint?"),
                message: tf("The checkpoint from {when} is deleted for good.", &[("when", &when)]),
                confirm: t("Delete"),
                danger: true,
                action: ConfirmAction::DeleteSnapshot(g.clone(), sn.clone()),
            })
        }));
    }

    let mut entry = col().key(format!("snap-{}", snap.id)).w_full().px(14.0).child(
        row().w_full().gap(6.0).child(rail).child(main).child(tools),
    );
    if expanded {
        let mut files = col().gap(6.0);
        match &d.files {
            Some((id, list)) if id == &snap.id => {
                for f in list.iter().take(200) {
                    files = files.child(
                        row().gap(8.0).center_y()
                            .child(text(f.path.clone()).font(ty::MONO).color(p.text2).truncate_middle().grow(1.0))
                            .child(text(fmt::bytes(f.size)).font(ty::SMALL).color(p.text3)),
                    );
                }
                if list.len() > 200 {
                    files = files.child(text(tf("… and {count} more", &[("count", &(list.len() - 200).to_string())])).font(ty::SMALL).color(p.text3));
                }
            }
            _ => files = files.child(text(t("Loading files…")).font(ty::SMALL).color(p.text3)),
        }
        entry = entry.child(
            col().ml(32.0).mb(12.0).mt(2.0).padding(14.0).gap(8.0).radius(ui::R).fill(p.surface2).border(1.0, p.border)
                .transition(rune::Transition::opacity())
                .child(ui::caps(p, &t("Files")))
                .child(files),
        );
    }
    entry
}

fn tool(p: &Pal, key: &str, icon: &str, label: &str, color: rune::Color) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(30.0, 30.0)
        .center()
        .radius(8.0)
        .hover_fill(p.hover)
        .cursor(rune::Cursor::Pointer)
        .child(ui::icon(icon, 16.0, color))
}

fn toggle(s: &mut State, game: &str, snap: &str) {
    let Some(d) = &mut s.detail else { return };
    if d.expanded.as_deref() == Some(snap) {
        d.expanded = None;
        return;
    }
    d.expanded = Some(snap.to_string());
    if d.files.as_ref().map(|f| f.0.as_str()) != Some(snap) {
        d.files = None;
        s.send(Cmd::LoadFiles(game.to_string(), snap.to_string()));
    }
}

fn sources(s: &State, p: &Pal, list: &[SourceInfo]) -> El {
    let mut devices: Vec<(&str, Vec<&SourceInfo>)> = Vec::new();
    for src in list {
        match devices.iter_mut().find(|(id, _)| *id == src.device_id) {
            Some((_, v)) => v.push(src),
            None => devices.push((&src.device_id, vec![src])),
        }
    }
    let mut out = ui::card(p).padding(20.0).gap(16.0).child(ui::section_title(p, &t("Where it's saved")));
    if devices.is_empty() {
        out = out.child(ui::para(t("No device has reported this game yet."), ty::SMALL, p.text2));
    }
    for (_, srcs) in devices {
        let first = srcs[0];
        let icon = if first.platform == "steamdeck" { "gamepad" } else { "monitor" };
        let mut dev = col().gap(10.0).child(
            row().gap(10.0).center_y()
                .child(col().size(32.0, 32.0).center().radius(9.0).fill(p.surface3).child(ui::icon(icon, 16.0, p.text2)))
                .child(
                    col().grow(1.0).min_w(0.0)
                        .child(text(first.device_name.clone()).font(ty::BODY_M).color(p.text))
                        .child(text(format!("{} · {}", fmt::platform_label(&first.platform), tf("seen {when}", &[("when", &fmt::time_ago(Some(first.last_seen), s.now))]))).font(ty::SMALL).color(p.text3)),
                ),
        );
        for src in srcs {
            let (label, tone) = match src.mode {
                SyncMode::Sync => (t("Sync"), p.ok),
                SyncMode::Backup => (t("Backup only"), p.info),
                SyncMode::Off => (t("Off"), p.text3),
            };
            dev = dev.child(
                col().ml(42.0).px(12.0).py(10.0).gap(6.0).radius(10.0).fill(p.surface2).border(1.0, p.border).min_w(0.0)
                    .child(
                        row().gap(8.0).center_y()
                            .child(text(src.label.clone()).font(ty::SMALL_M).color(p.text).grow(1.0).truncate())
                            .child(ui::badge(p, &label, Some(tone), None)),
                    )
                    .child(text(src.root.clone()).font(ty::MONO).color(p.text3).truncate_head()),
            );
        }
        out = out.child(dev);
    }
    out
}

fn hint(p: &Pal) -> El {
    ui::card(p).padding(20.0).gap(6.0)
        .child(text(t("One game, one save")).font(ty::BODY_M).color(p.text))
        .child(
            ui::para(t("All places that hold this game (emulators, recomps, Steam, Hydra and your other devices) share one save and one history. Duplicates can be merged in the web console."), ty::SMALL, p.text2),
        )
}
