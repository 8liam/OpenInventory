//! Items as a table: order, filter, selection, keyboard and the narrow layout.

use crate::harness::Stage;
use crate::harness::lists::{Lists, numbered, skin};
use crate::harness::test_items::test_item;
use gpui::{Modifiers, TestAppContext, point, px};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::{CharmView, ItemView};
use oi_core::items::view_mode::ItemViewMode;
use oi_core::theme::ResolvedScheme;
use oi_ui::components::item_collection::Place;
use std::sync::Arc;

const WIDE: (f32, f32) = (1200.0, 800.0);
const NARROW: (f32, f32) = (390.0, 800.0);

fn open(items: Vec<Arc<ListedItem>>, cx: &mut TestAppContext) -> Stage<Lists> {
    Stage::new(WIDE, ResolvedScheme::Light, cx, move |_, cx| {
        Lists::new(&items, ItemViewMode::List, cx)
    })
}

/// The numbers of the items on screen from the top down.
fn order(stage: &mut Stage<Lists>, count: usize) -> Vec<usize> {
    let mut places: Vec<_> = (0..count)
        .filter_map(|number| Some((number, stage.find(&skin(number))?.top())))
        .collect();
    places.sort_by_key(|(_, top)| *top);
    places.into_iter().map(|(number, _)| number).collect()
}

fn listed(item: ItemView) -> Arc<ListedItem> {
    Arc::new(ListedItem::new(item))
}

#[gpui::test]
fn headings_sort_and_say_which_way(cx: &mut TestAppContext) {
    let mut items = numbered(4);
    items.push(listed(test_item("x", "AK-47 | Skin 00004")));
    let mut stage = open(items, cx);
    // The most valuable first, and what has no price last in both directions.
    assert_eq!(order(&mut stage, 5), [3, 2, 1, 0, 4]);
    stage.click("Price");
    assert_eq!(order(&mut stage, 5), [0, 1, 2, 3, 4]);
    stage.click("Item");
    assert_eq!(order(&mut stage, 5), [4, 3, 2, 1, 0]);
    stage.click("Item");
    assert_eq!(order(&mut stage, 5), [0, 1, 2, 3, 4]);
}

#[gpui::test]
fn five_thousand_items_draw_a_screenful(cx: &mut TestAppContext) {
    let mut stage = open(numbered(5000), cx);
    let shown = order(&mut stage, 5000);
    // The rows are 64px high in a window of 800px.
    assert!((8..=12).contains(&shown.len()), "{shown:?}");
    assert_eq!(shown[..3], [4999, 4998, 4997]);
    stage.shows(&["5,000 rows"]);
}

#[gpui::test]
fn a_press_ticks_and_shift_ticks_up_to_there(cx: &mut TestAppContext) {
    let mut stage = open(numbered(8), cx);
    stage.click(&skin(6));
    assert_eq!(stage.selected(), "6");
    let place = stage.at(&skin(3)).center();
    stage.cx.simulate_click(place, Modifiers::shift());
    stage.settle();
    assert_eq!(stage.selected(), "3,4,5,6");
    // The range starts at the row that was pressed without Shift.
    let place = stage.at(&skin(7)).center();
    stage.cx.simulate_click(place, Modifiers::shift());
    stage.settle();
    assert_eq!(stage.selected(), "3,4,5,6,7");
    stage.click(&skin(5));
    assert_eq!(stage.selected(), "3,4,6,7");
}

#[gpui::test]
fn the_box_in_the_header_ticks_all_and_then_none(cx: &mut TestAppContext) {
    let mut stage = open(numbered(3), cx);
    // The bar above the list moves it, so the place is asked for each time.
    let tick_all = |stage: &mut Stage<Lists>| {
        let header = stage.at("Item").center().y;
        stage.click_at(point(px(16.0 + 1.0 + 16.0 + 8.0), header));
    };
    stage.click(&skin(1));
    // Half-checked, it ticks the rest.
    tick_all(&mut stage);
    assert_eq!(stage.selected(), "0,1,2");
    tick_all(&mut stage);
    assert_eq!(stage.selected(), "");
}

#[gpui::test]
fn what_a_filter_hides_is_not_selected(cx: &mut TestAppContext) {
    let mut stage = open(numbered(6), cx);
    stage.click(&skin(4));
    stage.click(&skin(3));
    assert_eq!(stage.selected(), "3,4");
    stage.filter(|filter| filter.category = Some("Rifles".to_owned()));
    assert_eq!(order(&mut stage, 6), [4, 2, 0]);
    assert_eq!(stage.selected(), "4");
    // Another tick lets go of what is out of sight, so nothing unseen is moved later.
    stage.click(&skin(2));
    stage.filter(|_| {});
    assert_eq!(stage.selected(), "2,4");
}

#[gpui::test]
fn a_new_filter_starts_at_the_top_and_a_refresh_stays(cx: &mut TestAppContext) {
    let mut stage = open(numbered(200), cx);
    stage.click(&skin(199));
    stage.press("end");
    assert_eq!(order(&mut stage, 200).last(), Some(&0));
    let shown = order(&mut stage, 200);
    // The same items again, and one of them has another price.
    let mut items = numbered(200);
    items[1] = listed(ItemView {
        price: Some(1.25),
        ..ItemView::clone(&items[1])
    });
    stage.collection(|collection, cx| collection.set_items(&items, cx));
    assert_eq!(order(&mut stage, 200), shown);
    stage.shows(&["$1.25"]);
    stage.filter(|filter| filter.category = Some("Rifles".to_owned()));
    assert_eq!(order(&mut stage, 200)[..2], [198, 196]);
}

#[gpui::test]
fn the_keyboard_walks_the_rows(cx: &mut TestAppContext) {
    let mut stage = open(numbered(100), cx);
    stage.click("Price");
    // The columns that sort, then the rows.
    stage.press("tab");
    stage.press("down down space");
    assert_eq!(stage.selected(), "2");
    stage.press("up enter");
    assert_eq!(stage.selected(), "1,2");
    stage.press("end space");
    assert_eq!(stage.selected(), "1,2,99");
    assert_eq!(order(&mut stage, 100).last(), Some(&99));
    stage.press("home space");
    assert_eq!(stage.selected(), "0,1,2,99");
}

#[gpui::test]
fn a_narrow_table_sorts_with_a_menu(cx: &mut TestAppContext) {
    let mut stage = open(numbered(4), cx);
    stage.shows(&["Location", "Type", "Float"]);
    stage.resize(NARROW);
    stage.hides(&["Location", "Type", "Float", "Item"]);
    stage.click("Price \u{2193}");
    stage.click("Name: A to Z");
    assert_eq!(order(&mut stage, 4), [0, 1, 2, 3]);
    // The order outlives the menu.
    stage.resize(WIDE);
    assert_eq!(order(&mut stage, 4), [0, 1, 2, 3]);
}

#[gpui::test]
fn a_press_on_a_button_in_a_row_does_not_tick_it(cx: &mut TestAppContext) {
    let video = CharmView {
        name: "Souvenir Charm".to_owned(),
        image_url: None,
        pattern: Some(5),
        video_url: Some("https://videos.test/a.webm".to_owned()),
        market_hash_name: None,
        price: Some(0.37),
    };
    let item = ItemView {
        wear: Some(0.5),
        price: Some(20.0),
        charms: vec![video],
        note: Some("from a friend".to_owned()),
        // A charm with the item's own name would be the item itself.
        market_hash_name: Some("AWP | Asiimov (Battle-Scarred)".to_owned()),
        ..test_item("a", "AWP | Asiimov")
    };
    let mut stage = open(vec![listed(item)], cx);
    stage.shows(&["Asiimov", "#5", "$20.00", "+ $0.37", "from a friend"]);
    stage.click("Inspect: AWP | Asiimov");
    stage.click("Play highlight");
    assert_eq!(stage.log(), ["inspect a", "play Souvenir Charm"]);
    assert_eq!(stage.selected(), "");
}

#[gpui::test]
fn highlights_open_beside_their_row(cx: &mut TestAppContext) {
    let item = |id: &str, name: &str| ItemView {
        wear: Some(0.001),
        min_wear: Some(0.0),
        max_wear: Some(1.0),
        paint_seed: Some(321),
        price: Some(5.0),
        ..test_item(id, name)
    };
    let mut items = numbered(60);
    items.push(listed(ItemView {
        price: Some(1000.0),
        ..item("top", "AWP | Asiimov")
    }));
    let mut stage = open(items, cx);
    let button = "Highlights for AWP | Asiimov: 1 reason";
    let panel = ["Why it stands out", "#321", "0.001000000"];
    stage.hides(&panel);
    // From the last heading over the rows to the first row's button.
    stage.click("Price");
    stage.click("Price");
    stage.press("tab tab");
    stage.strike("enter");
    stage.shows(&panel);
    stage.press("escape");
    stage.hides(&panel);
    stage.click(button);
    stage.shows(&panel);
    assert_eq!(stage.selected(), "");
    stage.press("escape");
    stage.hides(&panel);
    // The button has the focus again.
    stage.strike("enter");
    stage.shows(&panel);
    // The panel goes with its row.
    stage.filter(|filter| filter.query = "skin".to_owned());
    stage.hides(&panel);
}

#[gpui::test]
fn a_place_is_one_of_one_account(cx: &mut TestAppContext) {
    let of = |id: &str, name: &str, account: &str| {
        listed(ItemView {
            account_id: account.to_owned(),
            ..test_item(id, name)
        })
    };
    let items = vec![of("a", "Case A", "1"), of("b", "Case B", "2")];
    let mut stage = open(items, cx);
    stage.shows(&["Case A", "Case B"]);
    stage.filter(|filter| {
        filter.place = Some(Place {
            account_id: "2".to_owned(),
            location_id: "inventory".to_owned(),
        });
    });
    stage.hides(&["Case A"]);
    stage.shows(&["Case B", "1 row"]);
    stage.filter(|filter| filter.query = "no such item".to_owned());
    stage.shows(&["No rows", "0 rows"]);
}
