//! The Cases page: every kind of opening, and reading the history from Steam.

use crate::harness::{Answers, MAIN, NARROW, Rule, Screen, Start};
use gpui::{TestAppContext, point, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::cases::types::{CasesResponse, HistorySyncState};
use oi_ui::platform::RequestError;
use oi_ui::state::Route;
use std::time::Duration;

const CASES: &str = "/api/cases";
const SYNC: &str = "/api/cases/sync";
const BUTTON: &str = "Sync history";
const SYNCED: &str = "Last synced 11/18/2026, 9:25:00 AM";
const EMPTY: &str = "No case openings found in your history yet.";
const EMPTY_OTHER: &str = "No events found for this category in your history yet.";
const EXPLAINER: &str = "Why “Up to” and “Unknown rarity”?";
const MONTHS: &str = "View monthly counts";

/// Between two looks at a running sync, with the moment a refetch waits.
const POLL: Duration = Duration::from_millis(3200);

fn open(cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.open_page(Route::Cases);
    screen
}

/// The server's answer about `kind` from now on, with something changed.
fn answer(screen: &Screen, kind: &str, change: impl FnOnce(&mut CasesResponse)) {
    let path = format!("{CASES}?kind={kind}&account={MAIN}");
    let mut response: CasesResponse = screen.host.fetch(&path);
    change(&mut response);
    let body = serde_json::to_string(&response).unwrap();
    screen.host.script.set(CASES, Rule::Answer(Ok(body)));
}

fn running(pages: u32) -> impl FnOnce(&mut CasesResponse) {
    move |response| {
        response.sync.state = HistorySyncState::Running;
        response.sync.pages = pages;
        response.sync.events = 12;
    }
}

#[gpui::test]
fn it_sums_up_the_cases_first(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.shows(&[
        "Case openings",
        "Account: Parity Main",
        SYNCED,
        BUTTON,
        "CASES OPENED",
        "Cases to first gold",
        "15",
        "Cases since last pull",
        "Up to 8",
        "Up to 10",
        "Unknown rarity in streak",
        "Your drops vs case odds",
        "28 pulled",
        "36.8 expected",
        "Unusually low",
        "Normal",
        "As expected",
        "Outside the normal range: Mil-Spec, Classified, Covert, Gold.",
        "1 opening with an unknown rarity excluded from the rate comparison.",
        "What you pulled",
        "Cases per month",
        "2026-06",
        "Rarest pulls",
        "Oct 19, 2026",
        "Most pulled",
        "×12",
        "Most opened cases",
        "×37",
        "Latest openings",
    ]);
}

#[gpui::test]
fn each_kind_has_its_own_figures(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.click("Souvenirs");
    screen.shows(&[
        "SOUVENIR PACKAGES OPENED",
        "Oct 11, 2026",
        "StatTrak",
        "Souvenirs per month",
        "Most opened packages",
        "×2",
    ]);
    screen.hides(&["Cases since last pull", "Cases to first gold", "×37"]);
    screen.click("Drops");
    screen.shows(&["DROPS RECEIVED", "Drops per month", "Latest drops"]);
    // Drops come out of nothing and are never StatTrak.
    screen.hides(&["StatTrak", "Most opened packages", "Most opened cases"]);
    screen.click("Trade-ups");
    screen.shows(&["TRADE-UPS CRAFTED", "Latest trade-ups"]);
    screen.click("Capsules");
    screen.shows(&["CAPSULES OPENED", "Most opened capsules"]);
    screen.click("Cases");
    screen.shows(&["CASES OPENED", "Cases since last pull"]);
}

#[gpui::test]
fn another_kinds_figures_never_stand_in(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(CASES, Rule::Hold);
    screen.click("Souvenirs");
    // The banner and the counts are the same for every kind, so they stay.
    screen.shows(&[SYNCED, "47", "Rarest pulls"]);
    screen.hides(&["CASES OPENED", "Oct 19, 2026", "×37"]);
    let path = format!("{CASES}?kind=souvenir&account={MAIN}");
    let souvenirs: CasesResponse = screen.host.fetch(&path);
    let body = serde_json::to_string(&souvenirs).unwrap();
    screen.host.script.let_go(CASES, Ok(body));
    screen.settle();
    screen.shows(&["SOUVENIR PACKAGES OPENED"]);
}

#[gpui::test]
fn it_follows_a_running_sync_until_it_ends(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    answer(&screen, "case", running(3));
    screen.open_page(Route::Cases);
    screen.shows(&[
        "Syncing… 3 pages read · 12 new events",
        "Syncing",
        "CASES OPENED",
    ]);
    screen.hides(&[SYNCED, BUTTON]);
    // Pressing the button changes nothing, it only shows that something runs.
    screen.click("Syncing");
    assert!(screen.host.requests_to(SYNC).is_empty());
    answer(&screen, "case", running(4));
    screen.wait(POLL);
    screen.shows(&["Syncing… 4 pages read · 12 new events"]);
    answer(&screen, "case", |response| response.sync.complete = false);
    screen.wait(POLL);
    screen.shows(&[
        SYNCED,
        "History is incomplete — sync to load older pages.",
        BUTTON,
    ]);
    // Then there is nothing to follow.
    answer(&screen, "case", running(9));
    screen.wait(POLL * 4);
    screen.shows(&[SYNCED]);
}

#[gpui::test]
fn nobody_looks_so_it_does_not_ask(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    answer(&screen, "case", running(3));
    screen.open_page(Route::Cases);
    screen.app(|app, cx| app.set_visible(false, cx));
    screen.host.script.set(CASES, Rule::Hold);
    screen.wait(POLL * 4);
    assert_eq!(screen.host.script.held(CASES), 0);
    screen.app(|app, cx| app.set_visible(true, cx));
    // Nothing was asked for in the meantime, so there is nothing to catch up with at once.
    assert_eq!(screen.host.script.held(CASES), 0);
    screen.wait(POLL);
    assert!(screen.host.script.held(CASES) > 0);
}

#[gpui::test]
fn a_sync_is_asked_for_once_and_then_followed(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(SYNC, Rule::Hold);
    screen.click(BUTTON);
    screen.shows(&["Syncing", SYNCED]);
    screen.click("Syncing");
    screen.strike("enter");
    let sent = screen.host.requests_to(SYNC);
    let body = r#"{"accountId":"76561198000000001"}"#;
    assert_eq!(sent, [(SYNC.to_owned(), body.to_owned())]);
    answer(&screen, "case", running(1));
    screen.host.script.let_go(SYNC, Ok("{}".to_owned()));
    screen.wait(Duration::from_secs(1));
    screen.shows(&["Syncing… 1 pages read · 12 new events"]);
}

#[gpui::test]
fn a_sync_that_does_not_start_says_why(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let refused = RequestError::refused(503, r#"{"error":"Steam is down"}"#);
    screen.host.script.set(SYNC, Rule::Answer(Err(refused)));
    screen.click(BUTTON);
    // The figures stay, and so does the way to try again.
    screen.shows(&["Steam is down", SYNCED, BUTTON, "CASES OPENED"]);
    screen.host.script.set(SYNC, Rule::Hold);
    screen.click(BUTTON);
    screen.hides(&["Steam is down"]);
}

#[gpui::test]
fn a_sync_that_failed_says_why(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    answer(&screen, "case", |response| {
        response.sync.state = HistorySyncState::Error;
        response.sync.message = Some("Steam sent no history".to_owned());
    });
    screen.open_page(Route::Cases);
    screen.shows(&["Steam sent no history", BUTTON, "CASES OPENED"]);
    screen.hides(&[SYNCED]);
}

#[gpui::test]
fn an_empty_history_is_said_only_once_it_was_read(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    answer(&screen, "case", |response| response.stats.total = 0);
    screen.open_page(Route::Cases);
    screen.shows(&[EMPTY, SYNCED]);
    screen.hides(&["CASES OPENED", "Rarest pulls"]);
    answer(&screen, "drop", |response| response.stats.total = 0);
    screen.click("Drops");
    screen.shows(&[EMPTY_OTHER]);
    answer(&screen, "capsule", |response| {
        response.stats.total = 0;
        running(1)(response);
    });
    screen.click("Capsules");
    screen.shows(&["Syncing… 1 pages read · 12 new events"]);
    screen.hides(&[EMPTY, EMPTY_OTHER]);
}

#[gpui::test]
fn what_is_open_stays_open_while_the_figures_are_read_again(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    answer(&screen, "case", running(1));
    screen.open_page(Route::Cases);
    let explanation = "So we cannot say exactly how long ago you last pulled it. “Up to 42” means it was at most 42 cases ago, and may be fewer.";
    screen.hides(&[explanation]);
    screen.click(EXPLAINER);
    screen.click(MONTHS);
    // The first month now has a line in the list too.
    let line = screen.at("2026-06").top();
    assert!(line > screen.at(MONTHS).top());
    answer(&screen, "case", running(2));
    screen.wait(POLL);
    screen.shows(&["Syncing… 2 pages read · 12 new events", explanation]);
    assert!(screen.at("2026-06").top() > screen.at(MONTHS).top());
    screen.click(EXPLAINER);
    screen.hides(&[explanation]);
}

#[gpui::test]
fn the_ring_says_what_the_pointer_is_on(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let middle = screen.at("Cases opened").center();
    // The right side of the ring is the largest slice.
    screen.hover(point(middle.x + px(68.0), middle.y + px(13.0)));
    screen.hides(&["Cases opened"]);
    screen.hover(point(middle.x, middle.y - px(200.0)));
    screen.shows(&["Cases opened"]);
}

#[gpui::test]
fn keys_scroll_the_page(cx: &mut TestAppContext) {
    let start = Start {
        window: (1440.0, 900.0),
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.open_page(Route::Cases);
    let before = screen.at("Latest openings").top();
    assert!(before > px(900.0));
    screen.click("Capsules");
    screen.click("Cases");
    screen.press("down");
    assert_eq!(screen.at("Latest openings").top(), before - px(40.0));
    screen.press("end");
    assert!(screen.at("Latest openings").top() < px(900.0));
    screen.press("home");
    assert_eq!(screen.at("Latest openings").top(), before);
}

#[gpui::test]
fn it_fits_a_phone(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.resize(NARROW);
    for words in ["28 pulled", "Drops", "Up to 10", "Oct 19, 2026", BUTTON] {
        let place = screen.at(words);
        assert!(place.right() <= px(390.0 - 16.0), "{words} {place:?}");
    }
    // There is no room for the axis, nor for a verdict on each tier.
    screen.hides(&["As expected", "Unusually low", "Normal"]);
}

#[gpui::test]
fn all_accounts_have_to_choose_one(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.host.script.set(CASES, Rule::Hold);
    screen.open_page(Route::Cases);
    screen.shows(&["Choose an account"]);
    screen.hides(&[BUTTON]);
    assert_eq!(screen.host.script.held(CASES), 0);
}

#[gpui::test]
fn it_waits_and_can_try_again(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.answers.set(Answers::Never);
    screen.open_page(Route::Cases);
    screen.shows(&["Case openings", "Cases", "Rarest pulls"]);
    screen.hides(&[BUTTON, "47"]);
    screen.open_page(Route::Dashboard);
    screen.host.answers.set(Answers::Failure);
    screen.open_page(Route::Cases);
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&["CASES OPENED"]);
}
