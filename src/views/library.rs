//! Library: every game on the server as a cover grid, like RecompLauncher's catalogue.

use super::{cover, page, page_head};
use crate::ui::{self, ty, Pal, Variant};
use crate::i18n::{t, tf, tn};
use crate::{fmt, Page, State};
use rune::{col, el, row, text, El};
use savesync_core::model::Game;
use savesync_core::sync::{Phase, SourceState};

pub fn view(s: &State, p: &Pal) -> El {
    let total: u64 = s.games.iter().map(|g| g.head_size).sum();
    let devices = {
        let mut d: Vec<&str> = s.games.iter().flat_map(|g| g.sources.iter().map(|x| x.device_id.as_str())).collect();
        d.sort();
        d.dedup();
        d.len()
    };
    let sub = format!(
        "{} · {} · {}",
        tn(s.games.len() as u64, "{n} game", "{n} games"),
        tf("{size} of saves", &[("size", &fmt::bytes(total))]),
        tn(devices as u64, "{n} device", "{n} devices")
    );

    let search = row().w(240.0).gap(8.0).center_y().child(ui::input(p, &s.search, "search", &t("Search games")).on_edit(|s: &mut State| &mut s.search));
    let sort = ui::segmented::<State>(p, "sort", s.sort, &[("recent", t("Recent")), ("name", t("A–Z")), ("size", t("Size"))], |v| {
        Box::new(move |s: &mut State, _| s.sort = v)
    });
    let syncing = s.status.phase == Phase::Syncing;
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(page_head(p, &t("Library"), &sub))
        .child(search)
        .child(sort)
        .child(
            ui::button(p, "lib-sync", &if syncing { t("Syncing…") } else { t("Sync now") }, Variant::Primary)
                .on_press(|s: &mut State| s.sync(None)),
        );

    let mut out = page(p).child(head);

    if s.status.phase == Phase::Offline {
        out = out.child(banner(p.warn, &t("The server is not reachable. Saves sync as soon as it is back.")));
    } else if let (Phase::Error, Some(e)) = (s.status.phase, &s.status.last_error) {
        out = out.child(banner(p.danger, &crate::i18n::msg(e)));
    }

    // System filter chips.
    let mut systems: Vec<&str> = s.games.iter().map(|g| g.system.as_str()).collect();
    systems.sort();
    systems.dedup();
    if systems.len() > 1 {
        let mut chips = row().gap(8.0).flex_wrap().child(chip(p, "all", &t("All"), s.games.len(), None, s.system_filter == "all"));
        for sys in systems {
            let n = s.games.iter().filter(|g| g.system == sys).count();
            chips = chips.child(chip(p, sys, ui::system_short(sys), n, Some(ui::system_color(sys)), s.system_filter == sys));
        }
        out = out.child(chips);
    }

    let games = filtered(s);
    if !s.games_loaded {
        let mut grid = col().w_full().auto_fill_columns(168.0).gaps(28.0, 22.0);
        for i in 0..12 {
            grid = grid.child(el().key(format!("sk-{i}")).w_full().aspect_ratio(2.0 / 3.0).radius(ui::R).fill(p.surface));
        }
        return out.child(grid);
    }
    if s.games.is_empty() {
        return out.child(empty(p, syncing));
    }
    if games.is_empty() {
        return out.child(text(tf("No game matches “{query}”.", &[("query", &s.search.text)])).font(ty::BODY).color(p.text2));
    }
    let mut grid = col().key("grid").w_full().auto_fill_columns(168.0).gaps(28.0, 22.0);
    for g in games {
        grid = grid.child(card(s, p, g));
    }
    out.child(grid)
}

fn filtered(s: &State) -> Vec<&Game> {
    let q = s.search.text.trim().to_lowercase();
    let mut list: Vec<&Game> = s
        .games
        .iter()
        .filter(|g| s.system_filter == "all" || g.system == s.system_filter)
        .filter(|g| q.is_empty() || g.title.to_lowercase().contains(&q) || g.keys.iter().any(|k| k.contains(&q)))
        .collect();
    match s.sort {
        "name" => list.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        "size" => list.sort_by(|a, b| b.head_size.cmp(&a.head_size)),
        _ => list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
    }
    list
}

fn chip(p: &Pal, value: &str, label: &str, n: usize, dot: Option<rune::Color>, active: bool) -> El {
    let v = value.to_string();
    let mut c = row()
        .key(format!("chip-{value}"))
        .role("button")
        .label(label)
        .h(32.0)
        .px(12.0)
        .gap(7.0)
        .center_y()
        .radius(16.0)
        .fill(if active { p.accent_soft } else { p.surface })
        .border(1.0, if active { rune::Color::TRANSPARENT } else { p.border })
        .hover_fill(if active { p.accent_soft } else { p.surface2 })
        .cursor(rune::Cursor::Pointer)
        .on_press(move |s: &mut State| s.system_filter = v.clone());
    if let Some(d) = dot {
        c = c.child(el().size(8.0, 8.0).radius(4.0).fill(d));
    }
    c.child(text(label.to_string()).font(ty::SMALL_M).color(if active { p.text } else { p.text2 }))
        .child(text(n.to_string()).font(ty::SMALL).color(p.text3))
}

fn card(s: &State, p: &Pal, g: &Game) -> El {
    let id = g.id.clone();
    let devices = {
        let mut d: Vec<&str> = g.sources.iter().map(|x| x.device_id.as_str()).collect();
        d.sort();
        d.dedup();
        d.len()
    };
    // This device's state for the game (dot in the corner).
    let local: Vec<_> = s.status.sources.iter().filter(|x| x.game_id.as_deref() == Some(g.id.as_str())).collect();
    let dot = if local.is_empty() {
        None
    } else if local.iter().any(|x| x.state == SourceState::Error) {
        Some(p.danger)
    } else if local.iter().any(|x| x.state == SourceState::Conflict) {
        Some(p.warn)
    } else if local.iter().any(|x| x.state == SourceState::Behind) {
        Some(p.info)
    } else {
        Some(p.ok)
    };

    let mut art = col().w_full().radius(ui::R).shadow(12.0, 28.0, p.shadow.alpha(0.7)).child(cover(s, p, g, ui::R));
    if let Some(d) = dot {
        art = art.child(el().pin(None, None, Some(10.0), Some(10.0)).size(10.0, 10.0).radius(5.0).fill(d).border(2.0, rune::Color::BLACK.alpha(0.35)));
    }
    if devices > 1 {
        art = art.child(
            row().pin(None, Some(7.0), Some(7.0), None).px(7.0).py(2.0).gap(4.0).center_y().radius(99.0).fill(rune::Color::BLACK.alpha(0.55))
                .child(ui::icon("monitor", 11.0, rune::Color::WHITE))
                .child(text(devices.to_string()).font(ty::SMALL_M).color(rune::Color::WHITE)),
        );
    }
    col()
        .key(format!("game-{}", g.id))
        .role("link")
        .label(g.title.clone())
        .focusable(true)
        .gap(10.0)
        .min_w(0.0)
        .cursor(rune::Cursor::Pointer)
        .press_scale(0.98)
        .on_press(move |s: &mut State| s.go(Page::Game(id.clone())))
        .child(art)
        .child(
            col().px(2.0).gap(3.0).min_w(0.0)
                .child(text(g.title.clone()).font(ty::BODY_M).color(p.text).max_lines(2))
                .child(
                    row().gap(6.0).center_y()
                        .child(el().size(7.0, 7.0).radius(3.5).fill(ui::system_color(&g.system)))
                        .child(text(ui::system_short(&g.system)).font(ty::SMALL).color(p.text3))
                        .child(text("·").font(ty::SMALL).color(p.text3))
                        .child(text(fmt::time_ago(Some(g.updated_at), s.now)).font(ty::SMALL).color(p.text3)),
                ),
        )
}

fn banner(color: rune::Color, msg: &str) -> El {
    row().w_full().px(16.0).py(12.0).gap(10.0).center_y().radius(ui::R).fill(color.alpha(0.14))
        .child(ui::icon("alert", 18.0, color))
        .child(col().grow(1.0).min_w(0.0).child(ui::para(msg, ty::BODY_M, color)))
}

fn empty(p: &Pal, syncing: bool) -> El {
    col()
        .w_full()
        .py(56.0)
        .px(24.0)
        .gap(10.0)
        .center()
        .radius(ui::R_LG)
        .border(1.0, p.border_strong)
        .child(col().size(56.0, 56.0).center().radius(16.0).fill(p.accent_soft).child(ui::icon("gamepad", 26.0, p.accent)))
        .child(text(if syncing { t("Looking for saves…") } else { t("No saves found yet") }).font(ty::H2).color(p.text))
        .child(
            col().w_full().max_w(460.0).child(ui::para(t("SaveSync finds Steam, Eden, Lichii, Ryujinx, Hydra, AnkerGames, recomps and RetroArch saves on its own. Anything else can be added as a folder."), ty::BODY, p.text2)),
        )
        .child(ui::button(p, "empty-add", &t("Add a folder"), Variant::Secondary).on_press(|s: &mut State| s.go(Page::Device)))
}
