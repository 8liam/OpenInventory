//! The Items page, and what is around any page while an account moves items or connects.

use super::{ADDED, BASE, ENDS, ONLY_LIGHT, State, WIDE, Width};
use crate::harness::{Answers, MAIN, Screen};
use gpui::{Modifiers, Pixels, SharedString, point};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::{Currency, Marketplace};
use oi_core::storage::config::storage_api;
use oi_ui::state::Route;

const ITEMS: State = State {
    route: Route::Items,
    ..BASE
};
/// After something was done to the page.
const CHANGED: State = State {
    widths: ENDS,
    ..ITEMS
};
const ONLY_WIDE: &[Width] = &[WIDE];
/// The most valuable thing of the main account, and the next, of which there are two.
const FIRST: &str = "Titan (Holo) | Katowice 2014";
const THIRD: &str = "EMS Katowice 2014 Legends";

fn search(screen: &mut Screen, query: &str) {
    let query = SharedString::from(query.to_owned());
    screen.app(|app, cx| app.open_items(query, cx));
}

fn grid(screen: &mut Screen) {
    screen.app(|app, cx| app.set_item_view(ItemViewMode::Grid, cx));
}

/// Ticks the first rows, of which there are `count`.
fn tick_rows(screen: &mut Screen, count: u8) {
    // Measured first: the bar that opens leaves a narrow window room for few rows.
    let (first, third) = (screen.at(FIRST).center(), screen.at(THIRD).center());
    let height: Pixels = (third.y - first.y) / 2.0;
    screen.click(FIRST);
    let last = point(first.x, first.y + height * f32::from(count - 1));
    screen.cx.simulate_click(last, Modifiers::shift());
    screen.settle();
}

/// No skin gets a pattern tier in the React app: its lists are keyed by "Karambit | Fade", while real
/// names end in the wear. The reference has names without it, so that there is a badge to see.
fn tiered(screen: &mut Screen, query: &str) {
    let path = format!("{}?account={MAIN}", storage_api::ITEMS);
    let mut inventory: serde_json::Value = screen.host.fetch(&path);
    for item in inventory["items"].as_array_mut().unwrap() {
        let name = item["name"].as_str().unwrap();
        if let Some((skin, _)) = name.split_once(" (").filter(|_| name.contains(" | ")) {
            item["name"] = skin.into();
        }
    }
    screen
        .host
        .replace(storage_api::ITEMS, inventory.to_string());
    search(screen, query);
}

pub const STATES: [State; 41] = [
    State {
        name: "items-list",
        ..ITEMS
    },
    State {
        name: "items-grid",
        prepare: grid,
        ..ITEMS
    },
    State {
        name: "items-grid-full",
        themes: ONLY_LIGHT,
        full: true,
        prepare: grid,
        ..ITEMS
    },
    State {
        name: "items-all",
        account: ALL_ACCOUNTS,
        ..ITEMS
    },
    State {
        name: "items-grid-all",
        account: ALL_ACCOUNTS,
        prepare: grid,
        ..ITEMS
    },
    State {
        name: "items-euro",
        prepare: |screen| {
            screen.app(|app, cx| {
                app.change_settings(
                    |settings| {
                        settings.currency = Currency::Eur;
                        settings.marketplace = Marketplace::Csfloat;
                    },
                    cx,
                );
            });
        },
        ..ITEMS
    },
    State {
        name: "items-select-location",
        prepare: |screen| screen.click("All locations"),
        ..CHANGED
    },
    State {
        name: "items-select-type",
        prepare: |screen| screen.click("All types"),
        ..CHANGED
    },
    State {
        name: "items-select-account",
        account: ALL_ACCOUNTS,
        prepare: |screen| screen.click("Any account"),
        ..CHANGED
    },
    State {
        name: "items-type-filtered",
        prepare: |screen| {
            screen.click("All types");
            // A click on what the list has not scrolled to yet would fall on the row behind it.
            screen.type_text("Knives");
            screen.press("enter");
        },
        ..CHANGED
    },
    State {
        name: "items-search",
        prepare: |screen| {
            screen.click("Search items");
            screen.type_text("redline");
        },
        ..CHANGED
    },
    State {
        name: "items-search-long-names",
        prepare: |screen| search(screen, "charm"),
        ..CHANGED
    },
    State {
        name: "items-search-graffiti",
        prepare: |screen| search(screen, "graffiti"),
        ..CHANGED
    },
    State {
        name: "items-search-souvenir",
        prepare: |screen| search(screen, "Dragon Lore"),
        ..CHANGED
    },
    State {
        name: "items-search-empty",
        prepare: |screen| {
            screen.click("Search items");
            screen.type_text("no such item");
        },
        ..CHANGED
    },
    State {
        name: "items-highlights",
        prepare: |screen| screen.click("Highlights only"),
        ..CHANGED
    },
    State {
        name: "items-grid-highlights",
        prepare: |screen| {
            grid(screen);
            screen.click("Highlights only");
        },
        ..CHANGED
    },
    State {
        name: "items-pattern-tiers",
        route: Route::Dashboard,
        full: true,
        prepare: |screen| {
            tiered(screen, "");
            screen.click("Highlights only");
        },
        ..CHANGED
    },
    State {
        name: "items-grid-pattern-tiers",
        route: Route::Dashboard,
        prepare: |screen| {
            tiered(screen, "");
            grid(screen);
            screen.click("Highlights only");
        },
        ..CHANGED
    },
    State {
        name: "items-inspect-pattern-tier",
        route: Route::Dashboard,
        prepare: |screen| {
            tiered(screen, "Fade");
            screen.click("Inspect: ★ Karambit | Fade");
        },
        ..CHANGED
    },
    State {
        name: "items-tiers-help",
        prepare: |screen| screen.click("About highlights and tiers"),
        ..CHANGED
    },
    State {
        name: "items-highlight-reasons",
        widths: ONLY_WIDE,
        prepare: |screen| {
            search(screen, "Case Hardened");
            screen.click("Highlights for AK-47 | Case Hardened (Field-Tested): 1 reason");
        },
        ..CHANGED
    },
    State {
        name: "items-sorted-by-float",
        widths: ONLY_WIDE,
        prepare: |screen| screen.click("Float"),
        ..CHANGED
    },
    State {
        name: "items-inspect",
        prepare: |screen| {
            search(screen, "Line in the sand");
            screen.click("Inspect: StatTrak™ AK-47 | Redline (Field-Tested)");
        },
        ..CHANGED
    },
    State {
        name: "items-inspect-souvenir",
        prepare: |screen| {
            search(screen, "Dragon Lore");
            screen.click("Inspect: Souvenir AWP | Dragon Lore (Factory New)");
        },
        ..CHANGED
    },
    State {
        name: "items-grid-inspect",
        prepare: |screen| {
            search(screen, "Case Hardened");
            grid(screen);
            screen.click("Inspect: StatTrak™ AK-47 | Case Hardened (Battle-Scarred)");
        },
        ..CHANGED
    },
    State {
        name: "items-note-editor",
        prepare: |screen| {
            search(screen, "Leet Museo");
            screen.click("Leet Museo (Factory New)");
            screen.click("Add note");
            screen.type_text("Bought for the red playside");
        },
        ..CHANGED
    },
    State {
        name: "items-selection",
        prepare: |screen| tick_rows(screen, 3),
        ..CHANGED
    },
    State {
        name: "items-selection-destination",
        prepare: |screen| {
            tick_rows(screen, 2);
            screen.click("Choose destination");
        },
        ..CHANGED
    },
    State {
        name: "items-selection-confirm",
        prepare: |screen| {
            search(screen, "Elite Build");
            screen.click("Elite Build (Factory New)");
            screen.click("Choose destination");
            screen.click("Play skins (13/1000)");
            screen.click("Move");
        },
        ..CHANGED
    },
    State {
        name: "items-selection-mixed-accounts",
        account: ALL_ACCOUNTS,
        prepare: |screen| {
            search(screen, "chroma");
            screen.click("Select all rows");
        },
        ..CHANGED
    },
    State {
        name: "items-grid-selection",
        prepare: |screen| {
            grid(screen);
            screen.click("Select all");
        },
        ..CHANGED
    },
    State {
        name: "items-keyboard-focus",
        widths: ONLY_WIDE,
        prepare: |screen| {
            screen.click("Search items");
            screen.press("tab");
        },
        ..CHANGED
    },
    State {
        name: "tooltip-sticker",
        widths: ONLY_WIDE,
        prepare: |screen| {
            search(screen, "Line in the sand");
            let sticker = screen.at("Sticker | Crown (Foil)").center();
            screen.hover(sticker);
        },
        ..CHANGED
    },
    State {
        name: "connecting-all",
        scenario: "connecting",
        account: ALL_ACCOUNTS,
        ..CHANGED
    },
    State {
        name: "transfer-running",
        scenario: "transfer-running",
        ..CHANGED
    },
    State {
        name: "transfer-failed",
        scenario: "transfer-failed",
        ..CHANGED
    },
    State {
        name: "transfer-done",
        scenario: "transfer-done",
        ..CHANGED
    },
    State {
        name: "empty-items",
        scenario: "empty",
        account: ADDED,
        ..CHANGED
    },
    State {
        name: "loading-items",
        answers: Answers::Never,
        ..CHANGED
    },
    State {
        name: "load-error",
        answers: Answers::Failure,
        ..CHANGED
    },
];
