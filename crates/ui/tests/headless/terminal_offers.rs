//! The offers of an active Terminal. Going on to the next one gives up the one on the table for
//! good, so every request is counted.

use super::terminals::{catch_up, open};
use crate::harness::script::Answer;
use crate::harness::{Rule, Screen, TRADE};
use gpui::TestAppContext;
use oi_core::items::types::TerminalOfferResponse;
use oi_core::settings::config::Currency;
use oi_ui::platform::{Request, RequestError};
use std::time::Duration;

const OFFER: &str = "/api/terminals/offer";
const NEXT_OFFER: &str = "/api/terminals/next-offer";
const NEXT: &str = "Next offer…";
const TITLE: &str = "Ask for the next offer?";
const TICK: &str = "I understand I can't go back";
const CONFIRM: &str = "Show next offer";
const WORKING: &str = "Asking Steam…";
const EARLIER: &str = "EARLIER OFFERS (SEEN THIS SESSION)";
const LOST: &str = "The connection was lost";

const FIRST: &str = "Ice Coaled (Minimal Wear)";
const SECOND: &str = "Mirror Mosaic (Field-Tested)";
const LAST: &str = "The Oligarch (Factory New)";
const FIRST_BEFORE: &str = "AWP | Ice Coaled (Minimal Wear)";
const SECOND_BEFORE: &str = "Glock-18 | Mirror Mosaic (Field-Tested)";

/// The Active Genesis Terminal, the only one with more offers to come.
const GENESIS: &str = r#"{"accountId":"76561198000000001","id":"41000000021"}"#;
const DEAD_HAND: &str = r#"{"accountId":"76561198000000001","id":"41000000028"}"#;
const PRICES: &str = "currency=USD&marketplace=buff163";

fn confirm(screen: &mut Screen) {
    screen.click(NEXT);
    screen.shows(&[TITLE]);
    screen.click(TICK);
    screen.click(CONFIRM);
}

fn sent(path: &str, body: &str) -> (String, String) {
    (format!("{path}?{PRICES}"), body.to_owned())
}

fn next_offers(screen: &Screen) -> usize {
    screen.host.requests_to(NEXT_OFFER).len()
}

fn request(path: &str) -> Request {
    let (path, body) = sent(path, GENESIS);
    Request {
        path,
        body: Some(body),
    }
}

/// What the server says about the offer on the table.
fn from_server(screen: &Screen) -> Answer {
    screen.host.carry_out(request(OFFER))
}

/// The id of the offer in an answer.
fn offer_id(answer: &str) -> String {
    let answer: TerminalOfferResponse = serde_json::from_str(answer).unwrap();
    answer.offers[0].id.clone()
}

fn lost() -> Answer {
    Err(RequestError::Unreachable(LOST.to_owned()))
}

#[gpui::test]
fn it_asks_for_the_offer_of_each_active_terminal_once(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&crate::harness::Start::default(), cx);
    screen.host.posted.borrow_mut().clear();
    screen.open_page(oi_ui::state::Route::Terminals);
    screen.shows(&[FIRST]);
    let expected = [sent(OFFER, GENESIS), sent(OFFER, DEAD_HAND)];
    assert_eq!(screen.host.requests_to(OFFER), expected);
    // Being told the same again is no reason to ask again.
    catch_up(&mut screen);
    screen.wait(Duration::from_mins(5));
    assert_eq!(screen.host.requests_to(OFFER), expected);
    assert_eq!(next_offers(&screen), 0);
}

#[gpui::test]
fn the_next_offer_needs_the_tick_and_the_button(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.click(NEXT);
    screen.shows(&[TITLE, "You can't go back to this offer."]);
    screen.click(CONFIRM);
    screen.click(TICK);
    screen.press("escape");
    screen.hides(&[TITLE]);
    screen.click(NEXT);
    screen.click(CONFIRM);
    screen.click("Cancel");
    assert!(screen.host.posted.borrow().is_empty());
    screen.shows(&[FIRST]);
}

#[gpui::test]
fn it_asks_for_one_offer_of_that_terminal_and_remembers_the_one_before(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let first = offer_id(&from_server(&screen).unwrap());
    confirm(&mut screen);
    screen.hides(&[TITLE, FIRST]);
    screen.shows(&[SECOND, EARLIER, FIRST_BEFORE, NEXT]);
    // It looks at what is on the table first, and then goes on once, from that offer.
    assert_eq!(screen.host.requests_to(OFFER), [sent(OFFER, GENESIS)]);
    let ours = r#"{"accountId":"76561198000000001","id":"41000000021""#;
    let next = [sent(
        NEXT_OFFER,
        &format!(r#"{ours},"offerId":"{first}"}}"#),
    )];
    assert_eq!(screen.host.requests_to(NEXT_OFFER), next);
}

#[gpui::test]
fn after_the_final_offer_there_is_nothing_to_ask_for(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    confirm(&mut screen);
    // The next one is a decision of its own: the tick is gone.
    screen.click(NEXT);
    screen.click(CONFIRM);
    assert_eq!(next_offers(&screen), 1);
    screen.click(TICK);
    screen.click(CONFIRM);
    screen.shows(&[LAST, FIRST_BEFORE, SECOND_BEFORE, "$919.99", "-$703.89"]);
    screen.hides(&[NEXT]);
    assert!(screen.at(SECOND_BEFORE).top() < screen.at(FIRST_BEFORE).top());
    assert_eq!(next_offers(&screen), 2);
}

#[gpui::test]
fn an_impatient_user_gives_up_one_offer(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(NEXT_OFFER, Rule::Hold);
    confirm(&mut screen);
    screen.shows(&[WORKING]);
    screen.click(WORKING);
    screen.click(WORKING);
    screen.strike("enter");
    screen.click("Cancel");
    screen.press("escape");
    screen.click(NEXT);
    screen.shows(&[TITLE, WORKING, FIRST]);
    assert_eq!(next_offers(&screen), 1);
    let answer = screen.host.carry_out(request(NEXT_OFFER));
    screen.host.script.let_go(NEXT_OFFER, answer);
    screen.settle();
    screen.hides(&[TITLE]);
    screen.shows(&[SECOND]);
    assert_eq!(next_offers(&screen), 1);
}

#[gpui::test]
fn a_refusal_keeps_the_offer_and_asks_for_nothing_more(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let refused = RequestError::refused(504, r#"{"error":"Steam is slow"}"#);
    screen
        .host
        .script
        .set(NEXT_OFFER, Rule::Answer(Err(refused)));
    confirm(&mut screen);
    screen.shows(&[TITLE, "Steam is slow", FIRST]);
    screen.hides(&[EARLIER]);
    screen.wait(Duration::from_mins(5));
    assert_eq!(next_offers(&screen), 1);
}

#[gpui::test]
fn trying_again_after_a_lost_answer_does_not_skip_an_offer(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(NEXT_OFFER, Rule::LoseAnswer);
    confirm(&mut screen);
    screen.shows(&[TITLE, LOST, SECOND, FIRST_BEFORE]);
    assert_eq!(next_offers(&screen), 1);
    // The second offer is on the table now. The question was about the first one.
    screen.host.script.clear(NEXT_OFFER);
    screen.click(CONFIRM);
    screen.hides(&[TITLE, LAST]);
    screen.shows(&[SECOND, FIRST_BEFORE, NEXT]);
    assert_eq!(next_offers(&screen), 1);
}

#[gpui::test]
fn an_offer_that_came_meanwhile_is_shown_and_not_given_up(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.click(NEXT);
    screen.click(TICK);
    screen.host.carry_out(request(NEXT_OFFER)).unwrap();
    screen.click(CONFIRM);
    screen.hides(&[TITLE, LAST]);
    screen.shows(&[SECOND, FIRST_BEFORE, NEXT]);
    assert_eq!(next_offers(&screen), 0);
}

/// The offer changes after the app has looked and before its request arrives.
#[gpui::test]
fn the_server_has_the_last_word_on_which_offer_goes(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let first = from_server(&screen);
    screen.host.script.set(OFFER, Rule::Answer(first));
    screen.host.carry_out(request(NEXT_OFFER)).unwrap();
    confirm(&mut screen);
    screen.shows(&[
        TITLE,
        "This Terminal has a different offer now, so nothing was given up. Look at that one first.",
    ]);
    screen.host.script.clear(OFFER);
    screen.click(CONFIRM);
    screen.hides(&[TITLE, LAST]);
    screen.shows(&[SECOND, FIRST_BEFORE, NEXT]);
    assert_eq!(next_offers(&screen), 1);
}

#[gpui::test]
fn without_a_look_at_the_table_nothing_is_given_up(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(OFFER, Rule::Answer(lost()));
    confirm(&mut screen);
    screen.shows(&[TITLE, LOST, FIRST]);
    assert_eq!(next_offers(&screen), 0);
}

#[gpui::test]
fn other_prices_are_asked_for_and_a_late_answer_changes_nothing(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(OFFER, Rule::Hold);
    let mut choose = |currency| {
        screen.app(|app, cx| app.change_settings(|settings| settings.currency = currency, cx));
    };
    choose(Currency::Eur);
    choose(Currency::Usd);
    let old = from_server(&screen).unwrap().replace("Ice Coaled", "Old");
    // Both Terminals asked twice. The answers in euro are no longer wanted.
    assert_eq!(screen.host.script.held(OFFER), 4);
    screen.host.script.let_go(OFFER, Ok(old.clone()));
    screen.host.script.let_go(OFFER, Ok(old));
    screen.settle();
    screen.shows(&[FIRST]);
    screen.hides(&["Old (Minimal Wear)", EARLIER]);
    let new = from_server(&screen).unwrap().replace("Ice Coaled", "New");
    screen.host.script.let_go(OFFER, Ok(new));
    screen.settle();
    screen.shows(&["New (Minimal Wear)"]);
    screen.hides(&[EARLIER]);
}

#[gpui::test]
fn other_prices_wait_until_the_terminal_has_moved_on(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(NEXT_OFFER, Rule::Hold);
    confirm(&mut screen);
    let of_genesis = |screen: &Screen| {
        let asked = screen.host.requests_to(OFFER).into_iter();
        asked.filter(|(_, body)| body == GENESIS).count()
    };
    assert_eq!(of_genesis(&screen), 1);
    screen.app(|app, cx| {
        app.change_settings(|settings| settings.currency = Currency::Eur, cx);
    });
    // Until then the answer could be about either offer.
    assert_eq!(of_genesis(&screen), 1);
    let answer = screen.host.carry_out(request(NEXT_OFFER));
    screen.host.script.let_go(NEXT_OFFER, answer);
    screen.settle();
    assert_eq!(of_genesis(&screen), 2);
    screen.shows(&[SECOND, FIRST_BEFORE]);
    assert_eq!(next_offers(&screen), 1);
}

#[gpui::test]
fn a_late_look_at_the_table_does_not_bring_an_old_offer_back(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let old = from_server(&screen);
    screen.host.script.set(OFFER, Rule::Hold);
    screen.app(|app, cx| {
        app.change_settings(|settings| settings.currency = Currency::Eur, cx);
    });
    screen.host.script.clear(OFFER);
    confirm(&mut screen);
    screen.shows(&[SECOND]);
    screen.host.script.let_go(OFFER, old);
    screen.settle();
    screen.shows(&[SECOND, FIRST_BEFORE]);
    screen.hides(&[FIRST]);
}

#[gpui::test]
fn nothing_is_given_up_once_the_terminal_is_off_the_screen(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let first = from_server(&screen);
    screen.host.script.set(OFFER, Rule::Hold);
    confirm(&mut screen);
    screen.app(|app, cx| app.select_account(TRADE, cx));
    screen.shows(&[TITLE, WORKING]);
    screen.host.script.let_go(OFFER, first);
    screen.settle();
    screen.hides(&[TITLE]);
    assert_eq!(next_offers(&screen), 0);
}

#[gpui::test]
fn a_question_goes_with_its_terminal(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.click(NEXT);
    screen.click(TICK);
    screen.app(|app, cx| app.select_account(TRADE, cx));
    screen.hides(&[TITLE, CONFIRM]);
    assert_eq!(next_offers(&screen), 0);
}

#[gpui::test]
fn no_offer_and_no_answer_are_said_and_have_no_way_on(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&crate::harness::Start::default(), cx);
    let empty = r#"{"offers":[],"isFinalOffer":false,"currency":"USD"}"#;
    let empty = Rule::Answer(Ok(empty.to_owned()));
    screen.host.script.set(OFFER, empty);
    screen.open_page(oi_ui::state::Route::Terminals);
    screen.shows(&["Steam didn't return an offer."]);
    screen.hides(&[NEXT, "Final offer"]);
    screen.open_page(oi_ui::state::Route::Dashboard);
    screen.host.script.set(OFFER, Rule::Hold);
    screen.open_page(oi_ui::state::Route::Terminals);
    screen.shows(&["Asking Steam for the offer…"]);
    screen.host.script.let_go(OFFER, lost());
    screen.settle();
    screen.shows(&[LOST]);
    screen.hides(&[NEXT]);
}

#[gpui::test]
fn the_value_is_compared_only_in_the_terminals_own_currency(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.shows(&["Value over price", "-$30.40"]);
    screen.app(|app, cx| {
        app.change_settings(|settings| settings.currency = Currency::Eur, cx);
    });
    screen.shows(&["$42.25", "Market value"]);
    screen.hides(&["Value over price", "$11.85"]);
}
