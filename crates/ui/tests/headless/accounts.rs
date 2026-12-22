use crate::harness::{NARROW, Screen, Start, TRADE};
use gpui::{Bounds, Pixels, TestAppContext, point, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_ui::state::Route;

const ALL_TOTAL: &str = "$250,808.74";
const TRADE_TOTAL: &str = "$6,618.66";
const MAIN_TOTAL: &str = "$244,190.08";

/// The button beside the name of the account in the sidebar.
fn switcher(screen: &mut Screen) -> gpui::Point<Pixels> {
    let name: Bounds<Pixels> = screen.at("2 accounts · All connected");
    point(px(195.0), name.origin.y - px(14.0))
}

#[gpui::test]
fn all_accounts_add_up(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&[
        ALL_TOTAL,
        "-$79,965.05",
        "$220,499.67",
        "$30,309.07",
        "5/5 units",
        "116",
        "All accounts",
        "2 accounts · All connected",
    ]);
    screen.hides(&["Account: Parity Main"]);
}

#[gpui::test]
fn the_switcher_changes_the_account_and_remembers_it(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let button = switcher(&mut screen);
    screen.hides(&["Add account"]);
    screen.click_at(button);
    screen.shows(&["Add account", "Parity Main"]);
    screen.click("Parity Main");
    screen.hides(&["Add account", ALL_TOTAL]);
    screen.shows(&["Account: Parity Main", MAIN_TOTAL]);
    let stored = oi_ui::platform::Host::read_stored(
        &*screen.host,
        oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY,
    );
    assert_eq!(stored.as_deref(), Some(crate::harness::MAIN));
}

#[gpui::test]
fn the_switcher_works_from_the_keyboard(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let button = switcher(&mut screen);
    screen.click_at(button);
    // A second press closes the list again.
    screen.click_at(button);
    screen.hides(&["Add account"]);
    screen.click_at(button);
    screen.press("escape");
    screen.hides(&["Add account"]);
    screen.shows(&[ALL_TOTAL]);
    screen.click_at(button);
    screen.press("down enter");
    screen.hides(&["Add account"]);
    screen.shows(&[MAIN_TOTAL]);
}

#[gpui::test]
fn the_switcher_stays_inside_a_narrow_window(cx: &mut TestAppContext) {
    let start = Start {
        account: TRADE,
        window: NARROW,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.hides(&[MAIN_TOTAL]);
    screen.click_at(point(px(356.0), px(28.0)));
    let entry = screen.at("Parity Main");
    assert!(
        entry.left() > px(0.0) && entry.right() < px(390.0),
        "{entry:?}"
    );
    screen.click("Parity Main");
    screen.shows(&[MAIN_TOTAL]);
}

#[gpui::test]
fn a_page_for_one_account_asks_which_one(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let ask = "Choose an account";
    screen.open_page(Route::Items);
    screen.hides(&[ask]);
    screen.open_page(Route::Settings);
    screen.hides(&[ask]);
    screen.open_page(Route::Storage);
    screen.shows(&[ask, "Storage"]);
    screen.hides(&["Storage is not part of this preview yet. The Dashboard is."]);
    screen.click("Parity Main");
    screen.hides(&[ask]);
    screen.shows(&["Storage is not part of this preview yet. The Dashboard is."]);
}

/// The navigation uses shorter names for some of them.
#[gpui::test]
fn the_question_which_account_keeps_the_title_of_the_page(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    for (route, title) in [
        (Route::Storage, "Storage units"),
        (Route::Cases, "Case openings"),
        (Route::TradeUp, "Trade-up calculator"),
    ] {
        screen.open_page(route);
        screen.shows(&["Choose an account", title]);
    }
}

/// The page of one account keeps nothing for the next one.
#[gpui::test]
fn another_account_gets_a_page_of_its_own(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    // Sticker is one of the types, and the breakdown starts with those.
    screen.shows(&[MAIN_TOTAL, "Sticker"]);
    screen.click("Wear");
    screen.shows(&["Factory New"]);
    screen.hides(&["Sticker"]);
    screen.app(|app, cx| app.select_account(TRADE, cx));
    screen.hides(&[MAIN_TOTAL, "Factory New"]);
    screen.shows(&["Account: A very long Steam persona name", TRADE_TOTAL]);
    screen.click("Wear");
    screen.app(|app, cx| app.select_account(crate::harness::MAIN, cx));
    screen.shows(&[MAIN_TOTAL, "Sticker"]);
    screen.hides(&["Factory New"]);
}
