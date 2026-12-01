//! Scrolling works as in Chrome: middle-click autoscroll (Windows and Linux) and a wheel notch
//! that moves a page by Chrome's distance. Driven headless on the real library page.

use crate::{demo, views, State};
use rune::{Env, PointerButton, Runtime, WheelEvent};

/// The library with enough games to scroll.
fn library() -> Runtime<State> {
    let mut s = State::new(None);
    let fill = demo::SCENES.iter().find(|(name, _)| *name == "library").expect("library scene").1;
    fill(&mut s);
    let extra: Vec<_> = (0..3)
        .flat_map(|round| {
            s.games.clone().into_iter().map(move |mut g| {
                g.id = format!("{}-{round}", g.id);
                g
            })
        })
        .collect();
    s.games.extend(extra);
    let mut rt = Runtime::new(s, views::view, (1280.0, 820.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

/// Where the first card is drawn: it moves up as the page scrolls down.
fn top(rt: &Runtime<State>) -> f32 {
    rt.presented("game-hades").expect("first card").0[1]
}

fn run(rt: &mut Runtime<State>, from: f64, seconds: f64) -> f64 {
    let frames = (seconds * 60.0) as usize;
    for i in 1..=frames {
        rt.frame(from + i as f64 / 60.0);
    }
    from + seconds
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn middle_click_autoscrolls_the_library() {
    let mut rt = library();
    let start = top(&rt);

    // A middle click on the page latches autoscroll; the pointer below the click scrolls down.
    rt.button_down(760.0, 420.0, PointerButton::Middle);
    rt.button_up(760.0, 420.0, PointerButton::Middle);
    rt.frame(0.0);
    rt.pointer_move(760.0, 520.0);
    let t = run(&mut rt, 0.0, 0.5);
    let moved = start - top(&rt);
    assert!(moved > 100.0, "autoscroll moved the page {moved} pt in half a second");

    // Any click stops it.
    rt.button_down(760.0, 520.0, PointerButton::Primary);
    rt.button_up(760.0, 520.0, PointerButton::Primary);
    let t = run(&mut rt, t, 0.1);
    let stopped = top(&rt);
    run(&mut rt, t, 0.5);
    assert!((top(&rt) - stopped).abs() < 0.5, "autoscroll stops on the next click");
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn middle_click_does_not_open_a_game() {
    let mut rt = library();
    let (x, y) = rt.find("game-hades").expect("card");
    rt.button_down(x, y, PointerButton::Middle);
    rt.button_up(x, y, PointerButton::Middle);
    run(&mut rt, 0.0, 0.2);
    assert_eq!(rt.state.page, crate::Page::Library);
}

/// What the window sends for one notch of a mouse wheel scrolled down (120 pt on Linux, the
/// Windows setting times 33.3, as in Chrome).
fn notch(rt: &mut Runtime<State>) {
    rt.pointer_move(760.0, 420.0);
    rt.wheel_event(WheelEvent::new(0.0, -120.0).at(760.0, 420.0).precise(false).notch(true));
}

#[test]
fn a_wheel_notch_eases_like_chrome() {
    let mut rt = library();
    let start = top(&rt);
    notch(&mut rt);
    run(&mut rt, 0.0, 0.05);
    let early = start - top(&rt);
    run(&mut rt, 0.05, 0.4);
    let moved = start - top(&rt);
    assert!((moved - 120.0).abs() < 1.0, "one notch moved the page {moved} pt");
    assert!(early > 0.0 && early < 120.0, "the notch eases ({early} pt after 50 ms)");
}

#[test]
fn quick_notches_add_up() {
    let mut rt = library();
    let start = top(&rt);
    for i in 0..3 {
        notch(&mut rt);
        rt.frame(i as f64 * 0.02);
    }
    run(&mut rt, 0.04, 0.5);
    let moved = start - top(&rt);
    assert!((moved - 360.0).abs() < 1.0, "three quick notches moved the page {moved} pt");
}

#[test]
fn a_touchpad_scrolls_at_once() {
    let mut rt = library();
    let start = top(&rt);
    rt.wheel(760.0, 420.0, -80.0);
    run(&mut rt, 0.0, 1.0 / 60.0);
    assert!((start - top(&rt) - 80.0).abs() < 0.5, "pixel deltas follow the fingers");
}

#[test]
fn scrolling_does_not_rebuild_the_view() {
    let mut rt = library();
    rt.check_live_only(false);
    // The poll hook may commit once a while for relative times; give it its first turn.
    run(&mut rt, 0.0, 0.1);
    let before = rt.stats.commits;
    for i in 0..10 {
        notch(&mut rt);
        rt.frame(0.1 + i as f64 * 0.03);
    }
    run(&mut rt, 0.4, 0.6);
    let commits = rt.stats.commits - before;
    assert_eq!(commits, 0, "a scroll moved the content without running the view ({commits} commits)");
}
