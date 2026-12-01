//! The app shell: sidebar, page, toast and confirmation dialog.

mod activity;
mod connect;
mod device;
mod game;
mod library;
mod settings;

use crate::bridge::Cmd;
use crate::i18n::{t, tf};
use crate::ui::{self, ty, Pal, Variant};
use crate::{fmt, ConfirmAction, Page, State, Tone};
use rune::{col, el, row, text, Cx, El, ScrollSpec, SurfaceFit};
use savesync_core::model::Game;
use savesync_core::sync::Phase;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = ui::pal(cx.system_dark());
    let body = if !s.booted {
        col().w_full().h_full().center().fill(p.bg).child(ui::logo(56.0))
    } else if !s.status.paired {
        connect::view(s, &p)
    } else {
        let page = match &s.page {
            Page::Library => library::view(s, &p),
            Page::Game(_) => game::view(s, &p),
            Page::Device => device::view(s, &p),
            Page::Activity => activity::view(s, &p),
            Page::Settings => settings::view(s, &p),
        };
        let main = col()
            .key(format!("page-{}", page_key(&s.page)))
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .h_full()
            .scroll(ScrollSpec { stick_bottom: false })
            .child(page);
        row().w_full().h_full().fill(p.bg).child(sidebar(s, &p)).child(main)
    };
    let mut root = col().w_full().h_full().fill(p.bg).child(body);
    if let Some(t) = &s.toast {
        root = root.child(toast(&p, &t.text, t.tone));
    }
    if let Some(c) = &s.confirm {
        root = root.child(confirm(&p, &c.title, &c.message, &c.confirm, c.danger));
    }
    root
}

fn page_key(p: &Page) -> &str {
    match p {
        Page::Library => "library",
        Page::Game(id) => id,
        Page::Device => "device",
        Page::Activity => "activity",
        Page::Settings => "settings",
    }
}

/// Standard page padding and width.
pub fn page(p: &Pal) -> El {
    let _ = p;
    col().w_full().max_w(1400.0).self_center().pt(32.0).px(40.0).pb(64.0).gap(26.0)
}

pub fn page_head(p: &Pal, title: &str, sub: &str) -> El {
    col().gap(4.0).grow(1.0).min_w(0.0)
        .child(text(title.to_string()).font(ty::H1).color(p.text))
        .child(text(sub.to_string()).font(ty::BODY).color(p.text2))
}

fn sidebar(s: &State, p: &Pal) -> El {
    let nav = [
        (Page::Library, t("Library"), "library"),
        (Page::Device, t("This device"), "device"),
        (Page::Activity, t("Activity"), "activity"),
        (Page::Settings, t("Settings"), "settings"),
    ];
    let mut items = col().gap(2.0);
    for (target, label, icon) in nav {
        let active = match (&s.page, &target) {
            (Page::Game(_), Page::Library) => true,
            (a, b) => a == b,
        };
        let to = target.clone();
        items = items.child(
            row()
                .key(format!("nav-{icon}"))
                .role("link")
                .label(label.as_str())
                .focusable(true)
                .h(38.0)
                .px(12.0)
                .gap(11.0)
                .center_y()
                .radius(10.0)
                .fill(if active { p.accent_soft } else { rune::Color::TRANSPARENT })
                .hover_fill(if active { p.accent_soft } else { p.hover })
                .cursor(rune::Cursor::Pointer)
                .child(ui::icon(icon, 18.0, if active { p.accent } else { p.text2 }))
                .child(text(label).font(ty::BODY_M).color(if active { p.text } else { p.text2 }))
                .on_press(move |s: &mut State| s.go(to.clone())),
        );
    }

    let st = &s.status;
    let (status_text, status_color, status_icon) = match st.phase {
        Phase::Syncing => (st.progress.as_deref().map(crate::i18n::msg).unwrap_or_else(|| t("Syncing…")), p.accent, "sync"),
        Phase::Offline => (t("Server not reachable"), p.danger, "alert"),
        Phase::Paused => (t("Sync paused"), p.warn, "pause"),
        Phase::Error => (st.last_error.as_deref().map(crate::i18n::msg).unwrap_or_else(|| t("Sync failed")), p.danger, "alert"),
        _ => (
            match st.last_run {
                Some(at) => tf("Synced {when}", &[("when", &fmt::time_ago(Some(at), s.now))]),
                None => t("Waiting for first sync"),
            },
            p.ok,
            "check",
        ),
    };
    let syncing = st.phase == Phase::Syncing;
    let sync_card = col()
        .padding(12.0)
        .gap(10.0)
        .radius(ui::R)
        .fill(p.surface)
        .border(1.0, p.border)
        .child(
            row().gap(8.0).center_y()
                .child(ui::icon(status_icon, 16.0, status_color))
                // Two lines: "Synced 2 minutes ago" is longer in most languages.
                .child(text(status_text).font(ty::SMALL).color(p.text2).max_lines(2).grow(1.0)),
        )
        .child(
            ui::button(p, "sync-now", &if syncing { t("Syncing…") } else { t("Sync now") }, Variant::Secondary)
                .w_full()
                .h(32.0)
                .on_press(|s: &mut State| s.sync(None)),
        );

    let server = st.server_name.clone().unwrap_or_else(|| "SaveSync".into());
    col()
        .key("sidebar")
        .w(236.0)
        .h_full()
        .pt(22.0)
        .px(14.0)
        .pb(16.0)
        .gap(8.0)
        .fill(p.sidebar)
        .border(1.0, p.border)
        .child(
            row().gap(11.0).center_y().px(8.0).pb(16.0)
                .child(ui::logo(30.0))
                .child(
                    col()
                        .child(text("SaveSync").font(ty::H2).color(p.text))
                        .child(text(server).font(ty::SMALL).color(p.text3).truncate()),
                ),
        )
        .child(items)
        .child(el().grow(1.0))
        .child(sync_card)
        .child(text(format!("{} · v{}", s.status.device_name, env!("CARGO_PKG_VERSION"))).font(ty::SMALL).color(p.text3).px(6.0).truncate())
}

fn toast(p: &Pal, msg: &str, tone: Tone) -> El {
    let (icon, color) = match tone {
        Tone::Ok => ("check", p.ok),
        Tone::Info => ("spark", p.info),
        Tone::Danger => ("alert", p.danger),
    };
    let pill = row()
        .key("toast")
        .max_w(420.0)
        .px(14.0)
        .py(12.0)
        .gap(10.0)
        .center_y()
        .radius(ui::R)
        .fill(p.surface2)
        .border(1.0, p.border_strong)
        .shadow(18.0, 40.0, p.shadow)
        .transition(rune::Transition::opacity())
        .child(ui::icon(icon, 18.0, color))
        .child(col().grow(1.0).min_w(0.0).child(ui::para(msg, ty::BODY_M, p.text)))
        .child(
            el().key("toast-x").padding(4.0).radius(6.0).hover_fill(p.hover).cursor(rune::Cursor::Pointer)
                .child(ui::icon("x", 14.0, p.text3))
                .on_press(|s: &mut State| s.toast = None),
        );
    row().pin(None, None, Some(20.0), Some(20.0)).child(pill)
}

fn confirm(p: &Pal, title: &str, message: &str, label: &str, danger: bool) -> El {
    let dialog = col()
        .key("confirm")
        .w(440.0)
        .radius(ui::R_LG)
        .fill(p.surface)
        .border(1.0, p.border_strong)
        .shadow(30.0, 80.0, p.shadow)
        .child(
            col().padding(22.0).gap(10.0)
                .child(text(title.to_string()).font(ty::H2).color(p.text))
                .child(ui::para(message, ty::BODY, p.text2)),
        )
        .child(
            row().px(22.0).py(14.0).gap(10.0).justify_end().fill(p.surface2)
                .child(ui::button(p, "confirm-cancel", &t("Cancel"), Variant::Ghost).on_press(|s: &mut State| s.confirm = None))
                .child(
                    ui::button(p, "confirm-ok", label, if danger { Variant::Danger } else { Variant::Primary })
                        .on_press(|s: &mut State| run_confirm(s)),
                ),
        );
    col()
        .key("confirm-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .fill(rune::Color::BLACK.alpha(0.55))
        .transition(rune::Transition::opacity())
        .on_press(|s: &mut State| s.confirm = None)
        .child(dialog.on_press(|_: &mut State| {}))
}

fn run_confirm(s: &mut State) {
    let Some(c) = s.confirm.take() else { return };
    match c.action {
        ConfirmAction::Restore(g, snap) => s.send(Cmd::Restore(g, snap)),
        ConfirmAction::DeleteSnapshot(g, snap) => s.send(Cmd::DeleteSnapshot(g, snap)),
        ConfirmAction::Unpair => s.send(Cmd::Unpair),
    }
}

/// A game's cover. Portrait art fills the card; square eShop icons and landscape box art
/// (SNES, N64, …) sit on a blurred copy of themselves; games without any art get a designed
/// poster with their title. Same rules as the web console.
pub fn cover(s: &State, p: &Pal, game: &Game, radius: f32) -> El {
    let (a, b) = ui::placeholder_colors(&game.title);
    let base = el()
        .w_full()
        .aspect_ratio(2.0 / 3.0)
        .radius(radius)
        .linear_gradient(2.8, [(0.0, a), (1.0, b)])
        .border(1.0, p.border);
    let full = || el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
    let Some(img) = s.covers.get(&game.id).filter(|i| i.is_ready()) else { return poster(base, game) };
    let ratio = img.size().map(|[w, h]| w as f32 / h.max(1) as f32).unwrap_or(0.66);
    if ratio <= 0.8 {
        return base.pixels_fit(img.pixels(), SurfaceFit::Fill);
    }
    let backdrop = full().radius(radius).opacity(0.5).blur(18.0).pixels_fit(img.pixels(), SurfaceFit::Fill);
    let art = if ratio < 1.15 {
        col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().padding(18.0)
            .child(el().w_full().aspect_ratio(1.0).radius(12.0).shadow(10.0, 24.0, rune::Color::BLACK.alpha(0.45)).pixels_fit(img.pixels(), SurfaceFit::Fit))
    } else {
        col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().px(10.0)
            .child(el().w_full().aspect_ratio(ratio).radius(4.0).shadow(14.0, 30.0, rune::Color::BLACK.alpha(0.55)).pixels_fit(img.pixels(), SurfaceFit::Fill))
    };
    base.child(backdrop).child(art)
}

/// No art anywhere: a poster with the system and the full title.
fn poster(base: El, game: &Game) -> El {
    let white = rune::Color::WHITE;
    base.child(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radial_gradient([0.2, 0.0], [300.0, 220.0], [(0.0, white.alpha(0.16)), (1.0, white.alpha(0.0))]),
    )
    .child(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .linear_gradient(3.14159, [(0.0, rune::Color::BLACK.alpha(0.0)), (0.45, rune::Color::BLACK.alpha(0.0)), (1.0, rune::Color::BLACK.alpha(0.45))]),
    )
    .child(
        col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).padding(15.0).justify_between()
            .child(
                row().self_start().px(9.0).py(3.0).gap(6.0).center_y().radius(99.0).fill(rune::Color::BLACK.alpha(0.28))
                    .child(el().size(7.0, 7.0).radius(3.5).fill(ui::system_color(&game.system)))
                    .child(text(ui::system_short(&game.system).to_uppercase()).font(ty::CAPS).color(white)),
            )
            .child(text(game.title.clone()).font(rune::tok::TextStyle::new(21.0, 780.0)).color(white).w_full().wrap().max_lines(5)),
    )
}
