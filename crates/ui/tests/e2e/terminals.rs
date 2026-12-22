//! Terminals, where every request spends something: what Steam was asked, and that it was asked
//! once.

use super::host::LOST_ANSWER;
use super::{MAIN, Running, World};
use futures::executor::block_on;
use gpui::TestAppContext;
use std::time::Duration;

const ACTIVATE: &str = "/api/terminals/activate";
const NEXT_OFFER: &str = "/api/terminals/next-offer";
const GENESIS_BUTTON: &str = "Activate… 41000000007";
const TITLE: &str = "Activate Sealed Genesis Terminal on Parity Main?";
const TICK: &str = "I understand this can't be undone";
const CONFIRM: &str = "Activate permanently";
const WORKING: &str = "Activating…";
const ACTIVE: &str = "Expires in 7d 0h (Nov 25, 9:30 AM)";
const SEALED: &str = "41000000007";
const OFFERING: &str = "41000000021";

const NEXT: &str = "Next offer…";
const NEXT_TITLE: &str = "Ask for the next offer?";
const NEXT_TICK: &str = "I understand I can't go back";
const NEXT_CONFIRM: &str = "Show next offer";
const FIRST: &str = "Ice Coaled (Minimal Wear)";
const SECOND: &str = "Mirror Mosaic (Field-Tested)";
const LAST: &str = "The Oligarch (Factory New)";
const PENDING: &str = "Steam hasn't answered the last request for an offer yet, so nothing was sent. Try again in a minute.";
const FIRST_BEFORE: &str = "AWP | Ice Coaled (Minimal Wear)";

fn open(cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Terminals");
    app.shows(&["Active Genesis Terminal", FIRST, "Sealed Genesis Terminal"]);
    app
}

fn activations(app: &Running) -> Vec<String> {
    app.world.steam.asked("activate")
}

fn next_offers(app: &Running) -> Vec<String> {
    app.world.steam.asked("next-offer")
}

/// The offer each request for the next one said it gives up, as the page posted it.
fn given_up(app: &Running) -> Vec<String> {
    let posted = app.host.posted_to(NEXT_OFFER).into_iter();
    let ids = posted.map(|body| {
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body["accountId"], MAIN);
        assert_eq!(body["id"], OFFERING);
        body["offerId"].as_str().unwrap().to_owned()
    });
    ids.collect()
}

/// What Steam hears when the offer `seen` of the Terminal with offers is given up.
fn next_after(seen: &str) -> String {
    format!("next-offer {MAIN} {OFFERING} giving up {seen}")
}

fn ask_to_activate(app: &mut Running) {
    app.click(GENESIS_BUTTON);
    app.shows(&[TITLE]);
    app.click(TICK);
}

fn ask_for_the_next(app: &mut Running) {
    app.click(NEXT);
    app.shows(&[NEXT_TITLE]);
    app.click(NEXT_TICK);
}

#[gpui::test]
fn an_activation_reaches_steam_once_and_the_page_follows_the_inventory(cx: &mut TestAppContext) {
    let mut app = open(cx);
    // Looking at the page asked for the offers of the active ones, and for nothing else.
    let mut looked = app.world.steam.log();
    looked.sort();
    assert_eq!(
        looked,
        [
            format!("offer {MAIN} 41000000021"),
            format!("offer {MAIN} 41000000028")
        ]
    );

    ask_to_activate(&mut app);
    assert_eq!(activations(&app), [""; 0]);
    app.click(CONFIRM);
    app.hides(&[TITLE, GENESIS_BUTTON]);
    app.shows(&[ACTIVE, "Activate… 41000000014"]);
    assert_eq!(activations(&app), [format!("activate {MAIN} {SEALED}")]);
    let body = format!(r#"{{"accountId":"{MAIN}","id":"{SEALED}"}}"#);
    assert_eq!(app.host.posted_to(ACTIVATE), [body]);
    // Nothing was asked for twice on the way.
    let asked = app.world.steam.log();
    let mut different = asked.clone();
    different.sort();
    different.dedup();
    assert_eq!(different.len(), asked.len(), "{asked:?}");
}

#[gpui::test]
fn a_slow_steam_and_an_impatient_user_activate_once(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.hold("activate");
    app.host.defer(ACTIVATE);
    ask_to_activate(&mut app);
    app.click_only(CONFIRM);
    app.world.steam.until_asked("activate");
    app.shows(&[TITLE, WORKING]);
    app.click(WORKING);
    app.click(WORKING);
    app.strike("enter");
    app.strike("space");
    assert_eq!(app.host.parked(ACTIVATE), 1);
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
    // Steam has not answered, so the Terminal is still sealed.
    app.shows(&[GENESIS_BUTTON]);
    app.hides(&[ACTIVE]);

    app.world.steam.let_go("activate");
    app.finish(ACTIVATE);
    app.hides(&[TITLE, WORKING, GENESIS_BUTTON]);
    app.shows(&[ACTIVE]);
    assert_eq!(activations(&app), [format!("activate {MAIN} {SEALED}")]);
}

#[gpui::test]
fn an_activation_steam_does_not_confirm_is_said_and_can_be_tried_again(cx: &mut TestAppContext) {
    let mut app = open(cx);
    let refusal = "Steam didn't confirm the activation";
    app.world.steam.refuse("activate", 504, refusal);
    ask_to_activate(&mut app);
    app.click(CONFIRM);
    app.shows(&[TITLE, refusal, CONFIRM, GENESIS_BUTTON]);
    app.hides(&[ACTIVE]);
    assert_eq!(activations(&app).len(), 1);
    app.click(CONFIRM);
    app.hides(&[TITLE, refusal]);
    app.shows(&[ACTIVE]);
    assert_eq!(activations(&app).len(), 2);
}

/// CS2 on another computer activated it, and the page has not heard yet.
#[gpui::test]
fn a_terminal_activated_elsewhere_is_not_activated_again(cx: &mut TestAppContext) {
    let mut app = open(cx);
    ask_to_activate(&mut app);
    block_on(app.world.steam.elsewhere(MAIN).activate_terminal(SEALED)).unwrap();
    app.click_only(CONFIRM);
    app.settle();
    // The server refused, and Steam never heard of it.
    app.shows(&[TITLE, "That Terminal is already active"]);
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
    assert_eq!(activations(&app), [""; 0]);
    // Then the page hears. The Terminal is no sealed one any more, and its question goes with it,
    // as in the React app, where the dialog belongs to the sealed Terminal's row.
    app.sync();
    app.hides(&[TITLE, CONFIRM, GENESIS_BUTTON]);
    app.shows(&[ACTIVE]);
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
    assert_eq!(activations(&app), [""; 0]);
}

#[gpui::test]
fn each_next_offer_reaches_steam_once_up_to_the_final_one(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.forget();
    ask_for_the_next(&mut app);
    assert_eq!(next_offers(&app), [""; 0]);
    app.click(NEXT_CONFIRM);
    app.hides(&[NEXT_TITLE]);
    app.shows(&[SECOND, FIRST_BEFORE, NEXT]);
    // The request names the offer the user saw, and Steam hears the same one.
    let first = given_up(&app);
    assert_eq!(first.len(), 1);
    assert_eq!(next_offers(&app), [next_after(&first[0])]);

    ask_for_the_next(&mut app);
    app.click(NEXT_CONFIRM);
    app.shows(&[LAST, FIRST_BEFORE]);
    // Both active Terminals are at their final offer now, so there is no way on.
    app.hides(&[NEXT, NEXT_TITLE]);
    let both = given_up(&app);
    assert_eq!(both.len(), 2);
    assert_ne!(both[0], both[1]);
    assert_eq!(
        next_offers(&app),
        [next_after(&both[0]), next_after(&both[1])]
    );
}

/// The offer on the table changed elsewhere. Going on would give up one the user never saw.
#[gpui::test]
fn an_offer_that_changed_elsewhere_is_shown_and_not_given_up(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.forget();
    ask_for_the_next(&mut app);
    block_on(
        app.world
            .steam
            .elsewhere(MAIN)
            .request_next_offer(OFFERING, None),
    )
    .unwrap();
    app.click(NEXT_CONFIRM);
    app.shows(&[SECOND, NEXT]);
    assert_eq!(next_offers(&app), [""; 0]);
    assert_eq!(app.host.posted_to(NEXT_OFFER), [""; 0]);
}

#[gpui::test]
fn a_next_offer_steam_refuses_keeps_the_one_on_the_table(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.forget();
    // The real gateway answers with a conflict when Steam leaves a request unanswered.
    app.world
        .steam
        .refuse("next-offer", 409, "Steam didn't send the offer");
    ask_for_the_next(&mut app);
    app.click(NEXT_CONFIRM);
    app.shows(&[NEXT_TITLE, "Steam didn't send the offer", FIRST]);
    app.hides(&[SECOND]);
    assert_eq!(next_offers(&app).len(), 1);
    // And with another one while that request may still go through.
    app.world.steam.refuse("next-offer", 409, PENDING);
    app.click(NEXT_CONFIRM);
    app.shows(&[NEXT_TITLE, PENDING, FIRST]);
    app.hides(&[SECOND]);
    // Both times the page named the offer that is still on the table.
    let seen = given_up(&app);
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0], seen[1]);
}

/// The server activated it and the answer got lost. The inventory says so a moment later.
#[gpui::test]
fn an_activation_whose_answer_is_lost_is_not_sent_again(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.forget();
    app.host.lose_answer(ACTIVATE);
    ask_to_activate(&mut app);
    app.click_only(CONFIRM);
    app.settle();
    app.shows(&[TITLE, LOST_ANSWER]);
    app.wait(Duration::from_mins(1));
    assert_eq!(activations(&app), [format!("activate {MAIN} {SEALED}")]);
    app.sync();
    app.hides(&[TITLE, CONFIRM, GENESIS_BUTTON]);
    app.shows(&[ACTIVE]);
    assert_eq!(activations(&app).len(), 1);
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
}

/// The second offer is on the table by now. The question was about the first one.
#[gpui::test]
fn trying_again_after_a_lost_answer_does_not_give_up_another_offer(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.world.steam.forget();
    app.host.lose_answer(NEXT_OFFER);
    ask_for_the_next(&mut app);
    app.click(NEXT_CONFIRM);
    app.shows(&[NEXT_TITLE, LOST_ANSWER, SECOND, FIRST_BEFORE]);
    assert_eq!(next_offers(&app).len(), 1);
    app.click(NEXT_CONFIRM);
    app.hides(&[NEXT_TITLE, LAST]);
    app.shows(&[SECOND, FIRST_BEFORE, NEXT]);
    let seen = given_up(&app);
    assert_eq!(next_offers(&app), [next_after(&seen[0])]);
    assert_eq!(seen.len(), 1);
}
