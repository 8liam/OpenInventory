//! A skin that leaves the inventory while it is picked for a trade-up, through the real gateway.

use super::tradeup::{beside, nothing_was_changed, odds_asked, usd};
use super::wire::start;
use crate::items::{Item, encode, loose};
use gpui::TestAppContext;
use steam_vent_proto_common::protobuf::Enum;
use steam_vent_proto_csgo::gcsdk_gcmessages::CMsgSOSingleObject;
use steam_vent_proto_csgo::gcsystemmsgs::ESOMsg;

const BRONZE_DECO: u64 = 41_000_000_301;
const ORIGAMI: u64 = 41_000_000_302;

fn skin(id: u64, def_index: u32, paint: u16, wear: f32) -> Item {
    Item {
        def_index,
        paint: Some((paint, wear)),
        ..loose(id)
    }
}

/// A Desert Eagle | Bronze Deco (Field-Tested) and a Sawed-Off | Origami (Minimal Wear).
fn skins() -> [Item; 2] {
    [
        skin(BRONZE_DECO, 1, 425, 0.25),
        skin(ORIGAMI, 29, 434, 0.08),
    ]
}

#[gpui::test]
fn a_skin_that_leaves_the_inventory_leaves_the_contract_too(cx: &mut TestAppContext) {
    let [bronze_deco, origami] = skins();
    let mut app = start(vec![bronze_deco, origami.clone()], cx);
    app.click("Trade-up");
    app.click("0.2500");
    app.click("0.0800");
    app.shows(&["Inputs · 2/10"]);
    // 0.25 of a range of 0.46 and 0.08 of 0.55 have a mean of 0.3445. All four Restricted skins
    // of the collection are Field-Tested there: 1.92, 1.04, 1.03 and 1.02.
    beside(&mut app, "Input cost", &usd(0.21 + 0.25));
    beside(
        &mut app,
        "Expected value",
        &usd((1.92 + 1.04 + 1.03 + 1.02) / 4.0),
    );

    // A trade takes the Origami.
    let before = app.sync().accounts[0].snapshot.revision;
    let gc = app.world.wire().gc();
    gc.items(|items| items.retain(|held| held.id != ORIGAMI));
    let gone = CMsgSOSingleObject {
        type_id: Some(1),
        object_data: Some(encode(&origami, 0)),
        ..Default::default()
    };
    gc.gc_message(ESOMsg::k_ESOMsg_Destroy.value().cast_unsigned(), &gone);
    app.until(|state| state.accounts[0].snapshot.revision > before);

    app.shows(&["Inputs · 1/10"]);
    app.hides(&["0.0800"]);
    // The Bronze Deco alone is at 0.5435 of its range. The Pole Position is Well-Worn there at
    // 1.04 and the Heat Battle-Scarred at 0.97.
    beside(&mut app, "Input cost", &usd(0.21));
    beside(
        &mut app,
        "Expected value",
        &usd((1.92 + 1.04 + 1.03 + 0.97) / 4.0),
    );
    let asked = odds_asked(&app);
    let both = vec![BRONZE_DECO.to_string(), ORIGAMI.to_string()];
    assert_eq!(asked[..2], [vec![BRONZE_DECO.to_string()], both]);
    assert_eq!(asked.last(), Some(&vec![BRONZE_DECO.to_string()]));
    // Nothing was asked of Steam but to sign on and to say what the account holds.
    nothing_was_changed(&app);
}
