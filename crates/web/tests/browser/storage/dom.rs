//! Every case of `tools/goldens/storage.cases.tsx`, drawn by the Rust components.

use super::samples::{Items, condition, item_in, list, plan, renamed, unit};
use crate::items::samples::OutOfSight;
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B};
use crate::support::{
    FakeApi, Golden, all, button, click, find, mount, named, same_place, shows_text,
};
use leptos::prelude::*;
use oi_core::items::types::ItemView;
use oi_core::organiser::types::{ConditionKind, OrganiserRule};
use oi_core::storage::types::StorageUnit;
use oi_web::components::item_note_editor::ItemNoteEditor;
use oi_web::components::organiser_panel::OrganiserPanel;
use oi_web::components::organiser_rule_form::{OrganiserRuleForm, Suggestions};
use oi_web::components::plan_preview::PlanPreview;
use oi_web::components::transfer_bar::TransferBar;
use oi_web::components::unit_card::UnitCard;
use oi_web::components::unit_name::UnitName;
use oi_web::components::unit_strip::UnitStrip;
use std::ops::Deref;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/storage.json");

fn same(name: &str, host: &impl Deref<Target = HtmlElement>) {
    Golden::new(GOLDEN).assert(name, host);
}

macro_rules! draw {
    ($($view:tt)*) => {
        mount(move || view! { $($view)* }).await
    };
}

fn units() -> Vec<StorageUnit> {
    vec![
        unit("a", "Unit A", 10),
        unit("b", "Unit B", 1000),
        unit("c", "Unit C", 5),
    ]
}

fn in_unit() -> ItemView {
    ItemView {
        location_name: "Unit A".to_owned(),
        note: Some("keep".to_owned()),
        ..item_in("2", "a")
    }
}

#[wasm_bindgen_test]
async fn a_unit_name() {
    let host = draw!(<UnitName name="Unit A" on_rename=renamed />);
    same("unit name", &host);
    click(&find(&host, "button")).await;
    same("unit name edited", &host);
}

#[wasm_bindgen_test]
async fn a_note() {
    let _api = FakeApi::install();
    let editor = |note: Option<&str>| {
        let note = Signal::stored(note.map(str::to_owned));
        mount(move || {
            view! { <ItemNoteEditor account_id=STEAM_ID_A.to_owned() item_id="1".to_owned() note=note /> }
        })
    };
    same("note missing", &editor(None).await);
    let host = editor(Some("keep")).await;
    same("note there", &host);
    click(&button(&host, "Edit note")).await;
    same("note edited", &host);
}

fn card_items() -> Items {
    let sample = |id: &str, price, image: Option<&str>| ItemView {
        price,
        image_url: image.map(str::to_owned),
        ..item_in(id, "inventory")
    };
    list([
        sample("1", Some(10.0), Some("/ten.png")),
        ItemView {
            rarity_color: None,
            ..sample("2", None, Some("/none.png"))
        },
        sample("3", Some(50.5), Some("/fifty.png")),
        sample("4", Some(99.0), None),
    ])
}

macro_rules! same_card {
    ($name:literal, $unit:expr, $items:expr, $($props:tt)*) => {{
        let _far_away = OutOfSight::new();
        let (unit, items) = ($unit, $items);
        let host = draw!(
            <UnitCard
                unit=unit
                items=items
                currency="USD"
                on_select=|()| ()
                on_rename=renamed
                $($props)*
            />
        );
        same($name, &host);
    }};
}

#[wasm_bindgen_test]
async fn unit_cards() {
    let not_loaded = |count| StorageUnit {
        loaded: false,
        ..unit("c", "Unit C", count)
    };
    same_card!(
        "unit card",
        unit("a", "Unit A", 173),
        card_items(),
        selected = false
    );
    same_card!(
        "unit card selected and full",
        unit("b", "Unit B", 1000),
        card_items(),
        selected = true
    );
    same_card!(
        "unit card nearly full",
        unit("b", "Unit B", 951),
        vec![],
        selected = false
    );
    same_card!("unit card loading", not_loaded(3), card_items(), selected=false loading=true);
    same_card!(
        "unit card not loaded",
        not_loaded(0),
        vec![],
        selected = false
    );
}

#[wasm_bindgen_test]
async fn a_unit_strip() {
    let host = draw!(
        <UnitStrip count=1_usize class="flex gap-2">
            <button type="button">"one"</button>
        </UnitStrip>
    );
    same("unit strip", &host);
}

macro_rules! bar {
    ($selected:expr, $($props:tt)*) => {{
        let selected = list($selected);
        draw!(<TransferBar selected=selected units=units() on_clear=|()| () $($props)* />)
    }};
}

#[wasm_bindgen_test]
async fn transfer_bars() {
    let _api = FakeApi::install();
    let first = || item_in("1", "inventory");
    same(
        "transfer bar",
        &bar!([first()], busy=false account_name="Alpha"),
    );
    same(
        "transfer bar of two places",
        &bar!([first(), in_unit()], busy = false),
    );
    let foreign = ItemView {
        account_id: STEAM_ID_B.to_owned(),
        ..item_in("3", "inventory")
    };
    same(
        "transfer bar of two accounts",
        &bar!([first(), foreign], busy = false),
    );
    same("transfer bar while busy", &bar!([first()], busy = true));
}

#[wasm_bindgen_test]
async fn a_move_in_the_making() {
    let _api = FakeApi::install();
    let host = bar!([in_unit()], busy = false);
    click(&named(&host, "[role=combobox]", "Move to")).await;
    same_place(GOLDEN, &host, "transfer bar with its choices");
    same("transfer bar with its choices", &host);
    let options = all(&host, "[role=option]");
    let unit_c = options.iter().find(|option| shows_text(option, "Unit C"));
    click(unit_c.unwrap()).await;
    click(&button(&host, "Move")).await;
    same("transfer bar confirming", &host);
}

#[wasm_bindgen_test]
async fn rule_forms() {
    let suggestions = Suggestions {
        category: vec!["Knife".to_owned(), "Rifle".to_owned()],
        rarity: vec!["Covert".to_owned()],
        collection: vec![],
    };
    let host = draw!(<OrganiserRuleForm units=units() suggestions=suggestions on_add=|_| () />);
    same("rule form", &host);
    let host =
        draw!(<OrganiserRuleForm units=vec![] suggestions=Suggestions::default() on_add=|_| () />);
    click(&button(&host, "Add condition")).await;
    click(&button(&host, "Add rule")).await;
    same("rule form refused", &host);
}

fn rule(id: &str, target: &str, category: &str) -> OrganiserRule {
    OrganiserRule {
        id: id.to_owned(),
        target_unit_id: target.to_owned(),
        conditions: vec![
            condition(ConditionKind::Category, category),
            condition(ConditionKind::Name, "a"),
        ],
    }
}

fn rules() -> Vec<OrganiserRule> {
    vec![
        rule("r1", "a", "Rifle"),
        rule("r2", "b", "Knife"),
        rule("r3", "gone", "Glove"),
    ]
}

fn loose() -> Vec<ItemView> {
    let sample = |id: &str, place: &str, category: &str, collections: &[&str]| ItemView {
        category: category.to_owned(),
        collections: collections.iter().map(|name| (*name).to_owned()).collect(),
        ..item_in(id, place)
    };
    vec![
        ItemView {
            rarity_name: Some("Covert".to_owned()),
            ..sample("1", "inventory", "Rifle", &["Dust"])
        },
        sample("2", "c", "Rifle", &["Dust", "Ancient"]),
        sample("3", "a", "Knife", &[]),
    ]
}

#[wasm_bindgen_test]
async fn plans() {
    let one = || rules()[..1].to_vec();
    for (name, items, rules) in [
        ("plan without rules", loose(), vec![]),
        ("plan with moves", loose(), one()),
        ("plan with problems", loose(), rules()),
        ("plan without matches", vec![], one()),
    ] {
        let plan = plan(&items, &units(), &rules);
        same(name, &draw!(<PlanPreview plan=plan rules=rules />));
    }
}

#[wasm_bindgen_test]
async fn organisers() {
    let _api = FakeApi::install();
    let one = || rules()[..1].to_vec();
    for (name, account, rules, busy) in [
        ("organiser without rules", "golden-1", vec![], false),
        ("organiser ready", "golden-2", one(), false),
        ("organiser blocked", "golden-3", rules(), false),
        ("organiser busy", "golden-4", one(), true),
    ] {
        let storage = window().local_storage().unwrap().unwrap();
        let key = format!("openinventory:organiser-rules:{account}");
        let stored = serde_json::to_string(&rules).unwrap();
        storage.set_item(&key, &stored).unwrap();
        let host = draw!(
            <OrganiserPanel
                items=list(loose())
                items_ready=!busy
                units=units()
                account_id=Some(account.to_owned())
                account_name="Alpha"
                busy=busy
            />
        );
        same(name, &host);
        storage.remove_item(&key).unwrap();
    }
}
