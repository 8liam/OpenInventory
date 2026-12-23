//! Selects, segmented controls, chips and tooltips.

use crate::harness::Stage;
use crate::harness::gallery::{Gallery, STICKER};
use gpui::{Bounds, Pixels, TestAppContext, point, px, size};
use std::time::Duration;

const LIST: [&str; 2] = ["Item name", "Float"];
const TIP: &str = "Crown (Foil)";

fn log(stage: &mut Stage<Gallery>) -> Vec<String> {
    stage.update(|gallery, _, _| std::mem::take(&mut gallery.log))
}

/// On nothing that reacts.
fn beside() -> gpui::Point<Pixels> {
    point(px(5.0), px(5.0))
}

#[gpui::test]
fn a_select_opens_and_closes_with_the_pointer(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.hides(&LIST);
    stage.click("Sort by");
    stage.shows(&LIST);
    // A second press on the trigger does not open it again.
    stage.click("Sort by");
    stage.hides(&LIST);
    stage.click("Sort by");
    stage.click_at(beside());
    stage.hides(&LIST);
    stage.click("Sort by");
    stage.click("Float");
    stage.shows(&LIST);
    assert!(log(&mut stage).is_empty(), "a disabled option was chosen");
    stage.click("Item name");
    stage.hides(&["Float"]);
    assert_eq!(log(&mut stage), ["sort name"]);
}

#[gpui::test]
fn a_select_works_from_the_keyboard(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Sort by");
    stage.press("escape");
    stage.hides(&LIST);
    // The trigger has the focus, so the arrow opens the list. The disabled option is passed over.
    stage.press("down");
    stage.shows(&LIST);
    stage.press("down");
    stage.strike("enter");
    stage.hides(&["Float"]);
    assert_eq!(log(&mut stage), ["sort name"]);
    stage.press("up home space");
    stage.hides(&LIST);
    assert_eq!(log(&mut stage), ["sort price"]);
    stage.strike("space");
    stage.shows(&LIST);
}

#[gpui::test]
fn tab_closes_a_list_and_goes_on_from_its_trigger(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Sort by");
    stage.press("tab");
    stage.hides(&LIST);
    // The next stop is the other select.
    stage.press("down");
    stage.shows(&["Kilowatt"]);
    // Backwards it goes on from the trigger as well, so one press is enough.
    stage.press("shift-tab down");
    stage.hides(&["Kilowatt"]);
    stage.shows(&LIST);
}

#[gpui::test]
fn a_long_list_is_searched(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Case");
    stage.shows(&["Kilowatt", "Gamma"]);
    stage.type_text("br");
    stage.shows(&["Breakout"]);
    stage.hides(&["Kilowatt", "Gamma"]);
    stage.press("down enter");
    assert_eq!(stage.update(|gallery, _, _| gallery.case), 1);
    stage.hides(&["Bravo"]);

    stage.click("Case");
    // Space is a letter here and chooses nothing.
    stage.type_text("danger");
    stage.press("space");
    stage.type_text("z");
    stage.shows(&["Danger Zone"]);
    stage.type_text("z");
    stage.shows(&["No matches"]);
    stage.press("enter backspace enter");
    stage.hides(&["No matches"]);
    assert_eq!(stage.update(|gallery, _, _| gallery.case), 4);
}

#[gpui::test]
fn a_list_opens_where_there_is_room(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Sort by");
    let trigger = stage.at("Sort by");
    assert!(stage.at("Item name").top() > trigger.bottom());
    // Close to the lower edge it opens upwards. A resize closes it first.
    let height = f32::from(trigger.bottom()) + 20.0;
    stage.resize((720.0, height));
    stage.hides(&LIST);
    stage.click("Sort by");
    assert!(stage.at("Item name").bottom() < trigger.top());
}

#[gpui::test]
fn a_disabled_select_does_not_open(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.update(|gallery, _, cx| {
        gallery.disabled = true;
        cx.notify();
    });
    stage.click("Sort by");
    stage.press("down");
    stage.hides(&LIST);
}

#[gpui::test]
fn segments_are_one_stop_and_the_arrows_choose(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Dark");
    stage.press("right");
    stage.press("right");
    stage.press("left");
    stage.press("home");
    assert_eq!(
        log(&mut stage),
        [
            "scheme dark",
            "scheme system",
            "scheme light",
            "scheme system",
            "scheme light",
        ]
    );
    // One Tab leaves the group and reaches the tabs, whose arrows then work.
    stage.press("tab right");
    assert_eq!(stage.update(|gallery, _, _| gallery.tab), "Rarity");
    stage.press("tab end");
    assert_eq!(stage.update(|gallery, _, _| gallery.view), "grid");
    // Back into a group goes to its taken segment.
    stage.press("shift-tab right");
    assert_eq!(stage.update(|gallery, _, _| gallery.tab), "Wear");
    stage.click("List");
    assert_eq!(stage.update(|gallery, _, _| gallery.view), "list");
}

#[gpui::test]
fn a_chip_can_be_pressed_or_removed(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("0.0123");
    stage.click("Old price");
    assert!(log(&mut stage).is_empty());
    stage.click("Note");
    stage.click("Remove tag");
    stage.strike("enter");
    assert_eq!(log(&mut stage), ["note", "removed", "removed"]);
    stage.update(|gallery, _, cx| {
        gallery.removing = true;
        cx.notify();
    });
    stage.click("Remove tag");
    stage.strike("enter");
    assert!(log(&mut stage).is_empty());
}

#[gpui::test]
fn the_way_out_of_an_empty_list_works(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.shows(&["No trades yet", "They show here after the next sync."]);
    stage.click("Clear filters");
    assert_eq!(log(&mut stage), ["cleared"]);
}

fn sticker(stage: &mut Stage<Gallery>) -> Bounds<Pixels> {
    let letter = stage.at("S");
    Bounds::new(letter.origin, size(px(24.0), px(24.0)))
}

#[gpui::test]
fn a_tooltip_waits_for_the_pointer_to_stay(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let trigger = sticker(&mut stage);
    stage.hover(trigger.center());
    stage.wait(Duration::from_millis(200));
    stage.hides(&[TIP]);
    stage.hover(beside());
    stage.wait(Duration::from_millis(400));
    stage.hides(&[TIP]);
    stage.hover(trigger.center());
    stage.wait(Duration::from_millis(301));
    stage.shows(&["STICKER", TIP, "Slot 2"]);
    assert!(stage.at("Slot 2").bottom() < trigger.top());
    stage.press("escape");
    stage.hides(&[TIP]);
    stage.hover(beside());
    stage.hover(trigger.center());
    stage.wait(Duration::from_millis(301));
    stage.shows(&[TIP]);
    stage.hover(beside());
    stage.hides(&[TIP]);
}

#[gpui::test]
fn a_tooltip_opens_at_once_for_the_keyboard(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    assert!(STICKER.ends_with(TIP));
    // It is the first stop of the window.
    stage.press("tab");
    stage.shows(&["STICKER", TIP]);
    stage.press("tab");
    stage.hides(&[TIP]);
}
