//! The Trade-up page over the real server. Every figure a test expects is worked out here from the
//! fixture's price list and floats, by the rules of the game, and not read from the server.
//!
//! The page only reads. Each test ends by checking that nothing was posted and that Steam was
//! asked for nothing.

use super::{MAIN, Running, World};
use gpui::TestAppContext;
use oi_core::storage::config::storage_api::{TRADE_UP, TRADE_UP_ODDS};
use oi_core::utils::format::format_money;

const SEARCH: &str = "Search items";
const NO_MATCHES: &str = "No items match";
pub const COST: &str = "Input cost";
pub const VALUE: &str = "Expected value";
const CHROMA: &str = "The Chroma 2 Collection";

/// What the four Restricted skins of the Chroma 2 Collection cost in the wear a contract of
/// mostly worn Mil-Spec skins gives them: Worm God, Grand Prix and Pole Position (Field-Tested).
pub const WORM_GOD: f64 = 1.92;
pub const GRAND_PRIX: f64 = 1.03;
pub const POLE_POSITION: f64 = 1.02;
/// MAG-7 | Heat, Well-Worn and Battle-Scarred.
pub const HEAT_WORN: f64 = 0.97;
pub fn usd(amount: f64) -> String {
    format_money(amount, "USD")
}

pub fn id(short: u64) -> String {
    (41_000_000_000 + short).to_string()
}

pub fn open(cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Trade-up");
    app
}

/// Types `words` over what the search holds.
pub fn search(app: &mut Running, words: &str) {
    app.click(SEARCH);
    app.press("secondary-a");
    app.type_text(words);
}

/// The ids each request for odds named, oldest first.
pub fn odds_asked(app: &Running) -> Vec<Vec<String>> {
    let requests = app.host.requests.borrow();
    let odds = requests
        .iter()
        .filter(|request| request.path.starts_with(&format!("{TRADE_UP_ODDS}?")));
    odds.map(|request| {
        let (_, rest) = request.path.split_once("&ids=").unwrap();
        let ids = rest.split('&').next().unwrap();
        ids.split(',').map(str::to_owned).collect()
    })
    .collect()
}

pub fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

/// `value` stands on the line of `label`, to its right.
#[track_caller]
pub fn beside(app: &mut Running, label: &str, value: &str) {
    let (label_at, value_at) = (app.at(label), app.at(value));
    let on_one_line = value_at.top() < label_at.bottom() && value_at.bottom() > label_at.top();
    assert!(
        on_one_line && value_at.left() >= label_at.right(),
        "{value} is not beside {label}: {value_at:?} {label_at:?}"
    );
}

/// Since the page was opened the server was asked to change nothing, and Steam to do nothing.
#[track_caller]
pub fn nothing_was_changed(app: &Running) {
    let requests = app.host.requests.borrow();
    let on_the_page = requests
        .iter()
        .skip_while(|request| !request.path.starts_with(TRADE_UP));
    let posted: Vec<_> = on_the_page
        .filter(|request| request.body.is_some())
        .map(|request| &request.path)
        .collect();
    assert!(posted.is_empty(), "{posted:?}");
    let asked = if app.world.is_wired() {
        app.world.wire().spent()
    } else {
        app.world.steam.log()
    };
    assert_eq!(asked, [""; 0]);
}

/// Three skins of one collection and one of another. Each input gives its collection a tenth of
/// the odds for each of the ten places, here a quarter, split evenly over that collection's
/// Restricted skins: four in Chroma 2, two in Cobblestone.
#[gpui::test]
fn picked_skins_show_the_cost_and_the_odds_worked_out_by_hand(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.shows(&["Inputs · 0/10"]);
    search(&mut app, "bronze deco");
    app.click("0.1500");
    app.click("0.2500");
    search(&mut app, "origami");
    app.click("0.2700");
    search(&mut app, "dark age");
    app.click("0.1100");
    app.shows(&[
        "Inputs · 4/10",
        "Select 6 more skins to complete the trade-up; odds shown are for the current picks.",
    ]);

    // Two Bronze Deco, an Origami and the MP9 | Dark Age.
    let cost = 0.21 + 0.21 + 0.30 + 104.18;
    // The floats, each as a part of its skin's range: 0.15 and 0.25 of 0.46, 0.27 of 0.55 and
    // 0.11 of 0.22. Their mean is 0.4651, which makes the Heat Battle-Scarred (above 0.45 of a
    // range of 0 to 1) and leaves the others Field-Tested, and the Chalice Factory New.
    let (hand_cannon, chalice) = (357.69, 312.98);
    let chroma = 0.75 / 4.0 * (WORM_GOD + GRAND_PRIX + POLE_POSITION + HEAT_WORN);
    let cobblestone = 0.25 / 2.0 * (hand_cannon + chalice);
    beside(&mut app, COST, &usd(cost));
    beside(&mut app, VALUE, &usd(chroma + cobblestone));
    assert_eq!(
        (usd(cost), usd(chroma + cobblestone)),
        ("$104.90".into(), "$84.76".into())
    );
    app.shows(&[
        &format!("{CHROMA} 75.0% · The Cobblestone Collection 25.0%"),
        "Hand Cannon (Field-Tested)",
        "Chalice (Factory New)",
        "12.5%",
        &usd(hand_cannon),
        &usd(hand_cannon - cost),
        &usd(chalice - cost),
        "Heat (Battle-Scarred)",
        &usd(HEAT_WORN - cost),
    ]);
    assert_eq!(usd(HEAT_WORN - cost), "-$103.93");
    let picked = [301, 308, 280, 343].map(id).to_vec();
    assert_eq!(odds_asked(&app).last(), Some(&picked));
    nothing_was_changed(&app);
}

#[gpui::test]
fn the_cheapest_ten_fill_the_places_take_no_eleventh_and_are_cleared(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.click("Pick cheapest");
    // Bronze Deco twice at 0.21, Man-o'-war at 0.22 and 0.25, an Origami at 0.25 and five at 0.30.
    let cost = 0.21 * 2.0 + 0.22 + 0.25 * 2.0 + 0.30 * 5.0;
    assert_eq!(usd(cost), "$2.64");
    app.shows(&["Inputs · 10/10", &format!("{CHROMA} 100.0%"), "25.0%"]);
    beside(&mut app, COST, "$2.64");
    // A quarter each of 1.92, 1.03, 1.02 and 0.97 is 1.235.
    beside(&mut app, VALUE, "$1.24");
    app.shows(&[&usd(WORM_GOD - cost), &usd(HEAT_WORN - cost)]);
    assert_eq!(usd(WORM_GOD - cost), "-$0.72");
    let asked = odds_asked(&app);
    assert_eq!(asked.len(), 1);
    // Which of the skins at 0.30 fill the last places is the server's to say.
    let certain = [301, 308, 616, 588, 623].map(id);
    assert_eq!(asked[0].len(), 10);
    assert!(certain.iter().all(|id| asked[0].contains(id)), "{asked:?}");

    search(&mut app, "elite build");
    app.click("0.5400");
    app.shows(&["Inputs · 10/10"]);
    assert_eq!(odds_asked(&app).len(), 1);
    // The button of the search is drawn last. Once the search is empty the name is that of the
    // button that empties the places.
    app.click("Clear");
    app.click("Clear");
    app.shows(&[
        "Inputs · 0/10",
        "Pick skins above to see what they can turn into.",
    ]);
    app.hides(&[COST, "$2.64"]);
    nothing_was_changed(&app);
}

#[gpui::test]
fn a_contract_is_all_stat_trak_or_none_and_of_one_rarity(cx: &mut TestAppContext) {
    let mut app = open(cx);
    search(&mut app, "elite build");
    app.click("0.5400");
    app.shows(&["Inputs · 1/10"]);
    // A StatTrak MP7 | Armor Core does not go in beside it.
    search(&mut app, "armor core");
    app.click("0.0700");
    app.shows(&["Inputs · 1/10"]);
    assert_eq!(odds_asked(&app), [[id(252)]]);

    // The Case Hardened is Classified: not in this list, and in that one.
    search(&mut app, "case hardened");
    app.shows(&[NO_MATCHES]);
    app.click("Classified");
    app.shows(&["Inputs · 0/10"]);
    search(&mut app, "case hardened");
    app.shows(&["0.1822"]);
    app.hides(&[NO_MATCHES]);
    // An Asiimov that Steam does not let go yet is not offered, and neither is one whose
    // collection has no case to take a knife from.
    app.click("Covert");
    search(&mut app, "asiimov");
    app.shows(&[NO_MATCHES, "Inputs · 0/5"]);
    assert_eq!(odds_asked(&app).len(), 1);
    nothing_was_changed(&app);
}

/// Five Covert skins: one of the Clutch Case, three of the Chroma 2 Case and one of the first
/// Weapon Case. Each gives a fifth of the odds to the knives and gloves of its case, split by
/// kind, then by finish, and a Doppler by the weights of its phases.
#[gpui::test]
fn five_covert_skins_make_a_knife_at_the_odds_worked_out_by_hand(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.click("Covert");
    app.shows(&["Inputs · 0/5"]);
    app.click("Pick cheapest");
    app.shows(&["Inputs · 5/5"]);
    let cost = 29.21 + 99.18 + 103.58 + 126.68 + 412.24;
    // Chroma 2 has a Bayonet with one finish and a Karambit with two: 0.6 / 2 for the Marble
    // Fade, 0.6 / 2 / 2 for the Tiger Tooth and as much for the Doppler, of which each of the
    // four phases gets 0.2, Ruby and Sapphire 0.09 and the Black Pearl 0.02.
    let (marble_fade, tiger_tooth, doppler) = (0.3, 0.15, 0.15);
    let phases = 0.2 * (1088.12 + 1482.92 + 1056.68 + 1139.09) + 0.09 * (6557.65 + 3858.28);
    let black_pearl = 8942.25;
    let chroma =
        marble_fade * 271.25 + tiger_tooth * 737.74 + doppler * (phases + 0.02 * black_pearl);
    // The Clutch Case has two kinds of gloves, a tenth each. The Polygon has no price in this
    // wear and counts as nothing. The Weapon Case has the Karambit plain and as a Fade.
    let clutch = 0.1 * 70.57;
    let weapon_case = 0.1 * 847.73 + 0.1 * 1533.3;
    beside(&mut app, COST, &usd(cost));
    beside(&mut app, VALUE, &usd(chroma + clutch + weapon_case));
    assert_eq!(usd(cost), "$770.89");
    assert_eq!(usd(chroma + clutch + weapon_case), "$747.64");
    app.shows(&[
        &format!("The Clutch Collection 20.0% · {CHROMA} 60.0% · The Arms Deal Collection 20.0%"),
        "30.0%",
        &usd(271.25 - cost),
        "0.3%",
        &usd(black_pearl),
    ]);
    let cheapest = [210, 196, 189, 203, 168].map(id).to_vec();
    assert_eq!(odds_asked(&app), [cheapest]);

    // A sixth does not go in.
    search(&mut app, "leet museo");
    app.click("0.0504");
    app.shows(&["Inputs · 5/5"]);
    assert_eq!(odds_asked(&app).len(), 1);
    nothing_was_changed(&app);
}
