//! Items as cards.

use crate::harness::Stage;
use crate::harness::lists::{Lists, numbered, skin};
use gpui::{Bounds, Pixels, TestAppContext, px};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::theme::ResolvedScheme;
use std::sync::Arc;

/// Six cards across.
const WIDE: (f32, f32) = (1200.0, 800.0);

fn open(items: Vec<Arc<ListedItem>>, cx: &mut TestAppContext) -> Stage<Lists> {
    Stage::new(WIDE, ResolvedScheme::Light, cx, move |_, cx| {
        Lists::new(&items, ItemViewMode::Grid, cx)
    })
}

/// The numbers of the cards on screen, row after row.
fn order(stage: &mut Stage<Lists>, count: usize) -> Vec<usize> {
    let mut places: Vec<(usize, Bounds<Pixels>)> = (0..count)
        .filter_map(|number| Some((number, stage.find(&skin(number))?)))
        .collect();
    places.sort_by(|(_, one), (_, other)| {
        let by_row = one.top().cmp(&other.top());
        by_row.then(one.left().cmp(&other.left()))
    });
    places.into_iter().map(|(number, _)| number).collect()
}

#[gpui::test]
fn cards_fill_rows_and_only_those_in_view_are_drawn(cx: &mut TestAppContext) {
    let mut stage = open(numbered(5000), cx);
    let shown = order(&mut stage, 5000);
    assert_eq!(shown[..7], [4999, 4998, 4997, 4996, 4995, 4994, 4993]);
    // Six in a row, some four rows in view and one below them.
    assert!((18..=36).contains(&shown.len()), "{shown:?}");
    let top = |stage: &mut Stage<Lists>, number| stage.at(&skin(number)).top();
    assert_eq!(top(&mut stage, 4999), top(&mut stage, 4994));
    assert!(top(&mut stage, 4993) > top(&mut stage, 4994));
    stage.shows(&["5,000 items"]);
}

#[gpui::test]
fn the_menu_sorts_the_cards(cx: &mut TestAppContext) {
    let mut stage = open(numbered(9), cx);
    stage.click("Price \u{2193}");
    stage.click("Float: low to high");
    assert_eq!(order(&mut stage, 9), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    stage.click("Float \u{2191}");
    stage.click("Name: Z to A");
    assert_eq!(order(&mut stage, 9), [8, 7, 6, 5, 4, 3, 2, 1, 0]);
    // The cards are one stop after the menu.
    stage.press("tab right space");
    assert_eq!(stage.selected(), "7");
}

#[gpui::test]
fn a_card_is_ticked_with_a_press_and_all_with_the_words(cx: &mut TestAppContext) {
    let mut stage = open(numbered(9), cx);
    stage.click(&skin(4));
    assert_eq!(stage.selected(), "4");
    stage.click("Select all");
    assert_eq!(stage.selected(), "0,1,2,3,4,5,6,7,8");
    stage.click("Select all");
    assert_eq!(stage.selected(), "");
}

#[gpui::test]
fn the_arrows_go_in_both_directions(cx: &mut TestAppContext) {
    let mut stage = open(numbered(600), cx);
    // A press puts the keyboard on the card.
    stage.click(&skin(599));
    stage.press("right down space");
    assert_eq!(stage.selected(), "592,599");
    stage.press("left up enter");
    assert_eq!(stage.selected(), "592");
    stage.press("end space");
    assert_eq!(stage.selected(), "0,592");
    let place = stage.at(&skin(0));
    assert!(place.bottom() < px(WIDE.1), "{place:?}");
    stage.press("home space");
    assert_eq!(stage.selected(), "0,592,599");
    stage.shows(&[&skin(599)]);
}

#[gpui::test]
fn another_width_keeps_the_card_that_was_first(cx: &mut TestAppContext) {
    let mut stage = open(numbered(600), cx);
    stage.click(&skin(599));
    stage.press("pagedown pagedown pagedown pagedown pagedown");
    let first = order(&mut stage, 600)[0];
    assert!(first < 590, "{first} is still at the top");
    stage.resize((390.0, 800.0));
    let shown = order(&mut stage, 600);
    assert!(shown[..4].contains(&first), "{first} is not in {shown:?}");
}

#[gpui::test]
fn a_new_filter_starts_at_the_top_and_a_refresh_stays(cx: &mut TestAppContext) {
    let mut stage = open(numbered(600), cx);
    stage.click(&skin(599));
    stage.press("end");
    let shown = order(&mut stage, 600);
    assert_eq!(shown.last(), Some(&0));
    let mut items = numbered(600);
    items[1] = Arc::new(ListedItem::new(ItemView {
        price: Some(1.25),
        ..ItemView::clone(&items[1])
    }));
    stage.collection(|collection, cx| collection.set_items(&items, cx));
    assert_eq!(order(&mut stage, 600), shown);
    stage.shows(&["$1.25"]);
    stage.filter(|filter| filter.category = Some("Rifles".to_owned()));
    assert_eq!(order(&mut stage, 600)[..2], [598, 596]);
    stage.filter(|filter| filter.query = "no such item".to_owned());
    stage.shows(&["No items", "0 items"]);
}
