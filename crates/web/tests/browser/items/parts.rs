//! The behaviour tests of the smaller item components, ported.

use super::samples::{OutOfSight, Routed, listed, sample, sticker, view_of};
use crate::support::{
    all, button, click, exists, find, fire, maybe, mount, settle, shows_text, text_of, type_text,
};
use leptos::prelude::*;
use oi_core::copy;
use oi_core::items::dashboard_types::Holding;
use oi_core::items::types::ItemView;
use oi_core::settings::config::FloatThresholdId;
use oi_core::utils::format::format_float;
use oi_web::components::float_bar::FloatBar;
use oi_web::components::highlight_player::HighlightPlayer;
use oi_web::components::holdings_table::HoldingsTable;
use oi_web::components::item_highlights::{HighlightChips, ItemHighlights, ItemTierBadge};
use oi_web::components::item_label::ItemLabel;
use oi_web::components::item_note_chip::{ItemNoteChip, REMOVE_LABEL};
use oi_web::components::item_search::ItemSearch;
use oi_web::components::item_thumb::ItemThumb;
use oi_web::stores::{reset_settings, update_settings};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlButtonElement, HtmlDialogElement, HtmlInputElement};

fn number_of(element: &web_sys::Element, name: &str) -> String {
    element.get_attribute(name).unwrap()
}

#[wasm_bindgen_test]
async fn a_thumb_that_loaded_before_shows_at_once_the_next_time() {
    let _far_away = OutOfSight::new();
    let thumb = || view! { <ItemThumb image_url="/seen-before.png" size=40 /> };
    let host = mount(thumb).await;
    fire(&find(&host, "img"), "load").await;
    drop(host);
    let host = mount(thumb).await;
    assert!(!exists(&host, ".skeleton"));
    assert!(find(&host, "img").class_list().contains("opacity-100"));
}

#[wasm_bindgen_test]
async fn a_thumb_forgets_a_failure_when_its_image_changes() {
    let _far_away = OutOfSight::new();
    let url = RwSignal::new("/gone.png".to_owned());
    let host = mount(move || view! { <ItemThumb image_url=url size=40 /> }).await;
    let image = find(&host, "img");
    fire(&image, "error").await;
    assert!(image.has_attribute("hidden"));
    assert!(exists(&host, "svg"));
    let width = find(&host, "div").style().get_property_value("width");
    assert_eq!(width.unwrap(), "40px");
    url.set("/other.png".to_owned());
    settle().await;
    assert!(!image.has_attribute("hidden"));
    assert!(!exists(&host, "svg"));
    assert_eq!(image.get_attribute("src").as_deref(), Some("/other.png"));
}

#[wasm_bindgen_test]
async fn a_label_draws_an_image_only_when_it_has_one() {
    let url = RwSignal::new(None::<String>);
    let host = mount(move || {
        let image_url = Signal::derive(move || url.get());
        view! { <ItemLabel name="X" image_url=image_url size=32 /> }
    })
    .await;
    assert!(!exists(&host, "img"));
    url.set(Some("/x.png".to_owned()));
    settle().await;
    assert_eq!(all(&host, "img").len(), 1);
}

#[wasm_bindgen_test]
async fn a_float_bar_clamps_to_its_scale() {
    let value = RwSignal::new(0.12);
    let host = mount(move || view! { <FloatBar value=value value_text="x" /> }).await;
    let meter = find(&host, "[role=meter]");
    assert_eq!(number_of(&meter, "aria-valuenow"), "0.12");
    for (float, shown) in [(1.7, "1"), (-0.2, "0")] {
        value.set(float);
        settle().await;
        assert_eq!(number_of(&meter, "aria-valuenow"), shown);
    }
}

#[wasm_bindgen_test]
async fn a_note_can_be_removed_unless_that_is_already_happening() {
    let removed = RwSignal::new(0);
    let removing = RwSignal::new(false);
    let host = mount(move || {
        view! {
            <ItemNoteChip
                note="x"
                on_remove=move |()| removed.update(|count| *count += 1)
                removing=removing
            />
        }
    })
    .await;
    click(&button(&host, REMOVE_LABEL)).await;
    assert_eq!(removed.get_untracked(), 1);
    removing.set(true);
    settle().await;
    let remove: HtmlButtonElement = button(&host, REMOVE_LABEL).unchecked_into();
    assert!(remove.disabled());
}

#[wasm_bindgen_test]
async fn a_search_reports_typing_and_clears() {
    let value = RwSignal::new(String::new());
    let seen = RwSignal::new(Vec::<String>::new());
    let host = mount(move || {
        let on_change = move |text: String| {
            seen.update(|seen| seen.push(text.clone()));
            value.set(text);
        };
        view! { <ItemSearch value=value on_change=on_change /> }
    })
    .await;
    let field = find(&host, "input[type=search]");
    assert_eq!(
        field.get_attribute("aria-label").as_deref(),
        Some(copy::common::SEARCH_PLACEHOLDER)
    );
    assert!(!exists(&host, "button"));
    field.focus().unwrap();
    type_text("a").await;
    type_text("ab").await;
    click(&button(&host, copy::tradeup::CLEAR)).await;
    assert_eq!(seen.get_untracked(), ["a", "ab", ""]);
    assert_eq!(field.unchecked_into::<HtmlInputElement>().value(), "");
    assert!(!exists(&host, "button"));
}

#[wasm_bindgen_test]
async fn the_player_loads_its_video_only_while_open() {
    let host = mount(|| view! { <HighlightPlayer video_url="/v.webm" title="Charm" /> }).await;
    assert!(!exists(&host, "video"));
    let play = format!("{}: Charm", copy::highlight::PLAY);
    click(&button(&host, &play)).await;
    let dialog: HtmlDialogElement = find(&host, "dialog").unchecked_into();
    assert!(dialog.open());
    let video = find(&host, "video");
    assert_eq!(video.get_attribute("src").as_deref(), Some("/v.webm"));
    // A click on the video stays; one on the backdrop closes.
    click(&video).await;
    assert!(dialog.open());
    click(&dialog).await;
    crate::support::until(|| maybe(&host, "video").is_none()).await;
    assert!(!dialog.open());
}

#[wasm_bindgen_test]
async fn highlight_chips_show_the_float_and_count_what_is_folded() {
    let crafted = listed(ItemView {
        stickers: vec![sticker("Sticker | Crown (Foil)", None)],
        ..view_of("lowFloat")
    });
    let host = mount(move || {
        view! { <ItemHighlights item=crafted chips=HighlightChips::Count(1) /> }
    })
    .await;
    assert!(shows_text(&host, &format_float(0.0004)));
    assert!(shows_text(&host, &copy::items::more_highlights(1)));
    let host = mount(|| view! { <ItemTierBadge item=sample("plain") /> }).await;
    assert_eq!(text_of(&host), "");
}

#[wasm_bindgen_test]
async fn highlight_chips_judge_floats_by_the_setting() {
    let chips = || view! { <ItemHighlights item=sample("lowFloat") /> };
    let float = format_float(0.0004);
    let host = mount(chips).await;
    assert!(shows_text(&host, &float));
    drop(host);
    update_settings(|settings| settings.float_threshold = FloatThresholdId::Off);
    let host = mount(chips).await;
    reset_settings();
    assert!(!shows_text(&host, &float));
}

#[wasm_bindgen_test]
async fn holdings_link_to_a_search_and_follow_new_data() {
    let holding = |name: &str, count, total_value| Holding {
        name: name.to_owned(),
        image_url: None,
        rarity_color: None,
        count,
        unit_price: 1.5,
        total_value,
    };
    let holdings = RwSignal::new(vec![holding("Case A", 3, 4.5), holding("Case B", 1, 1.5)]);
    let host = mount(move || {
        view! {
            <Routed>
                <HoldingsTable holdings=holdings currency="USD" />
            </Routed>
        }
    })
    .await;
    let rows = all(&host, "tbody tr");
    assert_eq!(rows.len(), 2);
    assert_eq!(text_of(&rows[0]), "Case A3$1.50$4.50");
    let links = all(&rows[0], "a");
    assert_eq!(
        links[0].get_attribute("href").as_deref(),
        Some("/items?q=Case+A")
    );
    holdings.set(vec![holding("Case A", 4, 6.0)]);
    settle().await;
    assert_eq!(all(&host, "tbody tr"), rows[..1]);
    assert_eq!(text_of(&rows[0]), "Case A4$1.50$6.00");
}
