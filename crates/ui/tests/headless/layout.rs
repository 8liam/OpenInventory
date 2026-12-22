use crate::harness::{NARROW, Screen, Start};
use gpui::{ScrollDelta, ScrollEvent, TestAppContext, point, px};

#[gpui::test]
fn a_wide_window_has_a_sidebar_and_a_narrow_one_has_tabs(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    // Not "Items", which the split of the total says too.
    let (cases, watchlist) = (screen.at("Cases"), screen.at("Watchlist"));
    assert_eq!(cases.left(), watchlist.left());
    assert!(cases.top() < watchlist.top());
    screen.resize(NARROW);
    let (cases, watchlist) = (screen.at("Cases"), screen.at("Watchlist"));
    assert!(watchlist.left() > cases.left());
    assert!(cases.top() > px(NARROW.1 - 60.0), "{cases:?}");
}

#[gpui::test]
fn the_breakdown_moves_under_the_holdings_when_there_is_no_room(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let (holdings, breakdown) = (screen.at("Top holdings"), screen.at("Breakdown"));
    assert!(breakdown.left() > holdings.right());
    assert!(breakdown.top() < holdings.bottom());
    screen.resize((768.0, 3200.0));
    let (holdings, breakdown) = (screen.at("Top holdings"), screen.at("Breakdown"));
    assert!(breakdown.top() > holdings.bottom());
    assert_eq!(breakdown.left(), holdings.left());
}

#[gpui::test]
fn nothing_important_leaves_a_narrow_window(cx: &mut TestAppContext) {
    let start = Start {
        window: NARROW,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    for text in [
        "$244,190.08",
        "Refresh",
        "All time",
        "Nov 18, 2026",
        "$149,108.20",
        "Settings",
    ] {
        let bounds = screen.at(text);
        let inside = bounds.left() >= px(0.0) && bounds.right() <= px(390.0);
        assert!(inside, "{text}: {bounds:?}");
    }
}

#[gpui::test]
fn the_page_scrolls_under_its_header(cx: &mut TestAppContext) {
    let start = Start {
        window: (390.0, 844.0),
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let (title, total) = (screen.at("Refresh").top(), screen.at("$244,190.08").top());
    screen.cx.simulate_event(ScrollEvent {
        position: point(px(200.0), px(500.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-120.0))),
        ..ScrollEvent::default()
    });
    screen.settle();
    assert_eq!(screen.at("$244,190.08").top(), total - px(120.0));
    assert_eq!(screen.at("Refresh").top(), title);
}

/// On a Mac the title bar is transparent, so the page has to leave room for the window's buttons.
#[cfg(target_os = "macos")]
#[gpui::test]
fn the_windows_buttons_cover_nothing(cx: &mut TestAppContext) {
    // Three buttons from 16px on, with their bottom edge at about 30px.
    const BUTTONS: gpui::Point<gpui::Pixels> = point(px(76.0), px(32.0));
    let mut screen = Screen::open(&Start::default(), cx);
    assert!(screen.at("OpenInventory").top() > BUTTONS.y);
    screen.resize(NARROW);
    // The logo's drawing is before its name.
    let (name, account) = (screen.at("OpenInventory"), screen.at("Parity Main"));
    assert!(name.left() - px(32.0) > BUTTONS.x, "{name:?}");
    assert!(account.left() > name.right(), "{account:?}");
    assert!(account.right() < px(NARROW.0), "{account:?}");
}
