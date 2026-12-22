//! The layer of dialogs, and the one that confirms.

use crate::harness::gallery::{Gallery, Outcome, confirmation};
use crate::harness::{Screen, Stage, Start};
use gpui::{Task, TestAppContext, point, px};
use oi_ui::components::dialog::confirm_danger;
use oi_ui::state::Route;

const TITLE: &str = "Delete all history?";
const DETAILS: &str = "Details of the item";
const TICK: &str = "I understand";
const CONFIRM: &str = "Delete history";
const WORKING: &str = "Deleting";

fn log(stage: &mut Stage<Gallery>) -> Vec<String> {
    stage.update(|gallery, _, _| std::mem::take(&mut gallery.log))
}

fn finish(stage: &mut Stage<Gallery>, outcome: Outcome) {
    stage.update(|gallery, _, _| gallery.finish.take().unwrap().send(outcome).unwrap());
}

#[gpui::test]
fn nothing_happens_before_the_box_is_ticked(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.hides(&[TITLE]);
    stage.click("Delete");
    stage.shows(&[TITLE, "This cannot be undone.", "Prices are kept."]);
    stage.click(CONFIRM);
    assert!(log(&mut stage).is_empty());
    stage.click(TICK);
    stage.click(CONFIRM);
    assert_eq!(log(&mut stage), ["confirmed"]);
}

#[gpui::test]
fn a_dialog_stays_while_it_works_and_after_a_failure(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let failure = "The disk is full";
    stage.click("Delete");
    stage.click(TICK);
    stage.click(CONFIRM);
    stage.shows(&[WORKING]);
    // Neither key nor button ends what is under way, and it is not started twice.
    stage.press("escape");
    stage.click("Keep it");
    stage.click(TICK);
    stage.click(WORKING);
    stage.shows(&[TITLE, WORKING]);
    finish(&mut stage, Err(failure.into()));
    stage.shows(&[TITLE, failure, CONFIRM]);
    stage.click(CONFIRM);
    stage.hides(&[failure]);
    finish(&mut stage, Ok(()));
    stage.hides(&[TITLE]);
    assert_eq!(log(&mut stage), ["confirmed", "confirmed"]);
    // It starts from the beginning the next time.
    stage.click("Delete");
    stage.click(CONFIRM);
    assert!(log(&mut stage).is_empty());
}

#[gpui::test]
fn the_focus_goes_in_and_comes_back(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Delete");
    // The box is the first stop in the dialog.
    stage.press("tab");
    stage.strike("space");
    stage.click(CONFIRM);
    assert_eq!(log(&mut stage), ["confirmed"]);
    finish(&mut stage, Err("No".into()));
    stage.press("escape");
    stage.hides(&[TITLE]);
    stage.strike("enter");
    stage.shows(&[TITLE]);
}

#[gpui::test]
fn tab_goes_round_inside_a_dialog(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Delete");
    // The box, "Keep it", the box again: the red button is no stop yet.
    stage.press("tab tab tab");
    stage.strike("space");
    // Backwards from the box is the red button, which is one now.
    stage.press("shift-tab");
    stage.strike("enter");
    assert_eq!(log(&mut stage), ["confirmed"]);
    finish(&mut stage, Err("No".into()));
    // From the red button forwards is the box, and unticked it stops the button.
    stage.press("tab");
    stage.strike("space");
    stage.click(CONFIRM);
    assert!(log(&mut stage).is_empty());
}

#[gpui::test]
fn the_page_behind_a_dialog_does_not_react(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let behind = stage.at("Clear filters").center();
    let edge = point(px(5.0), px(5.0));
    stage.click("Delete");
    stage.click_at(behind);
    stage.click_at(edge);
    stage.shows(&[TITLE]);
    assert!(log(&mut stage).is_empty());
    stage.click("Keep it");
    stage.hides(&[TITLE]);
    stage.click_at(behind);
    assert_eq!(log(&mut stage), ["cleared"]);
    // A dialog that only shows something closes with a click beside it, and not with one in it.
    stage.click("Details");
    stage.click(DETAILS);
    stage.shows(&[DETAILS]);
    stage.click_at(edge);
    stage.hides(&[DETAILS]);
}

#[gpui::test]
fn escape_closes_one_thing_at_a_time(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Details");
    stage.click("More");
    stage.shows(&[DETAILS, TITLE]);
    stage.press("escape");
    stage.hides(&[TITLE]);
    stage.shows(&[DETAILS]);
    stage.click("Grade");
    stage.shows(&["High"]);
    stage.press("escape");
    stage.hides(&["High"]);
    stage.shows(&[DETAILS]);
    // A choice in a list that hangs out of the dialog is not a click beside the dialog.
    stage.click("Grade");
    stage.click("High");
    stage.shows(&[DETAILS, "High"]);
    stage.press("escape");
    stage.hides(&[DETAILS]);
}

#[gpui::test]
fn the_app_has_a_layer_for_dialogs(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.cx.update(|window, cx| {
        confirm_danger(confirmation(), window, cx, |_, _| Task::ready(Ok(())));
    });
    screen.settle();
    screen.shows(&[TITLE]);
    screen.click("Watchlist");
    screen.click("Keep it");
    screen.hides(&[TITLE]);
    let route = screen.app(|app, _| app.route());
    assert_eq!(route, Route::Dashboard);
}
