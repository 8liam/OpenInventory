use crate::harness::{PHONE, Screen, Start};
use gpui::{ScrollDelta, ScrollEvent, TestAppContext, point, px};

#[gpui::test]
fn a_wide_window_has_a_sidebar_and_a_narrow_one_has_tabs(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let (items, watchlist) = (screen.at("Items"), screen.at("Watchlist"));
    assert_eq!(items.left(), watchlist.left());
    assert!(items.top() < watchlist.top());
    screen.resize(PHONE);
    let (items, watchlist) = (screen.at("Items"), screen.at("Watchlist"));
    assert!(watchlist.left() > items.left());
    assert!(items.top() > px(PHONE.1 - 60.0), "{items:?}");
}

#[gpui::test]
fn the_breakdown_moves_under_the_holdings_when_there_is_no_room(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    assert_eq!(
        screen.at("Top holdings").top(),
        screen.at("Breakdown").top()
    );
    screen.resize((768.0, 3200.0));
    let (holdings, breakdown) = (screen.at("Top holdings"), screen.at("Breakdown"));
    assert!(breakdown.top() > holdings.bottom());
    assert_eq!(breakdown.left(), holdings.left());
}

#[gpui::test]
fn nothing_important_leaves_a_phones_window(cx: &mut TestAppContext) {
    let start = Start {
        window: PHONE,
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
