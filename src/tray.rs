//! The tray icon: SaveSync's logo, its arrows turning while it syncs. In color, or in one color
//! (white or black) for a panel where the colored tile stands out.

use rune::{Tray, TrayIcon};
use std::collections::HashMap;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Style {
    #[default]
    Color,
    White,
    Black,
}

impl Style {
    /// From the setting: `white`, `black`, else color.
    pub fn from_setting(value: Option<&str>) -> Self {
        match value {
            Some("white") => Style::White,
            Some("black") => Style::Black,
            _ => Style::Color,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Look {
    style: Style,
    syncing: bool,
}

static LOOK: Mutex<Look> = Mutex::new(Look { style: Style::Color, syncing: false });
static CHANGED: Condvar = Condvar::new();
static TRAY: Mutex<Option<Tray>> = Mutex::new(None);

/// Half a turn: after 180° the arrows look as at the start.
const FRAMES: usize = 16;
const FRAME: Duration = Duration::from_millis(70);
const SIZE: u32 = 64;

pub fn set_syncing(on: bool) {
    update(|l| l.syncing = on);
}

pub fn set_style(style: Style) {
    update(|l| l.style = style);
}

fn update(change: impl FnOnce(&mut Look)) {
    let mut look = LOOK.lock().unwrap_or_else(|e| e.into_inner());
    let before = *look;
    change(&mut look);
    if *look != before {
        CHANGED.notify_all();
    }
}

/// Keeps the tray and turns its arrows while SaveSync syncs.
pub fn run(tray: Tray) {
    *TRAY.lock().unwrap_or_else(|e| e.into_inner()) = Some(tray);
    std::thread::Builder::new().name("tray-icon".into()).spawn(animate).ok();
}

/// Takes the icon out of the tray.
pub fn stop() {
    TRAY.lock().unwrap_or_else(|e| e.into_inner()).take();
}

fn animate() {
    let mut cache: HashMap<(Style, usize), TrayIcon> = HashMap::new();
    let mut shown = (LOOK.lock().unwrap_or_else(|e| e.into_inner()).style, 0);
    let mut frame = 0;
    loop {
        let look = *LOOK.lock().unwrap_or_else(|e| e.into_inner());
        // A sync that ends finishes the turn, so the arrows stop where they started.
        if look.syncing || frame != 0 {
            frame = (frame + 1) % FRAMES;
        }
        if shown != (look.style, frame) {
            let icon = cache.entry((look.style, frame)).or_insert_with(|| icon(look.style, frame)).clone();
            match TRAY.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                Some(tray) => drop(tray.set_icon(icon)),
                None => return,
            }
            shown = (look.style, frame);
        }
        let guard = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        if look.syncing || frame != 0 {
            drop(CHANGED.wait_timeout(guard, FRAME));
        } else {
            drop(CHANGED.wait_while(guard, |l| *l == look));
        }
    }
}

/// The logo in `style`, its arrows turned by `frame` of half a turn.
pub fn icon(style: Style, frame: usize) -> TrayIcon {
    // macOS tints a one-color icon for light and dark menu bars itself.
    TrayIcon::rgba(SIZE, SIZE, pixels(style, frame)).template(style != Style::Color)
}

/// Straight RGBA rows of the icon. The paths are the ones of `res/logo.svg`; one color has no
/// tile, so the glyph is larger.
fn pixels(style: Style, frame: usize) -> Vec<u8> {
    let angle = 180.0 * frame as f32 / FRAMES as f32;
    let (tile, fg, scale) = match style {
        Style::Color => (
            r##"<defs><linearGradient id="g" x1="6" y1="4" x2="60" y2="62" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#8b7bff"/><stop offset="1" stop-color="#2dd4bf"/></linearGradient></defs><rect width="64" height="64" rx="16" fill="url(#g)"/>"##,
            "#fff",
            1.0,
        ),
        Style::White => ("", "#fff", 1.45),
        Style::Black => ("", "#000", 1.45),
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">{tile}
<g transform="translate(32 32) scale({scale}) translate(-32 -32)">
<g transform="rotate({angle} 32 32) translate(12 12) scale(1.6667)" fill="none" stroke="{fg}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round">
<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/>
<path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/></g>
<rect x="27.17" y="27.17" width="9.67" height="9.67" rx="2.17" fill="{fg}"/></g></svg>"#
    );
    let mut pixels = vec![0; (SIZE * SIZE * 4) as usize];
    if let (Ok(tree), Some(mut pixmap)) = (resvg::usvg::Tree::from_str(&svg, &Default::default()), resvg::tiny_skia::Pixmap::new(SIZE, SIZE)) {
        let k = SIZE as f32 / 64.0;
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(k, k), &mut pixmap.as_mut());
        // The tray takes straight alpha, tiny-skia gives it premultiplied.
        for (out, p) in pixels.chunks_exact_mut(4).zip(pixmap.pixels()) {
            let c = p.demultiply();
            out.copy_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(px: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SIZE + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    }

    #[test]
    fn the_logo_in_each_style() {
        let color = pixels(Style::Color, 0);
        assert_eq!(at(&color, 0, 0)[3], 0, "round corner");
        assert_eq!(at(&color, 32, 32), [255, 255, 255, 255], "white square in the middle");
        assert_eq!(at(&color, 32, 8)[3], 255, "the tile");
        for (style, rgb) in [(Style::White, 255), (Style::Black, 0)] {
            let px = pixels(style, 0);
            assert_eq!(at(&px, 32, 32), [rgb, rgb, rgb, 255], "{style:?}: the square");
            assert_eq!(at(&px, 0, 0)[3], 0, "{style:?}: no tile");
            assert!(px.chunks_exact(4).all(|p| p[3] == 0 || p[..3] == [rgb; 3]), "{style:?}: one color");
        }
    }

    /// The arrows turn, and half a turn later look as at the start, so the loop has no jump.
    #[test]
    fn the_turn_loops_without_a_jump() {
        // Alpha only: the color is white wherever there is any.
        let diff = |a: &[u8], b: &[u8]| a.chunks_exact(4).zip(b.chunks_exact(4)).map(|(x, y)| x[3].abs_diff(y[3])).max().unwrap_or(0);
        let start = pixels(Style::White, 0);
        assert!(diff(&start, &pixels(Style::White, FRAMES / 4)) > 200);
        assert!(diff(&start, &pixels(Style::White, FRAMES)) < 40);
    }
}
