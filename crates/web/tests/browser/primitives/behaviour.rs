//! The behaviour tests beside the React components, ported.

use crate::support::{
    all, button, click, exists, find, fire, focused, maybe, mount, press, settle, shows_text,
    sleep, type_text,
};
use leptos::prelude::*;
use oi_web::components::button::Button;
use oi_web::components::chip::Chip;
use oi_web::components::filtered_empty::FilteredEmpty;
use oi_web::components::load_error::{self, LoadError};
use oi_web::components::metric::Metric;
use oi_web::components::page_header::{HEADING_ID, PageHeader};
use oi_web::components::panel::Panel;
use oi_web::components::pill::Pill;
use oi_web::components::reveal::{self, Reveal};
use oi_web::components::segmented_control::{SegmentedControl, SegmentedOption};
use oi_web::dom::{controlled_checkbox, controlled_input};
use oi_web::view::Slot;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlInputElement;

fn counter() -> (RwSignal<u32>, impl Fn(()) + Copy + Send + Sync + 'static) {
    let count = RwSignal::new(0);
    (count, move |()| count.update(|count| *count += 1))
}

#[wasm_bindgen_test]
async fn a_button_fires_its_click_and_a_disabled_one_does_not() {
    let (clicks, count) = counter();
    let disabled = RwSignal::new(false);
    let host = mount(move || {
        view! { <Button disabled=disabled on:click=move |_| count(())>"Save"</Button> }
    })
    .await;
    let save = button(&host, "Save");
    assert_eq!(save.get_attribute("type").as_deref(), Some("button"));
    click(&save).await;
    assert_eq!(clicks.get_untracked(), 1);
    disabled.set(true);
    settle().await;
    click(&save).await;
    assert_eq!(clicks.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn a_chip_with_an_action_is_a_named_button() {
    let (clicks, count) = counter();
    let host = mount(move || {
        view! { <Chip aria_label="Open note" on_click=count>"Note"</Chip> }
    })
    .await;
    click(&button(&host, "Open note")).await;
    assert_eq!(clicks.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn a_chips_remove_button_does_not_reach_what_is_around_the_chip() {
    let (removed, remove) = counter();
    let (outside, count) = counter();
    let host = mount(move || {
        view! {
            <div on:click=move |_| count(())>
                <Chip on_remove=remove remove_label="Remove tag">"Tag"</Chip>
            </div>
        }
    })
    .await;
    click(&button(&host, "Remove tag")).await;
    assert_eq!((removed.get_untracked(), outside.get_untracked()), (1, 0));
}

#[wasm_bindgen_test]
async fn a_pill_reports_its_pressed_state_and_clicks() {
    let (clicks, count) = counter();
    let active = RwSignal::new(false);
    let host = mount(move || view! { <Pill active=active on_click=count>"Rifles"</Pill> }).await;
    let pill = button(&host, "Rifles");
    assert_eq!(pill.get_attribute("aria-pressed").as_deref(), Some("false"));
    assert!(!exists(&host, "svg"));
    active.set(true);
    settle().await;
    assert_eq!(pill.get_attribute("aria-pressed").as_deref(), Some("true"));
    assert!(exists(&host, "svg"));
    click(&pill).await;
    assert_eq!(clicks.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn filtered_empty_offers_its_action() {
    let (cleared, clear) = counter();
    let host = mount(move || {
        view! { <FilteredEmpty title="No match" body="Hidden" action_label="Clear" on_action=clear /> }
    })
    .await;
    assert!(exists(&host, "[role=status]"));
    click(&button(&host, "Clear")).await;
    assert_eq!(cleared.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn load_error_retries_but_not_while_retrying() {
    let (retries, retry) = counter();
    let retrying = RwSignal::new(false);
    let host = mount(move || {
        view! { <LoadError message="Server down" on_retry=retry retrying=retrying /> }
    })
    .await;
    assert!(shows_text(&host, load_error::DEFAULT_TITLE));
    let again = button(&host, load_error::RETRY);
    click(&again).await;
    assert_eq!(retries.get_untracked(), 1);
    retrying.set(true);
    settle().await;
    assert_eq!(button(&host, load_error::RETRYING), again);
    assert!(!again.has_attribute("disabled"));
    assert_eq!(focused().as_ref(), Some(&again));
    click(&again).await;
    assert_eq!(retries.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn metric_shows_a_detail_only_while_there_is_one() {
    let detail = RwSignal::new(None::<Slot>);
    let host = mount(move || view! { <Metric label="Total" value="1" detail=detail /> }).await;
    assert_eq!(all(&host, "p").len(), 2);
    detail.set(Some(Slot::new(|| "+5%")));
    settle().await;
    assert!(shows_text(&host, "+5%"));
}

#[wasm_bindgen_test]
async fn page_header_titles_the_page_and_can_take_focus() {
    let host = mount(|| view! { <PageHeader title="Items" /> }).await;
    let heading = find(&host, "h1");
    assert_eq!(heading.id(), HEADING_ID);
    heading.focus().unwrap();
    assert_eq!(focused(), Some(heading));
}

#[wasm_bindgen_test]
async fn a_panels_action_survives_a_new_title() {
    let title = RwSignal::new("1 of 10".to_owned());
    let host = mount(move || {
        view! {
            <Panel title=title action=|| view! { <button type="button">"More"</button> }>
                "body"
            </Panel>
        }
    })
    .await;
    let more = button(&host, "More");
    title.set("2 of 10".to_owned());
    settle().await;
    assert_eq!(find(&host, "h2").inner_text(), "2 of 10");
    assert_eq!(button(&host, "More"), more);
}

fn options() -> Vec<SegmentedOption<&'static str>> {
    [("a", "Alpha"), ("b", "Bravo"), ("c", "Charlie")]
        .map(|(id, label)| SegmentedOption {
            id,
            label: label.to_owned(),
        })
        .into()
}

#[wasm_bindgen_test]
async fn segmented_control_selects_by_click() {
    let value = RwSignal::new("a");
    let host = mount(move || {
        view! {
            <SegmentedControl
                aria_label="Mode"
                value=value
                options=options()
                on_change=move |id| value.set(id)
            />
        }
    })
    .await;
    click(&button(&host, "Charlie")).await;
    assert_eq!(value.get_untracked(), "c");
    assert_eq!(button(&host, "Charlie").tab_index(), 0);
    assert_eq!(button(&host, "Alpha").tab_index(), -1);
}

#[wasm_bindgen_test]
async fn segmented_control_moves_and_wraps_with_the_arrow_keys() {
    let value = RwSignal::new("c");
    let host = mount(move || {
        view! {
            <SegmentedControl
                aria_label="Mode"
                value=value
                options=options()
                on_change=move |id| value.set(id)
            />
        }
    })
    .await;
    button(&host, "Charlie").focus().unwrap();
    press("ArrowRight").await;
    assert_eq!(value.get_untracked(), "a");
    assert_eq!(focused(), Some(button(&host, "Alpha")));
    press("End").await;
    assert_eq!(value.get_untracked(), "c");
}

#[wasm_bindgen_test]
async fn reveal_keeps_its_content_until_it_has_closed() {
    let open = RwSignal::new(true);
    let host = mount(move || view! { <Reveal open=open>"hello"</Reveal> }).await;
    let root = find(&host, "div");
    fire(&root, "transitionend").await;
    assert!(
        root.first_element_child()
            .unwrap()
            .class_name()
            .contains("overflow-visible")
    );
    open.set(false);
    settle().await;
    assert!(shows_text(&host, "hello"));
    assert!(root.has_attribute("inert"));
    assert_eq!(root.get_attribute("aria-hidden").as_deref(), Some("true"));
    sleep(reveal::DURATION * 2).await;
    assert!(!shows_text(&host, "hello"));
    open.set(true);
    settle().await;
    assert!(shows_text(&host, "hello"));
    assert!(maybe(&host, "[inert]").is_none());
}

#[wasm_bindgen_test]
async fn reveal_reopened_while_closing_stays_open() {
    let open = RwSignal::new(true);
    let host = mount(move || view! { <Reveal open=open>"hello"</Reveal> }).await;
    open.set(false);
    settle().await;
    open.set(true);
    sleep(reveal::DURATION * 2).await;
    assert!(shows_text(&host, "hello"));
}

#[wasm_bindgen_test]
async fn a_controlled_input_shows_only_what_its_handler_accepted() {
    let text = RwSignal::new("12".to_owned());
    let accept = move |typed: String| {
        if typed.chars().all(|typed| typed.is_ascii_digit()) {
            text.set(typed);
        }
    };
    let on_input = controlled_input(text.into(), Callback::new(accept));
    let host = mount(move || view! { <input prop:value=text on:input=on_input /> }).await;
    let field: HtmlInputElement = find(&host, "input").unchecked_into();
    field.focus().unwrap();
    type_text("12x").await;
    assert_eq!(field.value(), "12");
    type_text("123").await;
    assert_eq!(field.value(), "123");
}

#[wasm_bindgen_test]
async fn a_controlled_checkbox_stays_as_it_is_when_its_handler_refuses() {
    let on_change = controlled_checkbox(Signal::stored(false), Callback::new(|_| ()));
    let host = mount(move || view! { <input type="checkbox" on:change=on_change /> }).await;
    let checkbox: HtmlInputElement = find(&host, "input").unchecked_into();
    click(&checkbox).await;
    assert!(!checkbox.checked());
}
