//! The EV finder of the Trade-up page over the real server, against figures worked out from the
//! fixture's price list.

use super::Running;
use super::tradeup::{
    COST, GRAND_PRIX, HEAT_WORN, POLE_POSITION, VALUE, WORM_GOD, beside, id, nothing_was_changed,
    odds_asked, open, sorted, usd,
};
use gpui::TestAppContext;
use oi_core::storage::config::storage_api::TRADE_UP_FINDER;
use oi_core::utils::format::format_percent;

/// The ten cheapest Mil-Spec skins of the inventory alone, which is what the finder starts with,
/// and what the price list asks for each.
const IN_INVENTORY: [(u64, f64); 10] = [
    (301, 0.21),
    (308, 0.21),
    (273, 0.30),
    (280, 0.30),
    (287, 0.30),
    (266, 0.33),
    (294, 0.61),
    (252, 1.21),
    (259, 1.21),
    (245, 1.22),
];

/// The last request of the finder, without the prices and the account.
fn finder_choices(app: &Running) -> String {
    let requests = app.host.requests.borrow();
    let mut finder = requests
        .iter()
        .filter(|request| request.path.starts_with(TRADE_UP_FINDER));
    let last = finder.next_back().unwrap();
    last.path
        .split('&')
        .skip(1)
        .take(2)
        .collect::<Vec<_>>()
        .join("&")
}

#[gpui::test]
fn a_found_contract_is_what_the_inventory_holds_and_opens_in_the_calculator(
    cx: &mut TestAppContext,
) {
    let mut app = open(cx);
    app.click("EV finder");
    let cost: f64 = IN_INVENTORY.iter().map(|(_, price)| price).sum();
    let value = (WORM_GOD + GRAND_PRIX + POLE_POSITION + HEAT_WORN) / 4.0;
    let return_on_it = format_percent((value - cost) / cost);
    assert_eq!(
        (usd(cost), return_on_it.as_str()),
        ("$5.90".into(), "-79.07%")
    );
    // Every Mil-Spec skin here is of one collection, so the cheapest ten lose the least.
    beside(&mut app, "Contract #1", &return_on_it);
    app.shows(&["$5.90"]);
    assert_eq!(finder_choices(&app), "statTrak=all&includeStorage=false");
    app.hides(&["Pick cheapest"]);

    app.click("Contract #1");
    app.click("Open in Trade-up");
    app.shows(&["Inputs · 10/10", &usd(WORM_GOD - cost)]);
    beside(&mut app, COST, "$5.90");
    beside(&mut app, VALUE, "$1.24");
    let asked = odds_asked(&app);
    assert_eq!(asked.len(), 1);
    let held = IN_INVENTORY.map(|(short, _)| id(short)).to_vec();
    assert_eq!(sorted(asked[0].clone()), sorted(held));
    nothing_was_changed(&app);
}

#[gpui::test]
fn the_finder_looks_into_the_units_and_at_stat_trak_only_when_told(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.click("EV finder");
    app.shows(&["$5.90"]);
    app.click("Include storage unit items");
    assert_eq!(finder_choices(&app), "statTrak=all&includeStorage=true");
    // With the Man-o'-war and the Origami of the unit Play skins the cheapest ten cost 2.64.
    let (cost, value) = (2.64, 1.235);
    let return_on_it = format_percent((value - cost) / cost);
    assert_eq!(return_on_it, "-53.22%");
    beside(&mut app, "Contract #1", &return_on_it);
    app.shows(&["$2.64"]);

    // Three StatTrak skins do not fill ten places.
    app.click("Include all");
    app.click("StatTrak only");
    assert_eq!(
        finder_choices(&app),
        "statTrak=stattrak&includeStorage=true"
    );
    app.shows(&["No contracts found"]);
    app.hides(&["Contract #1"]);
    assert_eq!(odds_asked(&app).len(), 0);
    nothing_was_changed(&app);
}
