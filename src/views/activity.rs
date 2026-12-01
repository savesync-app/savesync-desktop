//! Activity: uploads, downloads, conflicts and restores across all devices.

use super::{page, page_head};
use crate::ui::{self, ty, Pal};
use crate::i18n::{msg, t};
use crate::{fmt, Page, State};
use rune::{col, row, text, El};

pub fn view(s: &State, p: &Pal) -> El {
    let mut out = page(p).child(page_head(p, &t("Activity"), &t("Every upload, download, conflict and restore across your devices.")));
    if s.activity.is_empty() {
        return out.child(ui::para(t("Nothing happened yet. As soon as a device syncs, you will see it here."), ty::BODY, p.text2));
    }
    let mut list = ui::card(p).padding(6.0);
    for a in s.activity.iter().take(150) {
        let (icon, color) = match a.kind.as_str() {
            "upload" | "new" => ("up", p.accent),
            "download" => ("down", p.ok),
            "conflict" => ("alert", p.warn),
            "restore" | "merge" => ("restore", p.info),
            "delete" => ("trash", p.danger),
            "pair" => ("monitor", p.text2),
            _ => ("spark", p.text2),
        };
        let mut texts = col().grow(1.0).min_w(0.0);
        if let Some(t) = &a.game_title {
            let gid = a.game_id.clone();
            let mut title = text(t.clone()).font(ty::BODY_M).color(p.text);
            if let Some(id) = gid {
                title = title.cursor(rune::Cursor::Pointer).on_press(move |s: &mut State| s.go(Page::Game(id.clone())));
            }
            texts = texts.child(title);
        }
        texts = texts.child(ui::para(msg(&a.message), ty::SMALL, p.text2));
        list = list.child(
            row().key(format!("act-{}", a.id)).px(12.0).py(10.0).gap(12.0).center_y().radius(10.0).hover_fill(p.hover)
                .child(col().size(32.0, 32.0).center().radius(9.0).fill(color.alpha(0.14)).child(ui::icon(icon, 16.0, color)))
                .child(texts)
                .child(text(fmt::time_ago(Some(a.at), s.now)).font(ty::SMALL).color(p.text3)),
        );
    }
    out = out.child(list);
    out
}
