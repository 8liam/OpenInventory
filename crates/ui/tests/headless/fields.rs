//! Text fields, as the user types in them.

use crate::harness::Stage;
use crate::harness::gallery::{Gallery, NAME_LENGTH};
use gpui::{ClipboardItem, Entity, EntityInputHandler, TestAppContext};
use oi_ui::components::text_field::TextField;

/// A key with the modifier that moves by words.
const WORD_LEFT: &str = if cfg!(target_os = "macos") {
    "alt-left"
} else {
    "ctrl-left"
};

type Field = fn(&Gallery) -> &Entity<TextField>;
const NAME: Field = |gallery| &gallery.name;
const SEARCH: Field = |gallery| &gallery.search;
const AMOUNT: Field = |gallery| &gallery.amount;
const CODE: Field = |gallery| &gallery.code;

fn text(stage: &mut Stage<Gallery>, field: Field) -> String {
    stage.update(|gallery, _, cx| field(gallery).read(cx).text(cx).to_string())
}

fn set(stage: &mut Stage<Gallery>, field: Field, text: &'static str) {
    stage.update(|gallery, window, cx| {
        field(gallery).update(cx, |field, cx| field.set_text(text, window, cx));
    });
}

fn log(stage: &mut Stage<Gallery>) -> Vec<String> {
    stage.update(|gallery, _, _| std::mem::take(&mut gallery.log))
}

fn paste(stage: &mut Stage<Gallery>, text: &str) {
    stage
        .cx
        .write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    stage.press("secondary-v");
}

#[gpui::test]
fn typing_tells_the_page_and_code_does_not(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    set(&mut stage, NAME, "old");
    assert!(log(&mut stage).is_empty());
    stage.click("Name");
    stage.press("end");
    stage.type_text("er");
    stage.press("enter");
    assert_eq!(
        log(&mut stage),
        ["changed olde", "changed older", "submitted"]
    );
}

#[gpui::test]
fn a_search_is_emptied_by_its_button_and_by_escape(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.hides(&["Clear"]);
    stage.click("Search items field");
    stage.type_text("ak");
    stage.click("Clear");
    stage.hides(&["Clear"]);
    // The focus is back in the field.
    stage.type_text("m4");
    assert_eq!(text(&mut stage, SEARCH), "m4");
    stage.press("escape");
    assert_eq!(text(&mut stage, SEARCH), "");
    assert_eq!(log(&mut stage).last().unwrap(), "changed ");
}

#[gpui::test]
fn a_full_field_takes_no_more_and_a_long_paste_is_cut(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    set(&mut stage, NAME, "12345678");
    stage.click("Name");
    stage.press("home");
    stage.type_text("x");
    assert_eq!(text(&mut stage, NAME), "12345678");
    set(&mut stage, NAME, "");
    log(&mut stage);
    paste(&mut stage, "Karambit | Doppler");
    assert_eq!(text(&mut stage, NAME), "Karambit");
    assert_eq!("Karambit".len(), NAME_LENGTH);
    assert_eq!(log(&mut stage), ["changed Karambit"]);
}

#[gpui::test]
fn the_keyboard_moves_by_words_selects_and_undoes(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Search items field");
    paste(&mut stage, "one two");
    stage.press(WORD_LEFT);
    stage.type_text("x");
    assert_eq!(text(&mut stage, SEARCH), "one xtwo");
    stage.press("secondary-z");
    assert_eq!(text(&mut stage, SEARCH), "one two");
    stage.press("secondary-a secondary-x");
    assert_eq!(text(&mut stage, SEARCH), "");
    let cut = stage.cx.read_from_clipboard().unwrap();
    assert_eq!(cut.text().as_deref(), Some("one two"));
}

#[gpui::test]
fn a_number_field_refuses_what_is_no_number(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let number = |stage: &mut Stage<Gallery>| {
        stage.update(|gallery, _, cx| gallery.amount.read(cx).number(cx))
    };
    stage.click("Amount");
    assert_eq!(number(&mut stage), None);
    stage.type_text("1a.5.x");
    assert_eq!(text(&mut stage, AMOUNT), "1.5");
    assert_eq!(number(&mut stage), Some(1.5));
}

#[gpui::test]
fn a_hidden_text_can_be_replaced_and_not_copied(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let before = ClipboardItem::new_string("before".to_owned());
    stage.cx.write_to_clipboard(before);
    stage.click("Code");
    stage.press("secondary-a secondary-c secondary-x");
    let kept = stage.cx.read_from_clipboard().unwrap();
    assert_eq!(kept.text().as_deref(), Some("before"));
    assert_eq!(text(&mut stage, CODE), "hunter2");
    stage.type_text("k");
    assert_eq!(text(&mut stage, CODE), "k");
}

#[gpui::test]
fn a_disabled_field_shows_its_text_and_cannot_be_reached(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    set(&mut stage, SEARCH, "karambit");
    let disable = |stage: &mut Stage<Gallery>, disabled| {
        stage.update(|gallery, _, cx| {
            gallery
                .search
                .update(cx, |field, cx| field.set_disabled(disabled, cx));
        });
    };
    disable(&mut stage, true);
    stage.shows(&["karambit"]);
    stage.hides(&["Clear"]);
    stage.click("Search items field");
    stage.type_text("x");
    assert_eq!(text(&mut stage, SEARCH), "karambit");
    // From the field before it, Tab goes to the one after it.
    stage.click("Name");
    stage.press("tab");
    stage.type_text("7");
    assert_eq!(text(&mut stage, AMOUNT), "7");
    disable(&mut stage, false);
    stage.press("shift-tab");
    stage.press("end");
    stage.type_text("x");
    assert_eq!(text(&mut stage, SEARCH), "karambitx");
    // It loses the focus with its editor. Tab then starts at the top, where the tooltip is.
    disable(&mut stage, true);
    stage.press("tab");
    stage.shows(&["Crown (Foil)"]);
}

#[gpui::test]
fn an_error_stands_below_the_field(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    let error = "This name is taken";
    let set_error = |stage: &mut Stage<Gallery>, error: Option<&'static str>| {
        stage.update(|gallery, _, cx| {
            gallery
                .name
                .update(cx, |field, cx| field.set_error(error.map(Into::into), cx));
        });
    };
    stage.hides(&[error]);
    set_error(&mut stage, Some(error));
    assert!(stage.at(error).top() >= stage.at("Name").bottom());
    set_error(&mut stage, None);
    stage.hides(&[error]);
}

/// What the system's input method does to a field. GPUI's test window has none, so this calls the
/// same functions.
#[gpui::test]
fn a_composition_counts_when_it_is_finished(cx: &mut TestAppContext) {
    let mut stage = Gallery::stage(cx);
    stage.click("Name");
    let compose = |stage: &mut Stage<Gallery>, marked: &'static str| {
        stage.update(|gallery, window, cx| {
            let editor = gallery.name.read(cx).editor().clone();
            editor.update(cx, |editor, cx| {
                editor.replace_and_mark_text_in_range(None, marked, None, window, cx);
            });
        });
    };
    compose(&mut stage, "n");
    compose(&mut stage, "\u{306b}");
    assert_eq!(text(&mut stage, NAME), "\u{306b}");
    assert!(log(&mut stage).is_empty());
    // Longer than the field may be, until it is finished.
    compose(&mut stage, "\u{306b}123456789");
    stage.update(|gallery, window, cx| {
        let editor = gallery.name.read(cx).editor().clone();
        editor.update(cx, |editor, cx| {
            editor.replace_text_in_range(None, "\u{65e5}123456789", window, cx);
        });
    });
    assert_eq!(text(&mut stage, NAME), "\u{65e5}1234567");
    assert_eq!(log(&mut stage), ["changed \u{65e5}1234567"]);
}
