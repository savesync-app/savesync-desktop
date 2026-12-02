//! SaveSync's design tokens and small building blocks, drawn with Rune primitives.
//! Colours and type match the web console (savesync repo, `web/src/app.css`), so both look the same.

use rune::color::{hex, Color};
use rune::tok::TextStyle;
use rune::{col, el, row, text, El};

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub surface2: Color,
    pub surface3: Color,
    pub hover: Color,
    pub press: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_soft: Color,
    pub teal: Color,
    pub ok: Color,
    pub warn: Color,
    pub danger: Color,
    pub info: Color,
    pub shadow: Color,
}

fn c(s: &str) -> Color {
    hex(s).unwrap_or(Color::BLACK)
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            dark,
            bg: c("#0b0d12"),
            sidebar: c("#0e1118"),
            surface: c("#12151d"),
            surface2: c("#181c26"),
            surface3: c("#202533"),
            hover: c("#ffffff").alpha(0.045),
            press: c("#ffffff").alpha(0.08),
            border: c("#ffffff").alpha(0.07),
            border_strong: c("#ffffff").alpha(0.13),
            text: c("#eef0f6"),
            text2: c("#a9b0c0"),
            text3: c("#6e7689"),
            accent: c("#7c6cff"),
            accent_hover: c("#8f82ff"),
            accent_soft: c("#7c6cff").alpha(0.16),
            teal: c("#2dd4bf"),
            ok: c("#34d399"),
            warn: c("#fbbf24"),
            danger: c("#f87171"),
            info: c("#60a5fa"),
            shadow: c("#000000").alpha(0.55),
        }
    } else {
        Pal {
            dark,
            bg: c("#f5f6fa"),
            sidebar: c("#ffffff"),
            surface: c("#ffffff"),
            surface2: c("#f3f4f8"),
            surface3: c("#e9ebf2"),
            hover: c("#0f1428").alpha(0.045),
            press: c("#0f1428").alpha(0.08),
            border: c("#0f1428").alpha(0.08),
            border_strong: c("#0f1428").alpha(0.15),
            text: c("#141824"),
            text2: c("#4b5366"),
            text3: c("#8a91a3"),
            accent: c("#6253f5"),
            accent_hover: c("#5243e8"),
            accent_soft: c("#6253f5").alpha(0.11),
            teal: c("#14b8a6"),
            ok: c("#059669"),
            warn: c("#b45309"),
            danger: c("#dc2626"),
            info: c("#2563eb"),
            shadow: c("#141828").alpha(0.18),
        }
    }
}

pub mod ty {
    use super::TextStyle;
    pub const H1: TextStyle = TextStyle::new(26.0, 650.0);
    pub const HERO: TextStyle = TextStyle::new(32.0, 680.0);
    pub const H2: TextStyle = TextStyle::new(16.0, 640.0);
    pub const BODY: TextStyle = TextStyle::new(13.5, 420.0);
    pub const BODY_M: TextStyle = TextStyle::new(13.5, 560.0);
    pub const SMALL: TextStyle = TextStyle::new(12.0, 420.0);
    pub const SMALL_M: TextStyle = TextStyle::new(12.0, 580.0);
    pub const CAPS: TextStyle = TextStyle::new(10.5, 680.0);
    pub const STAT: TextStyle = TextStyle::new(19.0, 650.0);
    pub const MONO: TextStyle = TextStyle::new(11.5, 450.0).mono();
}

pub const R_SM: f32 = 9.0;
pub const R: f32 = 13.0;
pub const R_LG: f32 = 18.0;

/// Colour of a game system, same as the web console.
pub fn system_color(system: &str) -> Color {
    c(match system {
        "pc" => "#60a5fa",
        "switch" | "switch2" => "#ff4d5e",
        "n64" => "#34d399",
        "snes" => "#a78bfa",
        "nes" => "#f87171",
        "gba" => "#818cf8",
        "gb" => "#a3e635",
        "x360" => "#84cc16",
        "ps2" => "#3b82f6",
        "psx" => "#9ca3af",
        "nds" => "#94a3b8",
        "3ds" => "#f472b6",
        "gc" => "#8b5cf6",
        "wii" => "#67e8f9",
        "ps3" => "#6366f1",
        "ps4" => "#2563eb",
        "psp" => "#a1a1aa",
        "vita" => "#22d3ee",
        "md" => "#38bdf8",
        "dc" => "#fb923c",
        "saturn" => "#cbd5e1",
        _ => "#fbbf24",
    })
}

pub fn system_short(system: &str) -> &'static str {
    match system {
        "pc" => "PC",
        "switch" => "Switch",
        "switch2" => "Switch 2",
        "n64" => "N64",
        "snes" => "SNES",
        "nes" => "NES",
        "gba" => "GBA",
        "gb" => "GB",
        "nds" => "DS",
        "3ds" => "3DS",
        "gc" => "GameCube",
        "wii" => "Wii",
        "x360" => "Xbox 360",
        "psx" => "PS1",
        "ps2" => "PS2",
        "ps3" => "PS3",
        "psp" => "PSP",
        "vita" => "Vita",
        "ps4" => "PS4",
        "md" => "Mega Drive",
        "dc" => "Dreamcast",
        _ => "Retro",
    }
}

/// A pleasant two-colour gradient for games without a cover, stable per title.
pub fn placeholder_colors(seed: &str) -> (Color, Color) {
    let mut h: u32 = 0;
    for b in seed.bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as u32);
    }
    let a = (h % 360) as f32;
    let b = (a + 40.0 + (h % 60) as f32) % 360.0;
    (rune::color::oklch(0.45, 0.09, a), rune::color::oklch(0.27, 0.07, b))
}

// ---- components ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// A button. Attach `.on_press(..)` / `.on_press_tx(..)` to the result.
pub fn button(p: &Pal, key: &str, label: &str, variant: Variant) -> El {
    let (fill, hover, fg, border) = match variant {
        Variant::Primary => (p.accent, p.accent_hover, Color::WHITE, Color::TRANSPARENT),
        Variant::Secondary => (p.surface2, p.surface3, p.text, p.border_strong),
        Variant::Ghost => (Color::TRANSPARENT, p.hover, p.text2, Color::TRANSPARENT),
        Variant::Danger => (p.danger.alpha(0.14), p.danger.alpha(0.22), p.danger, p.danger.alpha(0.3)),
    };
    let mut b = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(34.0)
        .px(14.0)
        .gap(8.0)
        .center()
        .radius(R_SM)
        .fill(fill)
        .hover_fill(hover)
        .press_scale(0.97)
        .cursor(rune::Cursor::Pointer)
        .child(text(label.to_string()).font(ty::BODY_M).color(fg));
    if border != Color::TRANSPARENT {
        b = b.border(1.0, border);
    }
    if variant == Variant::Primary {
        b = b.shadow(6.0, 18.0, p.accent.alpha(0.35));
    }
    b
}

/// A small pill with an optional coloured dot.
pub fn badge(p: &Pal, label: &str, tone: Option<Color>, dot: Option<Color>) -> El {
    let (fill, fg) = match tone {
        Some(t) => (t.alpha(0.15), t),
        None => (p.surface3, p.text2),
    };
    let mut b = row().h(22.0).px(9.0).gap(6.0).center_y().radius(11.0).fill(fill);
    if let Some(d) = dot {
        b = b.child(el().size(7.0, 7.0).radius(3.5).fill(d));
    }
    b.child(text(label.to_string()).font(ty::SMALL_M).color(fg))
}

/// Segmented control. `options`: (value, label). Handlers are attached by the caller through
/// `on_select`, which builds the press handler for each option.
pub fn segmented<S: 'static>(
    p: &Pal,
    key: &str,
    current: &str,
    options: &[(&'static str, String)],
    on_select: impl Fn(&'static str) -> Box<dyn Fn(&mut S, &mut rune::Tx)>,
) -> El {
    let mut seg = row().key(key).padding(3.0).gap(2.0).radius(10.0).fill(p.surface2).border(1.0, p.border);
    for (value, label) in options {
        let active = *value == current;
        let handler = on_select(value);
        let mut opt = row()
            .key(format!("{key}-{value}"))
            .role("radio")
            .label(label.as_str())
            .checked(active)
            .h(26.0)
            .px(11.0)
            .center()
            .radius(7.0)
            .cursor(rune::Cursor::Pointer)
            .child(text(label.to_string()).font(ty::SMALL_M).color(if active { p.text } else { p.text2 }))
            .on_press_tx(move |s: &mut S, tx: &mut rune::Tx| handler(s, tx));
        if active {
            opt = opt.fill(p.surface).border(1.0, p.border_strong).shadow(1.0, 3.0, p.shadow.alpha(0.25));
        } else {
            opt = opt.hover_fill(p.hover);
        }
        seg = seg.child(opt);
    }
    seg
}

/// A switch with a label and description.
/// An on/off switch. `label` is for screen readers.
pub fn switch(p: &Pal, key: &str, label: &str, on: bool) -> El {
    let knob = el().key(format!("{key}-knob")).size(17.0, 17.0).radius(8.5).fill(Color::WHITE)
        .shadow(1.0, 3.0, c("#000000").alpha(0.35))
        .absolute(if on { 20.0 } else { 3.0 }, 3.0)
        .motion(rune::tok::motion::SNAPPY);
    el()
        .key(format!("{key}-track"))
        .role("switch")
        .label(label)
        .checked(on)
        .focusable(true)
        .size(40.0, 23.0)
        .radius(11.5)
        .fill(if on { p.accent } else { p.surface3 })
        .motion(rune::tok::motion::SNAPPY)
        .cursor(rune::Cursor::Pointer)
        .child(knob)
}

pub fn toggle_row(p: &Pal, key: &str, label: &str, desc: &str, on: bool) -> El {
    let track = switch(p, key, label, on);
    let mut texts = col().grow(1.0).min_w(0.0).gap(2.0).child(text(label.to_string()).font(ty::BODY_M).color(p.text));
    if !desc.is_empty() {
        texts = texts.child(para(desc, ty::SMALL, p.text3));
    }
    row().key(key).w_full().gap(16.0).center_y().cursor(rune::Cursor::Pointer).child(texts).child(track)
}

/// Wrapping paragraph text (plain `text` stays on one line).
pub fn para(s: impl Into<String>, style: TextStyle, color: Color) -> El {
    text(s.into()).font(style).color(color).w_full().wrap()
}

pub fn card(p: &Pal) -> El {
    col().radius(R_LG).fill(p.surface).border(1.0, p.border).shadow(14.0, 34.0, p.shadow.alpha(0.6))
}

pub fn section_title(p: &Pal, title: &str) -> El {
    text(title.to_string()).font(ty::H2).color(p.text)
}

pub fn caps(p: &Pal, label: &str) -> El {
    text(label.to_uppercase()).font(ty::CAPS).color(p.text3)
}

pub fn divider(p: &Pal) -> El {
    el().w_full().h(1.0).fill(p.border)
}

/// The app mark: a gradient tile with sync arrows around a save slot (vector, no image file).
pub fn logo(size: f32) -> El {
    let k = size / 64.0;
    let w = rune::Color::WHITE;
    let cap = rune::LineCap::Round;
    // Lucide's refresh-cw in a 24 grid, drawn into the middle 40/64 of the tile.
    let arrows = rune::Shape::new()
        .view_box(24.0, 24.0)
        .stroke_svg("M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8", 2.3, cap, w)
        .stroke_svg("M21 3v5h-5", 2.3, cap, w)
        .stroke_svg("M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16", 2.3, cap, w)
        .stroke_svg("M8 16H3v5", 2.3, cap, w);
    let inner = 40.0 * k;
    let slot = 9.6 * k;
    el().size(size, size)
        .radius(16.0 * k)
        .linear_gradient(2.4, [(0.0, c("#8b7bff")), (1.0, c("#2dd4bf"))])
        .child(el().absolute(12.0 * k, 12.0 * k).size(inner, inner).shape(arrows))
        .child(el().absolute((size - slot) / 2.0, (size - slot) / 2.0).size(slot, slot).radius(2.2 * k).fill(w))
}

/// Lucide icons (the same set the web console uses), drawn as Rune vector shapes.
pub fn icon(name: &str, size: f32, color: Color) -> El {
    let paths: &[&str] = match name {
        "library" => &[
            "M4 3h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
            "M15 3h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
            "M15 14h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-5a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1z",
            "M4 14h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1z",
        ],
        "device" => &[
            "M22 12H2",
            "M5.45 5.11L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z",
            "M6 16h.01",
            "M10 16h.01",
        ],
        "activity" => &["M22 12h-4l-3 9L9 3l-3 9H2"],
        "settings" => &["M21 4h-7", "M10 4H3", "M21 12h-9", "M8 12H3", "M21 20h-5", "M12 20H3", "M14 2v4", "M8 10v4", "M16 18v4"],
        "sync" => &[
            "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",
            "M21 3v5h-5",
            "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",
            "M8 16H3v5",
        ],
        "download" => &["M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "M7 10l5 5 5-5", "M12 15V3"],
        "restore" => &["M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8", "M3 3v5h5"],
        "trash" => &["M3 6h18", "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6", "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"],
        "pin" => &[
            "M12 17v5",
            "M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z",
        ],
        "folder" => &["M6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"],
        "folder-plus" => &[
            "M12 10v6",
            "M9 13h6",
            "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z",
        ],
        "back" => &["M12 19l-7-7 7-7", "M19 12H5"],
        "check" => &["M20 6 9 17l-5-5"],
        "alert" => &["M21.73 18l-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3", "M12 9v4", "M12 17h.01"],
        "x" => &["M18 6 6 18", "M6 6l12 12"],
        "up" => &["M12 19V5", "M5 12l7-7 7 7"],
        "down" => &["M12 5v14", "M19 12l-7 7-7-7"],
        "monitor" => &["M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z", "M8 21h8", "M12 17v4"],
        "gamepad" => &[
            "M6 11h4",
            "M8 9v4",
            "M15 12h.01",
            "M18 10h.01",
            "M17.32 5H6.68a4 4 0 0 0-3.98 3.59C2.6 9.42 2 14.46 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.41-1.41A2 2 0 0 1 9.83 16h4.34a2 2 0 0 1 1.41.59L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.55-.6-6.58-.69-7.26A4 4 0 0 0 17.32 5z",
        ],
        "search" => &["M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0z", "M21 21l-4.3-4.3"],
        "pause" => &["M7 4h3v16H7z", "M14 4h3v16h-3z"],
        "spark" => &["M12 3l1.9 5.8L20 10l-6.1 1.2L12 17l-1.9-5.8L4 10l6.1-1.2z"],
        "external" => &["M15 3h6v6", "M10 14 21 3", "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"],
        "unplug" => &["M19 5l3-3", "M2 22l3-3", "M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4z", "M7.5 13.5 10 11", "M10.5 16.5 13 14", "M12 6l6 6 2.3-2.3a2.4 2.4 0 0 0 0-3.4l-2.6-2.6a2.4 2.4 0 0 0-3.4 0z"],
        _ => &["M12 12h.01"],
    };
    let mut shape = rune::Shape::new().view_box(24.0, 24.0);
    for d in paths {
        shape = shape.stroke_svg(d, 2.0, rune::LineCap::Round, color);
    }
    el().size(size, size).shape(shape)
}

/// Text field with SaveSync styling.
pub fn input(p: &Pal, edit: &rune::TextEdit, key: &str, placeholder: &str) -> El {
    rune::text_input(edit, ty::BODY)
        .key(key)
        .label(placeholder)
        .placeholder(placeholder, p.text3)
        .color(p.text)
        .single_line()
        .w_full()
        .h(38.0)
        .px(12.0)
        .align_y(rune::Align::Center)
        .radius(R_SM)
        .fill(p.surface2)
        .border(1.0, p.border_strong)
        .focus_border(p.accent)
}
