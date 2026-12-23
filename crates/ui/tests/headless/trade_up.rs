//! The Trade-up page. The numbers are those of the fixture's prices, as the React page shows them.

use crate::harness::{MAIN, NARROW, Rule, Screen, Start, TRADE};
use gpui::{TestAppContext, point, px};
use oi_core::storage::config::storage_api::{TRADE_UP, TRADE_UP_FINDER, TRADE_UP_ODDS};
use oi_ui::platform::{Request, RequestError};
use oi_ui::state::Route;
use serde_json::Value;

/// Two of the cheapest Mil-Spec skins, by their floats, and what they are called to the server. No
/// other Mil-Spec skin has these floats: a test finds the last one drawn, which may be out of view.
const FIRST: (&str, &str) = ("0.2500", "41000000308");
const SECOND: (&str, &str) = ("0.0800", "41000000588");
/// The neighbours of `FIRST` in the list. The upper one is the cheapest of all.
const ABOVE_FIRST: &str = "41000000301";
const BELOW_FIRST: &str = "41000000616";
/// An AK-47 | Elite Build.
const PLAIN_FLOAT: &str = "0.5400";
/// A StatTrak MP7 | Armor Core.
const STAT_TRAK_FLOAT: &str = "0.0700";
const STAT_TRAK_ID: &str = "41000000322";
const RARE: &str = "rarity_rare_weapon";

fn open(start: &Start<'_>, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(start, cx);
    screen.open_page(Route::TradeUp);
    screen
}

fn asked(screen: &Screen, path: &str) -> Vec<String> {
    screen.host.asked_for(&format!("{path}?"))
}

/// The items the odds were asked for, one entry for each request.
fn asked_ids(screen: &Screen) -> Vec<String> {
    let paths = asked(screen, TRADE_UP_ODDS);
    let ids = paths.iter().map(|path| {
        let (_, rest) = path.split_once("&ids=").unwrap();
        rest.split('&').next().unwrap().to_owned()
    });
    ids.collect()
}

fn ask(screen: &Screen, path: &str) -> String {
    let request = Request {
        path: path.to_owned(),
        body: None,
    };
    screen.host.carry_out(request).unwrap()
}

/// Gives the oldest request that waits the server's own answer to it.
fn let_go(screen: &mut Screen, route: &str, asked: &str) {
    let answer = ask(screen, asked);
    screen.host.script.let_go(route, Ok(answer));
    screen.settle();
}

fn search(screen: &mut Screen, words: &str) {
    screen.click("Search items");
    screen.type_text(words);
}

#[gpui::test]
fn the_server_is_asked_for_the_chosen_rarity_account_and_prices(cx: &mut TestAppContext) {
    let start = Start {
        settings: r#"{"currency":"EUR"}"#,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let rest = format!("currency=EUR&marketplace=buff163&account={MAIN}");
    assert_eq!(
        asked(&screen, TRADE_UP),
        [format!("/api/tradeup?rarity={RARE}&{rest}")]
    );
    let choices = "statTrak=all&includeStorage=false";
    assert_eq!(
        asked(&screen, TRADE_UP_FINDER),
        [format!("/api/tradeup/find?rarity={RARE}&{choices}&{rest}")]
    );
    assert!(asked(&screen, TRADE_UP_ODDS).is_empty());

    screen.click(FIRST.0);
    screen.click(SECOND.0);
    let odds = |ids: &str| format!("/api/tradeup/odds?rarity={RARE}&ids={ids}&{rest}");
    let both = format!("{},{}", FIRST.1, SECOND.1);
    assert_eq!(asked(&screen, TRADE_UP_ODDS), [odds(FIRST.1), odds(&both)]);

    screen.click("Covert");
    let last = |path| asked(&screen, path).pop().unwrap();
    let covert = "rarity_ancient_weapon";
    assert_eq!(
        last(TRADE_UP),
        format!("/api/tradeup?rarity={covert}&{rest}")
    );
    assert_eq!(
        last(TRADE_UP_FINDER),
        format!("/api/tradeup/find?rarity={covert}&{choices}&{rest}")
    );
    assert_eq!(asked(&screen, TRADE_UP_ODDS).len(), 2);
}

#[gpui::test]
fn the_cheapest_ten_show_what_they_cost_and_can_become(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let prompt = "Pick skins above to see what they can turn into.";
    screen.shows(&["Inputs · 0/10", prompt]);
    screen.click("Pick cheapest");
    screen.shows(&["Inputs · 10/10", "$2.64", "$1.24", "$1.92", "$0.97"]);
    screen.shows(&["The Chroma 2 Collection 100.0%"]);
    screen.shows(&["Worm God (Field-Tested)", "25.0%", "-$0.72"]);
    screen.shows(&["Grand Prix (Field-Tested)", "$1.03", "-$1.61"]);
    screen.shows(&["Pole Position (Field-Tested)", "$1.02", "-$1.62"]);
    screen.shows(&["Heat (Well-Worn)", "-$1.67"]);
    screen.hides(&[prompt]);
    screen.click("Clear");
    screen.shows(&["Inputs · 0/10", prompt]);
    screen.hides(&["$2.64", "Worm God (Field-Tested)"]);
}

#[gpui::test]
fn five_covert_skins_make_a_knife_and_unknown_prices_stay_unknown(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Covert");
    screen.shows(&["Inputs · 0/5"]);
    screen.click("Pick cheapest");
    screen.shows(&["Inputs · 5/5", "$770.89", "$747.64"]);
    screen.shows(&[
        "The Clutch Collection 20.0% · The Chroma 2 Collection 60.0% · The Arms Deal Collection 20.0%",
    ]);
    screen.shows(&["30.0%", "$271.25", "-$499.64", "0.3%", "$8,942.25"]);
    // The best and the worst case are not known while one price is not.
    let best = screen.at("Best case");
    let unknown = screen.at("—");
    screen.shows(&["—"]);
    assert!(unknown.top() > best.top(), "{unknown:?} {best:?}");
    assert_eq!(
        asked_ids(&screen),
        ["41000000210,41000000196,41000000189,41000000203,41000000168"]
    );
}

#[gpui::test]
fn too_few_skins_show_odds_and_how_many_are_missing(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    search(&mut screen, " ELITE build ");
    screen.hides(&[FIRST.0]);
    screen.click(PLAIN_FLOAT);
    screen.shows(&["Inputs · 1/10", "$1.21", "$1.24", "$1.92", "$0.97"]);
    screen.shows(&[
        "Select 9 more skins to complete the trade-up; odds shown are for the current picks.",
    ]);
    search_again(&mut screen, "nothing is called this");
    screen.shows(&["No items match", "Inputs · 1/10", "$1.24"]);
}

/// Empties the search with the button beside it, which is drawn after the one of the inputs.
fn search_again(screen: &mut Screen, words: &str) {
    screen.click("Clear");
    search(screen, words);
}

#[gpui::test]
fn a_full_trade_up_takes_no_more(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Pick cheapest");
    search(&mut screen, "elite build");
    screen.click(PLAIN_FLOAT);
    // The keyboard is on the same skin now.
    screen.press("space");
    screen.shows(&["Inputs · 10/10", "$2.64"]);
    assert_eq!(asked_ids(&screen).len(), 1);
    // One that is in can go out, and then there is a place.
    search_again(&mut screen, "");
    screen.click(FIRST.0);
    screen.shows(&["Inputs · 9/10"]);
    search(&mut screen, "elite build");
    screen.click(PLAIN_FLOAT);
    screen.shows(&["Inputs · 10/10"]);
}

#[gpui::test]
fn stat_trak_and_other_skins_do_not_mix(cx: &mut TestAppContext) {
    for (first, first_name, second, second_name) in [
        (PLAIN_FLOAT, "elite build", STAT_TRAK_FLOAT, "armor core"),
        (STAT_TRAK_FLOAT, "armor core", PLAIN_FLOAT, "elite build"),
    ] {
        let mut screen = open(&Start::default(), cx);
        search(&mut screen, first_name);
        screen.click(first);
        screen.shows(&["Inputs · 1/10"]);
        search_again(&mut screen, second_name);
        screen.click(second);
        screen.shows(&["Inputs · 1/10"]);
        assert_eq!(asked_ids(&screen).len(), 1, "{second}");
    }
}

#[gpui::test]
fn what_the_server_refuses_is_said_in_its_words(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let path = asked(&screen, TRADE_UP).remove(0);
    let mixed = path.replace("tradeup?", "tradeup/odds?");
    let mixed = format!("{mixed}&ids={},{STAT_TRAK_ID}", FIRST.1);
    let refusal = ask(&screen, &mixed);
    screen
        .host
        .script
        .set(TRADE_UP_ODDS, Rule::Answer(Ok(refusal)));
    screen.click(FIRST.0);
    screen.shows(&["StatTrak and normal skins can't be mixed."]);
    screen.hides(&["Input cost"]);

    let refusal = ask(&screen, &path.replace(RARE, "rarity_contraband_weapon"));
    screen.host.script.set(TRADE_UP, Rule::Answer(Ok(refusal)));
    screen.click("Restricted");
    screen.shows(&[
        "Nothing to calculate yet",
        "This rarity cannot be traded up.",
    ]);
    screen.hides(&["Pick cheapest"]);
}

#[gpui::test]
fn late_odds_of_other_picks_are_dropped(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.host.script.set(TRADE_UP_ODDS, Rule::Hold);
    screen.click(FIRST.0);
    screen.click(SECOND.0);
    let paths = asked(&screen, TRADE_UP_ODDS);
    assert_eq!(screen.host.script.held(TRADE_UP_ODDS), 2);
    let_go(&mut screen, TRADE_UP_ODDS, &paths[0]);
    screen.hides(&["Input cost"]);
    let_go(&mut screen, TRADE_UP_ODDS, &paths[1]);
    screen.shows(&["Input cost", "$0.46"]);

    // The answer to picks that another rarity took away.
    screen.click(SECOND.0);
    screen.click("Restricted");
    screen.click("Mil-Spec");
    screen.shows(&["Inputs · 0/10"]);
    let_go(&mut screen, TRADE_UP_ODDS, &paths[0]);
    screen.shows(&["Pick skins above to see what they can turn into."]);
    screen.hides(&["Input cost"]);
}

#[gpui::test]
fn another_rarity_starts_over_and_so_does_the_same_one(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    search(&mut screen, "elite build");
    screen.click(PLAIN_FLOAT);
    screen.shows(&["Inputs · 1/10"]);
    screen.click("Restricted");
    screen.shows(&["Inputs · 0/10"]);
    screen.hides(&["No items match"]);
    // The account has no more than two.
    screen.click("Pick cheapest");
    screen.shows(&["Inputs · 2/10"]);
    // Its circle is between those of its neighbours. Its name is no help: that now stands beside the
    // circles too, and being longer than the one before it has moved them all.
    let (before, after) = (screen.at("Mil-Spec"), screen.at("Classified"));
    let middle = (before.center().x + after.center().x) / 2.0;
    screen.click_at(point(middle, before.center().y));
    screen.shows(&["Inputs · 0/10"]);
}

#[gpui::test]
fn the_keyboard_chooses_the_rarity(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let restricted = screen.at("Restricted").center();
    screen.click_at(restricted);
    for (key, rarity) in [
        ("right", "rarity_legendary_weapon"),
        ("right", "rarity_ancient_weapon"),
        ("home", "rarity_common_weapon"),
    ] {
        screen.press(key);
        for route in [TRADE_UP, TRADE_UP_FINDER] {
            let path = asked(&screen, route).pop().unwrap();
            assert!(path.contains(rarity), "{key}: {path}");
        }
    }
    screen.shows(&["Consumer"]);
}

#[gpui::test]
fn the_keyboard_picks_from_the_list(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click(FIRST.0);
    screen.press("down");
    screen.press("space");
    screen.shows(&["Inputs · 2/10"]);
    screen.press("home");
    screen.press("space");
    screen.shows(&["Inputs · 3/10"]);
    screen.press("down");
    screen.press("space");
    screen.shows(&["Inputs · 2/10"]);
    assert_eq!(
        asked_ids(&screen),
        [
            FIRST.1.to_owned(),
            [FIRST.1, BELOW_FIRST].join(","),
            [FIRST.1, BELOW_FIRST, ABOVE_FIRST].join(","),
            [BELOW_FIRST, ABOVE_FIRST].join(","),
        ]
    );
}

#[gpui::test]
fn odds_that_fail_can_be_tried_again(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let failure = RequestError::refused(500, r#"{"error":"The price list is unreadable"}"#);
    let script = &screen.host.script;
    script.set(TRADE_UP_ODDS, Rule::Answer(Err(failure)));
    screen.click("Pick cheapest");
    screen.shows(&["The price list is unreadable", "Inputs · 10/10"]);
    screen.host.script.clear(TRADE_UP_ODDS);
    screen.click("Try again");
    screen.shows(&["$2.64"]);
    screen.hides(&["The price list is unreadable"]);
}

#[gpui::test]
fn an_account_without_such_skins_is_told_so(cx: &mut TestAppContext) {
    let start = Start {
        account: TRADE,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    screen.click("Consumer");
    screen.shows(&["You have no tradable skins of this rarity."]);
    screen.click("Pick cheapest");
    screen.shows(&["Inputs · 0/10"]);
    assert!(asked(&screen, TRADE_UP_ODDS).is_empty());
}

#[gpui::test]
fn the_finder_lists_contracts_and_opens_one_in_the_calculator(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("EV finder");
    screen.shows(&["Contract #1", "$1.24", "$5.90", "-79.07%", "Contract #13"]);
    screen.hides(&["Contract #14", "Pick cheapest", "Open in Trade-up"]);
    screen.click("Contract #1");
    screen.shows(&["-$3.98", "-$4.87", "-$4.88", "-$4.93"]);
    screen.click("Contract #1");
    screen.hides(&["-$3.98"]);
    screen.click("Contract #1");
    screen.click("Open in Trade-up");
    screen.shows(&["Inputs · 10/10", "$5.90", "$1.24", "-$3.98"]);
    let ids = [301, 308, 273, 280, 287, 266, 294, 252, 259, 245];
    let ids = ids.map(|id| (41_000_000_000_u64 + id).to_string());
    assert_eq!(asked_ids(&screen), [ids.join(",")]);
}

#[gpui::test]
fn the_finder_searches_again_with_other_choices(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("EV finder");
    screen.click("Include storage unit items");
    screen.shows(&["Contract #20", "$2.64"]);
    screen.click("Include all");
    screen.click("StatTrak only");
    screen.shows(&["No contracts found"]);
    screen.hides(&["Contract #1"]);
    let choices: Vec<_> = asked(&screen, TRADE_UP_FINDER)
        .iter()
        .map(|path| {
            path.split('&')
                .skip(1)
                .take(2)
                .collect::<Vec<_>>()
                .join("&")
        })
        .collect();
    assert_eq!(
        choices,
        [
            "statTrak=all&includeStorage=false",
            "statTrak=all&includeStorage=true",
            "statTrak=stattrak&includeStorage=true",
        ]
    );
}

#[gpui::test]
fn another_choice_or_page_cancels_the_search(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.script.set(TRADE_UP_FINDER, Rule::Hold);
    screen.open_page(Route::TradeUp);
    screen.click("EV finder");
    screen.hides(&["Contract #1", "No contracts found"]);
    screen.click("Include all");
    screen.click("StatTrak only");
    let paths = asked(&screen, TRADE_UP_FINDER);
    assert_eq!(paths.len(), 2);
    assert_eq!(screen.host.script.abandoned(TRADE_UP_FINDER), 1);
    let_go(&mut screen, TRADE_UP_FINDER, &paths[0]);
    screen.hides(&["Contract #1", "No contracts found"]);
    let_go(&mut screen, TRADE_UP_FINDER, &paths[1]);
    screen.shows(&["No contracts found"]);

    screen.click("Restricted");
    // What was found for the other rarity is not there to be used.
    screen.hides(&["No contracts found"]);
    assert_eq!(screen.host.script.held(TRADE_UP_FINDER), 1);
    assert_eq!(screen.host.script.abandoned(TRADE_UP_FINDER), 0);
    screen.open_page(Route::Dashboard);
    assert_eq!(screen.host.script.abandoned(TRADE_UP_FINDER), 1);
}

#[gpui::test]
fn found_contracts_are_searched_by_what_is_in_them(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("EV finder");
    search(&mut screen, "nothing is called this");
    screen.shows(&["No items match"]);
    screen.hides(&["Contract #1"]);
    search_again(&mut screen, "worm god");
    screen.shows(&["Contract #1"]);
    screen.hides(&["No items match"]);
}

#[gpui::test]
fn the_picks_are_there_again_after_a_look_at_the_finder(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click(FIRST.0);
    let calculator = screen.at("Trade-up").center();
    screen.click("EV finder");
    screen.hides(&["Inputs · 1/10"]);
    screen.click_at(calculator);
    screen.shows(&["Inputs · 1/10", "Input cost"]);
}

#[gpui::test]
fn a_narrow_window_stacks_the_places_and_the_rows(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let (first, sixth) = (screen.at("01"), screen.at("06"));
    assert_eq!(first.top(), sixth.top());
    screen.shows(&[FIRST.0]);
    screen.resize(NARROW);
    let (first, sixth) = (screen.at("01"), screen.at("06"));
    assert_eq!(first.left(), sixth.left());
    assert!(sixth.top() > first.top() + px(50.0), "{first:?} {sixth:?}");
    screen.hides(&[FIRST.0]);
    screen.shows(&["Float: 0.2500"]);
    let price = screen.at("$0.21");
    assert!(price.right() < px(NARROW.0), "{price:?}");
}

#[gpui::test]
fn a_skin_shows_its_own_card_and_stays_as_it_was(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    search(&mut screen, "origami");
    let game = "Inspect in game";
    screen.click("Inspect: Sawed-Off | Origami (Minimal Wear)");
    screen.shows(&["Paint seed 700 \u{b7} Paint index 434", game]);
    screen.press("escape");
    screen.hides(&[game]);
    screen.shows(&["Inputs · 0/10"]);

    // A skin that cannot go in has a card too.
    screen.click(SECOND.0);
    search_again(&mut screen, "stattrak");
    screen.click("Inspect: StatTrak\u{2122} MP7 | Armor Core (Minimal Wear)");
    screen.shows(&["Paint seed 400 \u{b7} Paint index 423", game]);
    screen.press("escape");
    screen.hides(&[game]);
    screen.shows(&["Inputs · 1/10"]);
}

#[gpui::test]
fn the_reel_of_a_skin_opens_in_the_browser_and_does_not_pick_it(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    // No skin of the fixture that can go in has a reel, so two get one here.
    let reel = |id: &str| format!("https://videos.test/{id}.webm");
    let path = format!("{TRADE_UP}?rarity={RARE}&account={MAIN}");
    let mut answer: Value = screen.host.fetch(&path);
    for skin in answer["candidates"].as_array_mut().unwrap() {
        let id = skin["id"].as_str().unwrap().to_owned();
        if [FIRST.1, SECOND.1].contains(&id.as_str()) {
            skin["videoUrl"] = reel(&id).into();
        }
    }
    let answer = Rule::Answer(Ok(answer.to_string()));
    screen.host.script.set(TRADE_UP, answer);
    screen.open_page(Route::TradeUp);
    search(&mut screen, "origami");
    screen.click("Play highlight");
    search_again(&mut screen, "bronze deco");
    screen.click("Play highlight");
    let opened = screen.host.opened.borrow().clone();
    assert_eq!(opened, [reel(SECOND.1), reel(FIRST.1)]);
    screen.shows(&["Inputs · 0/10"]);
}

#[gpui::test]
fn a_note_stands_with_its_own_skin(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let (blue_gem, low_float) = ("Blue gem, do not trade up", "Lowest float I own");
    screen.click("Classified");
    search(&mut screen, "case hardened");
    screen.shows(&[blue_gem]);
    screen.hides(&[low_float]);
    search_again(&mut screen, "redline");
    screen.shows(&[low_float]);
    screen.hides(&[blue_gem]);
}
