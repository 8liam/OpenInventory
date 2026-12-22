//! `select.test.tsx`, ported, and the select's DOM against what React rendered.

use crate::support::{
    Golden, all, click, exists, find, focused, maybe, mount, named, press, settle, shows_text,
    text_of, type_text,
};
use leptos::prelude::*;
use oi_web::components::select::{
    NO_MATCHES, SEARCH_PLACEHOLDER, SEARCH_THRESHOLD, Select, SelectOption,
};
use oi_web::icons;
use oi_web::view::Slot;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/select.json");
const TRIGGER: &str = "[role=combobox]";
const LIST: &str = "[role=listbox]";
const OPTION: &str = "[role=option]";
const SEARCH: &str = "input";

fn text(value: &str) -> Option<String> {
    Some(value.to_owned())
}

fn option(id: &str, label: &str) -> SelectOption {
    SelectOption {
        id: id.to_owned(),
        label: label.to_owned(),
        ..SelectOption::default()
    }
}

fn few() -> Vec<SelectOption> {
    vec![
        SelectOption {
            detail: text("3"),
            leading: Some(Slot::new(|| view! { <i>"*"</i> })),
            ..option("a", "Alpha")
        },
        SelectOption {
            hint: text("second"),
            trigger_label: text("B"),
            trigger_detail: text("…1234"),
            ..option("b", "Bravo")
        },
        SelectOption {
            disabled: true,
            ..option("c", "Charlie")
        },
    ]
}

fn many(count: usize) -> Vec<SelectOption> {
    (0..count)
        .map(|index| option(&format!("id-{index}"), &format!("Option {index}")))
        .collect()
}

/// Mounts a select that records what is picked.
macro_rules! mount_select {
    ($options:expr, $value:expr) => {{
        let picked = RwSignal::new(Vec::<String>::new());
        let options = $options;
        let host = mount(move || {
            view! {
                <Select
                    aria_label="Pick"
                    value=$value.to_owned()
                    options=options
                    on_change=move |id: String| picked.update(|picked| picked.push(id))
                    class="w-40"
                    described_by="note"
                />
            }
        })
        .await;
        (host, picked)
    }};
}

async fn open(host: &HtmlElement) {
    click(&find(host, TRIGGER)).await;
}

/// The list's place depends on the page it is laid out in, so it is checked natively and copied
/// from the golden here.
fn same_place(host: &HtmlElement, name: &str) {
    let golden: serde_json::Value = serde_json::from_str(GOLDEN).unwrap();
    let reference: HtmlElement =
        wasm_bindgen::JsCast::unchecked_into(document().create_element("div").unwrap());
    reference.set_inner_html(golden[name].as_str().unwrap());
    for selector in ["[tabindex='-1'][style]", LIST] {
        let style = find(&reference, selector).get_attribute("style").unwrap();
        let ours = find(host, selector);
        assert!(!ours.get_attribute("style").unwrap().is_empty());
        ours.set_attribute("style", &style).unwrap();
    }
}

#[wasm_bindgen_test]
async fn a_closed_select_renders_as_react_does() {
    let golden = Golden::new(GOLDEN);
    golden.assert("closed", &mount_select!(few(), "b").0);
    golden.assert("closed with a leading view", &mount_select!(few(), "a").0);
    golden.assert("nothing chosen", &mount_select!(few(), "zz").0);
    let disabled = mount(|| {
        view! {
            <Select
                aria_label="Pick"
                value="a".to_owned()
                options=few()
                on_change=|_: String| ()
                disabled=true
            />
        }
    })
    .await;
    golden.assert("disabled", &disabled);
}

#[wasm_bindgen_test]
async fn an_open_select_renders_as_react_does() {
    let golden = Golden::new(GOLDEN);
    let (host, _) = mount_select!(few(), "b");
    open(&host).await;
    same_place(&host, "open list");
    golden.assert("open list", &host);
    let cases = [
        ("open with search", ""),
        ("search with one hit", "option 7"),
        ("search with no hits", "zzz"),
    ];
    for (name, query) in cases {
        let (host, _) = mount_select!(many(9), "id-2");
        open(&host).await;
        if !query.is_empty() {
            type_text(query).await;
        }
        same_place(&host, name);
        golden.assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn an_icon_trigger_is_named_by_its_label() {
    let host = mount(|| {
        view! {
            <Select
                aria_label="Switch"
                value="a".to_owned()
                options=few()
                on_change=|_: String| ()
                icon_trigger=&icons::ARROW_LEFT_RIGHT
            />
        }
    })
    .await;
    Golden::new(GOLDEN).assert("icon trigger", &host);
    assert!(!shows_text(&named(&host, TRIGGER, "Switch"), "Alpha"));
}

#[wasm_bindgen_test]
async fn clicking_opens_a_list_with_the_value_selected() {
    let (host, _) = mount_select!(few(), "b");
    let trigger = find(&host, TRIGGER);
    assert_eq!(
        trigger.get_attribute("aria-expanded").as_deref(),
        Some("false")
    );
    assert!(!exists(&host, LIST));
    open(&host).await;
    assert_eq!(
        trigger.get_attribute("aria-expanded").as_deref(),
        Some("true")
    );
    let list = named(&host, LIST, "Pick");
    assert_eq!(trigger.get_attribute("aria-controls"), Some(list.id()));
    let selected: Vec<_> = all(&list, OPTION)
        .iter()
        .map(|option| option.get_attribute("aria-selected").unwrap())
        .collect();
    assert_eq!(selected, ["false", "true", "false"]);
}

#[wasm_bindgen_test]
async fn choosing_reports_the_option_closes_and_refocuses_the_trigger() {
    let (host, picked) = mount_select!(few(), "a");
    open(&host).await;
    click(&all(&host, OPTION)[1]).await;
    assert_eq!(picked.get_untracked(), ["b"]);
    assert!(!exists(&host, LIST));
    assert_eq!(focused(), maybe(&host, TRIGGER));
}

#[wasm_bindgen_test]
async fn a_disabled_option_cannot_be_chosen() {
    let (host, picked) = mount_select!(few(), "a");
    open(&host).await;
    let disabled = all(&host, OPTION).remove(2);
    assert_eq!(
        disabled.get_attribute("aria-disabled").as_deref(),
        Some("true")
    );
    click(&disabled).await;
    assert!(picked.read_untracked().is_empty());
    assert!(exists(&host, LIST));
}

#[wasm_bindgen_test]
async fn a_disabled_select_does_not_open_by_click_or_key() {
    let disabled = RwSignal::new(true);
    let host = mount(move || {
        view! {
            <Select
                aria_label="Pick"
                value="a".to_owned()
                options=few()
                on_change=|_: String| ()
                disabled=disabled
            />
        }
    })
    .await;
    open(&host).await;
    assert!(!exists(&host, LIST));
    disabled.set(false);
    settle().await;
    open(&host).await;
    assert!(exists(&host, LIST));
}

#[wasm_bindgen_test]
async fn arrow_keys_open_the_list_and_move_and_enter_picks() {
    let (host, picked) = mount_select!(few(), "a");
    find(&host, TRIGGER).focus().unwrap();
    press("ArrowDown").await;
    let list = find(&host, LIST);
    assert_eq!(focused().as_ref(), Some(&list));
    press("ArrowDown").await;
    assert_eq!(
        list.get_attribute("aria-activedescendant"),
        Some(all(&host, OPTION)[1].id())
    );
    press("Enter").await;
    assert_eq!(picked.get_untracked(), ["b"]);
}

#[wasm_bindgen_test]
async fn end_and_home_jump_to_the_last_and_first_option() {
    let (host, picked) = mount_select!(many(5), "id-2");
    for key in ["End", "Home"] {
        open(&host).await;
        press(key).await;
        press("Enter").await;
    }
    assert_eq!(picked.get_untracked(), ["id-4", "id-0"]);
}

#[wasm_bindgen_test]
async fn escape_closes_without_choosing_and_refocuses_the_trigger() {
    let (host, picked) = mount_select!(few(), "a");
    open(&host).await;
    press("Escape").await;
    assert!(!exists(&host, LIST));
    assert!(picked.read_untracked().is_empty());
    assert_eq!(focused(), maybe(&host, TRIGGER));
}

#[wasm_bindgen_test]
async fn a_press_outside_closes_the_list() {
    let (host, _) = mount_select!(few(), "a");
    open(&host).await;
    click(&document().body().unwrap()).await;
    assert!(!exists(&host, LIST));
}

#[wasm_bindgen_test]
async fn only_a_long_list_has_a_search_box_and_it_filters() {
    let (host, _) = mount_select!(many(SEARCH_THRESHOLD), "id-0");
    open(&host).await;
    assert!(!exists(&host, SEARCH));
    let (host, picked) = mount_select!(many(SEARCH_THRESHOLD + 3), "id-0");
    open(&host).await;
    assert_eq!(focused(), Some(named(&host, SEARCH, SEARCH_PLACEHOLDER)));
    type_text("zzz").await;
    assert!(shows_text(&host, NO_MATCHES));
    assert!(!exists(&host, OPTION));
    type_text("Option 7").await;
    let shown = all(&host, OPTION);
    assert_eq!(shown.len(), 1);
    assert_eq!(text_of(&shown[0]), "Option 7");
    press("Enter").await;
    assert_eq!(picked.get_untracked(), ["id-7"]);
}
