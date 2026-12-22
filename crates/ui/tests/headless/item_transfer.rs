//! The bar that rises for a selection, and the bars of a year.

use crate::harness::Stage;
use crate::harness::lists::{Lists, numbered, skin};
use gpui::TestAppContext;
use oi_core::cases::types::MonthCount;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::types::StorageUnit;
use oi_core::theme::ResolvedScheme;
use oi_ui::components::monthly_bars::MonthlyBars;
use oi_ui::components::transfer_bar::TransferBar;

const WIDE: (f32, f32) = (1200.0, 800.0);
const QUESTION: &str = "Move 2 items from Inventory to Play skins?";

fn unit(id: &str, name: &str, item_count: u32) -> StorageUnit {
    StorageUnit {
        id: id.to_owned(),
        name: name.to_owned(),
        item_count,
        loaded: true,
    }
}

fn open(cx: &mut TestAppContext) -> Stage<Lists> {
    let items = numbered(6);
    Stage::new(WIDE, ResolvedScheme::Light, cx, move |_, cx| {
        let mut lists = Lists::new(&items, ItemViewMode::List, cx);
        lists.units = vec![unit("u1", "Play skins", 12), unit("u2", "Attic", 999)];
        lists.account_name = Some("Parity Main".into());
        lists
    })
}

fn bar(
    stage: &mut Stage<Lists>,
    act: impl FnOnce(&mut TransferBar, &mut gpui::Context<TransferBar>),
) {
    stage.update(|lists, _, cx| lists.bar.update(cx, act));
}

/// Two items on their way to a unit, up to the question.
fn ask(stage: &mut Stage<Lists>) {
    stage.click(&skin(5));
    stage.click(&skin(4));
    stage.click("Choose destination");
    stage.click("Play skins (12/1000)");
    stage.click("Move");
    stage.shows(&[QUESTION]);
}

#[gpui::test]
fn the_bar_takes_no_room_until_something_is_ticked(cx: &mut TestAppContext) {
    let mut stage = open(cx);
    let before = stage.at("Price").top();
    stage.hides(&["Clear", "Move"]);
    stage.click(&skin(5));
    stage.shows(&["1 selected", "Parity Main", "Clear", "Move"]);
    assert!(stage.at("Price").top() > before);
    stage.click("Clear");
    stage.hides(&["1 selected", "Clear"]);
    assert_eq!(stage.selected(), "");
    assert_eq!(stage.at("Price").top(), before);
}

#[gpui::test]
fn a_move_is_confirmed_before_it_is_asked_for(cx: &mut TestAppContext) {
    let mut stage = open(cx);
    stage.click(&skin(5));
    stage.click("Move");
    stage.hides(&["Confirm move"]);
    stage.click(&skin(5));
    ask(&mut stage);
    stage.click("Back");
    stage.hides(&[QUESTION]);
    // The focus is on the button again, and Tab finds it.
    stage.press("shift-tab tab");
    stage.strike("enter");
    stage.shows(&[QUESTION]);
    assert!(stage.log().is_empty());
    // The focus went from one button to the other.
    stage.strike("enter");
    assert_eq!(stage.log(), ["move 4,5 from inventory to u1"]);
    // A second press before the answer asks for nothing.
    stage.click("Confirm move");
    assert!(stage.log().is_empty());
    bar(&mut stage, |bar, cx| bar.answer(Ok(()), cx));
    assert_eq!(stage.selected(), "");
    stage.hides(&[QUESTION]);
}

#[gpui::test]
fn a_refused_move_can_be_tried_again(cx: &mut TestAppContext) {
    let mut stage = open(cx);
    ask(&mut stage);
    stage.click("Confirm move");
    bar(&mut stage, |bar, cx| {
        bar.answer(Err("Steam is not connected".into()), cx);
    });
    stage.shows(&["Steam is not connected", QUESTION]);
    assert_eq!(stage.selected(), "4,5");
    stage.log();
    stage.click("Confirm move");
    stage.hides(&["Steam is not connected"]);
    assert_eq!(stage.log(), ["move 4,5 from inventory to u1"]);
}

#[gpui::test]
fn a_full_unit_takes_nothing(cx: &mut TestAppContext) {
    let mut stage = open(cx);
    stage.click(&skin(5));
    stage.click(&skin(4));
    stage.click("Choose destination");
    stage.click("Attic (999/1000) \u{b7} full");
    stage.press("escape");
    stage.click("Move");
    stage.hides(&["Confirm move"]);
}

#[gpui::test]
fn a_selection_that_grows_past_the_room_takes_the_question_back(cx: &mut TestAppContext) {
    let mut stage = open(cx);
    stage.update(|lists, _, _| lists.units[0].item_count = 998);
    stage.click(&skin(5));
    stage.click(&skin(4));
    stage.click("Choose destination");
    stage.click("Play skins (998/1000)");
    stage.click("Move");
    stage.shows(&[QUESTION]);
    stage.click(&skin(3));
    stage.hides(&["Confirm move"]);
    stage.shows(&["3 selected"]);
}

#[gpui::test]
fn the_counts_of_the_months_can_be_read(cx: &mut TestAppContext) {
    let month = |month: &str, count| MonthCount {
        month: month.to_owned(),
        count,
    };
    let months = vec![month("2026-01", 1200), month("2026-02", 3)];
    let mut stage = Stage::new((400.0, 400.0), ResolvedScheme::Light, cx, move |_, _| {
        MonthlyBars::new(months)
    });
    let (high, low) = (stage.at("1,200").top(), stage.at("3").top());
    assert!(high < low, "the count of a higher bar is higher up");
    let bars = stage.at("3");
    stage.click("View monthly counts");
    assert!(
        stage.at("3").top() > bars.bottom(),
        "the list is below the bars"
    );
    stage.click("View monthly counts");
    assert_eq!(stage.at("3"), bars);
}
