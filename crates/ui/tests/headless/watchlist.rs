//! The watchlist: the table, when it is fetched again, and what shows without one.

use crate::harness::{Answers, NARROW, Rule, Screen, Start, TRADE};
use gpui::{TestAppContext, point};
use oi_core::settings::config::{Currency, Marketplace};
use oi_ui::platform::Request;
use oi_ui::state::Route;
use std::time::Duration;

const SETTINGS: &str = r#"{"currency":"USD","marketplace":"buff163"}"#;
const EUROS: &str = r#"{"currency":"EUR","marketplace":"csfloat"}"#;
const LIST: &str = "/api/watchlist?";
const ADD: &str = "/api/watchlist/add";
const REMOVE: &str = "/api/watchlist/remove";
const REDLINE: &str = "Redline (Field-Tested)";
const REDLINE_BODY: &str = r#"{"marketHashName":"AK-47 | Redline (Field-Tested)"}"#;
const REMOVE_REDLINE: &str = "Remove AK-47 | Redline (Field-Tested) from the watchlist";
/// The list is fetched again a moment after what changed it.
const REFETCH: Duration = Duration::from_millis(600);

const HOWL: &str = "Howl (Factory New)";
const DOPPLER: &str = "Doppler (Factory New)";
const ASIIMOV: &str = "Asiimov (Field-Tested)";
const GLOVES: &str = "Chocolate Chesterfield (Battle-Scarred)";
const CASE: &str = "Chroma 2 Case";
const HEADHUNTER: &str = "Headhunter (Foil)";
const GONE: &str = "Removed From The Game";
const NAMES: [&str; 8] = [
    HOWL, DOPPLER, ASIIMOV, GLOVES, REDLINE, CASE, HEADHUNTER, GONE,
];

fn open(start: &Start<'_>, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(start, cx);
    screen.open_page(Route::Watchlist);
    screen
}

fn dollars() -> Start<'static> {
    Start {
        settings: SETTINGS,
        ..Start::default()
    }
}

/// The names on screen from the top down.
fn order(screen: &mut Screen) -> Vec<&'static str> {
    let mut places: Vec<_> = NAMES
        .iter()
        .filter_map(|name| Some((*name, screen.find(name)?.top())))
        .collect();
    places.sort_by_key(|(_, top)| *top);
    places.into_iter().map(|(name, _)| name).collect()
}

#[gpui::test]
fn it_starts_with_the_dearest(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    screen.shows(&["Item", "Price", "Change since added", "Owned", "8 rows"]);
    screen.shows(&["$5,438.38", "$1,056.68", "$23.40"]);
    assert_eq!(order(&mut screen), NAMES);
}

#[gpui::test]
fn the_change_shows_when_it_was_added_at_the_same_prices(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    screen.shows(&["+$3.90", "+20%", "-$443.32", "-29.55%"]);
    // Added in euros, so there is only a dash, which says why.
    let (dash, asiimov) = (screen.at("—").center(), screen.at(ASIIMOV).center());
    let reason = "Added while pricing in EUR on CSFloat. Switch back to see the change.";
    screen.hides(&[reason]);
    screen.hover(point(dash.x, asiimov.y));
    screen.wait(Duration::from_secs(1));
    screen.shows(&[reason]);
}

#[gpui::test]
fn in_euros_the_others_have_no_change(cx: &mut TestAppContext) {
    let start = Start {
        settings: EUROS,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    screen.shows(&["€84.37", "-€16.88", "-16.67%"]);
    screen.hides(&["+20%", "-29.55%"]);
    // The table changes with the settings.
    screen.app(|app, cx| {
        app.change_settings(
            |settings| {
                settings.currency = Currency::Usd;
                settings.marketplace = Marketplace::Buff163;
            },
            cx,
        );
    });
    screen.shows(&["$94.27", "+20%"]);
    screen.hides(&["-16.67%"]);
}

#[gpui::test]
fn the_biggest_gain_is_first_and_unknown_changes_last(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    screen.click("Change since added");
    assert_eq!(order(&mut screen)[..3], [REDLINE, GLOVES, DOPPLER]);
    screen.click("Change since added");
    assert_eq!(order(&mut screen)[..3], [DOPPLER, GLOVES, REDLINE]);
}

#[gpui::test]
fn a_removal_is_posted_once_and_the_row_goes(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    screen.host.script.set(REMOVE, Rule::Hold);
    screen.click(REMOVE_REDLINE);
    screen.click(REMOVE_REDLINE);
    assert_eq!(screen.host.posted_to(REMOVE), [REDLINE_BODY]);
    // A list that still has the item does not offer to remove it twice.
    let mut state = screen.host.state();
    state.revision += 1;
    screen.show(&state);
    screen.wait(REFETCH);
    screen.shows(&[REDLINE]);
    screen.click(REMOVE_REDLINE);
    assert_eq!(screen.host.posted_to(REMOVE).len(), 1);
    screen.host.let_through(REMOVE);
    screen.host.script.clear(REMOVE);
    screen.settle();
    screen.wait(REFETCH);
    screen.hides(&[REDLINE]);
    screen.shows(&["7 rows"]);

    // When it comes back, it can be removed again.
    let again = r#"{"marketHashName":"AK-47 | Redline (Field-Tested)","currency":"USD","marketplace":"buff163"}"#;
    let again = Request {
        path: ADD.to_owned(),
        body: Some(again.to_owned()),
    };
    screen.host.carry_out(again).unwrap();
    state.revision += 1;
    screen.show(&state);
    screen.wait(REFETCH);
    screen.shows(&["8 rows"]);
    screen.click(REMOVE_REDLINE);
    assert_eq!(screen.host.posted_to(REMOVE).len(), 2);
    screen.wait(REFETCH);
    screen.shows(&["7 rows"]);
}

#[gpui::test]
fn a_failed_removal_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    screen.host.answers.set(Answers::Failure);
    screen.click(REMOVE_REDLINE);
    let why = "Couldn't remove AK-47 | Redline (Field-Tested). The price list is unreadable";
    screen.shows(&[why, REDLINE]);
    screen.host.answers.set(Answers::FromServer);
    screen.click(REMOVE_REDLINE);
    screen.hides(&[why]);
    screen.wait(REFETCH);
    screen.shows(&["7 rows"]);
}

#[gpui::test]
fn a_push_from_any_account_fetches_it_again_even_one_that_counts_down(cx: &mut TestAppContext) {
    let mut screen = open(&dollars(), cx);
    let mut state = screen.host.state();
    let before = screen.host.asked_for(LIST).len();
    assert_eq!(before, 1);
    // The other account's, not the one in view.
    let revision = state.accounts[1].snapshot.revision;
    for (fetches, revision) in [(1, revision + 7), (2, revision + 3)] {
        state.accounts[1].snapshot.revision = revision;
        screen.show(&state);
        screen.wait(REFETCH);
        assert_eq!(screen.host.asked_for(LIST).len(), before + fetches);
    }
    // Another account in view is not another list.
    screen.app(|app, cx| app.select_account(TRADE, cx));
    screen.wait(REFETCH);
    screen.shows(&["8 rows"]);
    assert_eq!(screen.host.asked_for(LIST).len(), before + 2);
}

#[gpui::test]
fn it_says_that_it_loads_and_why_it_could_not(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&dollars(), cx);
    screen.host.answers.set(Answers::Held);
    screen.open_page(Route::Watchlist);
    screen.shows(&["Loading…", "Search market items"]);
    screen.host.fail_held();
    screen.settle();
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.hides(&["Loading…"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&["8 rows"]);
}

#[gpui::test]
fn without_anything_on_it_the_page_says_how_to_start(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "empty",
        account: "76561198000000003",
        ..dollars()
    };
    let mut screen = open(&start, cx);
    screen.shows(&[
        "Nothing on your watchlist yet",
        "Search for a market item above and add it to track its price.",
    ]);
}

#[gpui::test]
fn a_narrow_window_has_the_change_under_the_name(cx: &mut TestAppContext) {
    let start = Start {
        window: NARROW,
        ..dollars()
    };
    let mut screen = open(&start, cx);
    screen.hides(&["Owned", "Change since added"]);
    assert_eq!(order(&mut screen), NAMES);
    let (name, change) = (screen.at(REDLINE), screen.at("+$3.90"));
    assert!(change.top() >= name.bottom());
    assert!(change.left() < screen.at("$23.40").left());
    screen.click("Price, high to low");
    screen.click("Biggest drop");
    assert_eq!(order(&mut screen)[..3], [DOPPLER, GLOVES, REDLINE]);
    screen.click(REMOVE_REDLINE);
    assert_eq!(screen.host.posted_to(REMOVE), [REDLINE_BODY]);
}
