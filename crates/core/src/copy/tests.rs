use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Value;

use super::{
    SEARCH_DEBOUNCE_MS, account, accounts, brand, cases, common, dashboard, highlight, insights,
    item_columns, item_grid_card, items, nav, refresh, settings, sign_in, storage, terminal,
    tradeup, watchlist,
};
use crate::test_support::load_golden;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CopyGolden {
    search_debounce_ms: u32,
    strings: Vec<(String, String)>,
    calls: Vec<(String, Vec<Value>, String)>,
}

/// What the web version said and a desktop app cannot, with what it says now. `None` is gone.
const CHANGED: [(&str, Option<&str>); 4] = [
    ("brand.tagline", None),
    (
        "accounts.removeEffects.0",
        Some(
            "Its saved Steam login and cached storage unit contents are deleted from this computer.",
        ),
    ),
    ("settings.description", Some("Stored on this computer.")),
    (
        "settings.data.resetWarning",
        Some("This restores the defaults for this app."),
    ),
];

/// `HIGHLIGHTS_ONLY` as the TypeScript key `highlightsOnly`.
fn camel_case(name: &str) -> String {
    let mut words = name.split('_').map(str::to_lowercase);
    let first = words.next().unwrap_or_default();
    words.fold(first, |key, word| {
        let (initial, rest) = word.split_at(1);
        key + &initial.to_uppercase() + rest
    })
}

fn constant_groups() -> Vec<(&'static str, &'static [(&'static str, &'static str)])> {
    vec![
        ("brand", brand::STRINGS),
        ("common", common::STRINGS),
        ("signIn", sign_in::STRINGS),
        ("nav", nav::STRINGS),
        ("terminal", terminal::STRINGS),
        ("highlight", highlight::STRINGS),
        ("account", account::STRINGS),
        ("accounts", accounts::STRINGS),
        ("accounts.outcome", accounts::outcome::STRINGS),
        ("accounts.labels", accounts::labels::STRINGS),
        ("accounts.status", accounts::status::STRINGS),
        ("refresh", refresh::STRINGS),
        ("itemGridCard", item_grid_card::STRINGS),
        ("itemColumns", item_columns::STRINGS),
        ("dashboard", dashboard::STRINGS),
        ("dashboard.change", dashboard::change::STRINGS),
        (
            "dashboard.holdingsColumns",
            dashboard::holdings_columns::STRINGS,
        ),
        ("cases", cases::STRINGS),
        ("cases.stats", cases::stats::STRINGS),
        ("items", items::STRINGS),
        ("items.tiersHelp", items::tiers_help::STRINGS),
        ("storage", storage::STRINGS),
        ("storage.items", storage::items::STRINGS),
        ("tradeup", tradeup::STRINGS),
        ("settings", settings::STRINGS),
        ("settings.tabs", settings::tabs::STRINGS),
        ("settings.appearance", settings::appearance::STRINGS),
        (
            "settings.appearance.colorSchemes",
            settings::appearance::color_schemes::STRINGS,
        ),
        ("settings.items", settings::items::STRINGS),
        ("settings.items.views", settings::items::views::STRINGS),
        ("settings.pricing", settings::pricing::STRINGS),
        ("settings.marketplaces", settings::marketplaces::STRINGS),
        ("settings.accounts", settings::accounts::STRINGS),
        ("settings.data", settings::data::STRINGS),
        ("watchlist", watchlist::STRINGS),
        ("watchlist.columns", watchlist::columns::STRINGS),
        ("watchlist.sortOptions", watchlist::sort_options::STRINGS),
        ("insights", insights::STRINGS),
    ]
}

/// Every fixed string in the Rust copy by its TypeScript path.
fn rust_strings() -> HashMap<String, &'static str> {
    let mut found = HashMap::new();
    for (group, strings) in constant_groups() {
        found.extend(
            strings
                .iter()
                .map(|(name, value)| (format!("{group}.{}", camel_case(name)), *value)),
        );
    }
    let lists: [(&str, &[&'static str]); 5] = [
        ("terminal.nextEffects", &terminal::NEXT_EFFECTS),
        ("terminal.confirmEffects", &terminal::CONFIRM_EFFECTS),
        ("accounts.removeEffects", &accounts::REMOVE_EFFECTS),
        ("items.tiersHelp.points", &items::tiers_help::POINTS),
        ("settings.data.resetEffects", &settings::data::RESET_EFFECTS),
    ];
    for (path, list) in lists {
        found.extend(
            list.iter()
                .enumerate()
                .map(|(i, value)| (format!("{path}.{i}"), *value)),
        );
    }
    for (i, signal) in items::tiers_help::SIGNALS.iter().enumerate() {
        found.insert(format!("items.tiersHelp.signals.{i}.label"), signal.label);
        found.insert(format!("items.tiersHelp.signals.{i}.text"), signal.text);
    }
    let kinds = [
        ("case", cases::kinds::CASE),
        ("souvenir", cases::kinds::SOUVENIR),
        ("capsule", cases::kinds::CAPSULE),
        ("tradeUp", cases::kinds::TRADE_UP),
        ("drop", cases::kinds::DROP),
    ];
    for (kind, copy) in kinds {
        found.insert(format!("cases.kinds.{kind}.pill"), copy.pill);
        found.insert(format!("cases.kinds.{kind}.headline"), copy.headline);
        found.insert(format!("cases.kinds.{kind}.sources"), copy.sources);
        found.insert(format!("cases.kinds.{kind}.recent"), copy.recent);
    }
    for route in ["/storage", "/terminals", "/tradeup", "/cases"] {
        found.insert(
            format!("accounts.chooseOneBody.{route}"),
            accounts::choose_one_body(route),
        );
    }
    for rarity in [
        "common",
        "uncommon",
        "rare",
        "mythical",
        "legendary",
        "ancient",
    ] {
        let id = format!("rarity_{rarity}_weapon");
        let name = tradeup::rarity_name(&id).unwrap();
        found.insert(format!("tradeup.rarities.{id}"), name);
    }
    found
}

#[test]
fn every_string_matches_the_typescript_or_was_changed_on_purpose() {
    let golden: CopyGolden = load_golden("copy");
    let mut rust = rust_strings();
    for (path, recorded) in &golden.strings {
        let changed = CHANGED.iter().find(|(changed, _)| changed == path);
        let expected = changed.map_or(Some(recorded.as_str()), |(_, now)| *now);
        assert_eq!(rust.remove(path.as_str()), expected, "{path}");
    }
    assert!(rust.is_empty(), "not in the TypeScript: {:?}", rust.keys());
    assert_eq!(SEARCH_DEBOUNCE_MS, golden.search_debounce_ms);
}

fn text(args: &[Value], index: usize) -> &str {
    args[index].as_str().unwrap()
}

fn count(args: &[Value]) -> usize {
    usize::try_from(args[0].as_u64().unwrap()).unwrap()
}

fn list(args: &[Value]) -> Vec<&str> {
    args[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect()
}

fn tier(args: &[Value]) -> items::TierCopy<'_> {
    let number = |key: &str| u32::try_from(args[0][key].as_u64().unwrap()).unwrap();
    items::TierCopy {
        weapon: args[0]["weapon"].as_str().unwrap(),
        finish: args[0]["finish"].as_str().unwrap(),
        group: args[0]["group"].as_str().unwrap(),
        tier: number("tier"),
        tier_count: number("tierCount"),
    }
}

fn call(path: &str, args: &[Value]) -> String {
    let first = || text(args, 0);
    let second = || text(args, 1);
    match path {
        "terminal.confirmTitle" => terminal::confirm_title(first()),
        "terminal.confirmTitleFor" => terminal::confirm_title_for(first(), second()),
        "accounts.allSummary" => {
            let attention = usize::try_from(args[1].as_u64().unwrap()).unwrap();
            accounts::all_summary(count(args), attention)
        }
        "accounts.optionHint" => accounts::option_hint(args[0].as_str(), second()),
        "accounts.reauthTitle" => accounts::reauth_title(first()),
        "accounts.reauthBody" => accounts::reauth_body(first()),
        "accounts.outcome.added" => accounts::outcome::added(first()),
        "accounts.outcome.reconnected" => accounts::outcome::reconnected(first()),
        "accounts.outcome.otherAccount" => accounts::outcome::other_account(first(), second()),
        "accounts.outcome.switchTo" => accounts::outcome::switch_to(first()),
        "accounts.labelAria" => accounts::label_aria(first()),
        "accounts.removeAria" => accounts::remove_aria(first()),
        "accounts.removeTitle" => accounts::remove_title(first()),
        "accounts.notReadyTitle" => accounts::not_ready_title(first()),
        "accounts.partialNotice" => accounts::partial_notice(&list(args)),
        "accounts.filterLabel" => accounts::filter_label(first()),
        "accounts.bannerFor" => accounts::banner_for(first(), second()),
        "refresh.failed" => refresh::failed(&list(args)),
        "refresh.skipped" => refresh::skipped(count(args)),
        "refresh.scope" => refresh::scope(first()),
        "refresh.ariaFor" => refresh::aria_for(first()),
        "dashboard.pricesFrom" => dashboard::prices_from(first()),
        "dashboard.pricesUpdated" => dashboard::prices_updated(first(), second()),
        "cases.upperBound" => cases::upper_bound(first()),
        "cases.unclassified" => cases::unclassified(count(args)),
        "items.moreHighlights" => items::more_highlights(count(args)),
        "items.tierDescription" => items::tier_description(tier(args)),
        "items.tierRank" => items::tier_rank(tier(args)),
        "tradeup.selectMore" => tradeup::select_more(count(args)),
        "settings.items.floatPercent" => settings::items::float_percent(first()),
        "watchlist.searchHint" => watchlist::search_hint(count(args)),
        "watchlist.addAria" => watchlist::add_aria(first()),
        "watchlist.addedAria" => watchlist::added_aria(first()),
        "watchlist.resultCount" => watchlist::result_count(count(args)),
        "watchlist.removeAria" => watchlist::remove_aria(first()),
        "watchlist.changeOtherScope" => watchlist::change_other_scope(first(), second()),
        "watchlist.removeFailed" => watchlist::remove_failed(first(), second()),
        "watchlist.addFailed" => watchlist::add_failed(first(), second()),
        "watchlist.searchFailed" => watchlist::search_failed(first()),
        _ => panic!("no Rust function for {path}"),
    }
}

#[test]
fn every_copy_function_matches_the_typescript() {
    let golden: CopyGolden = load_golden("copy");
    assert!(!golden.calls.is_empty());
    for (path, args, expected) in &golden.calls {
        assert_eq!(&call(path, args), expected, "{path} {args:?}");
    }
}

#[test]
fn the_unclassified_note_pluralises_its_count() {
    assert!(cases::unclassified(1).starts_with("1 opening with an unknown rarity"));
    assert!(cases::unclassified(2).starts_with("2 openings with an unknown rarity"));
}

#[test]
fn a_route_without_its_own_reason_gets_the_fallback() {
    assert_eq!(
        accounts::choose_one_body("/items"),
        "This page shows one account at a time."
    );
}
