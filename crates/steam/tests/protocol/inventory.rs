use std::time::Duration;

use oi_steam::gc::CasketError;
use oi_steam::{GcEvent, GcItem, ItemId, SteamError};
use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_csgo::base_gcmessages::CSOEconItem;
use steam_vent_proto_csgo::econ_gcmessages::{CMsgGCItemCustomizationNotification, EGCItemMsg};
use steam_vent_proto_csgo::gcsdk_gcmessages::cmsg_somultiple_objects::SingleObject;
use steam_vent_proto_csgo::gcsdk_gcmessages::{CMsgSOMultipleObjects, CMsgSOSingleObject};
use steam_vent_proto_csgo::gcsystemmsgs::ESOMsg;
use tokio::time::Instant;

use crate::fake_steam::Cm;
use crate::gc::{next_event, playing, send};
use crate::goldens::{self, ITEMS};

const UNIT: ItemId = ItemId(30_355_550_178);
const STORED: ItemId = ItemId(30_355_550_002);
const CONTENTS_LOADED: u32 = 1012;

fn json(item: &GcItem) -> String {
    serde_json::to_string(item).unwrap()
}

fn ids(items: &[std::sync::Arc<GcItem>]) -> Vec<u64> {
    items.iter().map(|item| item.id.0).collect()
}

fn econ_item(id: u64, def_index: u32) -> Vec<u8> {
    let item = CSOEconItem {
        id: Some(id),
        def_index: Some(def_index),
        ..Default::default()
    };
    item.write_to_bytes().unwrap()
}

fn object(type_id: i32, data: Vec<u8>) -> CMsgSOSingleObject {
    CMsgSOSingleObject {
        type_id: Some(type_id),
        object_data: Some(data),
        ..Default::default()
    }
}

#[tokio::test(start_paused = true)]
async fn the_welcome_brings_the_inventory() {
    let session = playing(ITEMS.iter().map(goldens::Item::bytes)).await;
    let inventory = session.client.inventory();
    assert_eq!(inventory.len(), ITEMS.len());
    for (item, golden) in inventory.iter().zip(ITEMS.iter()) {
        assert_eq!(json(item), golden.json, "{}", golden.name);
    }
}

#[tokio::test(start_paused = true)]
async fn follows_every_change_the_gc_reports() {
    let mut session = playing([econ_item(1, 7), econ_item(2, 7), econ_item(3, 7)]).await;
    let (cm, events) = (&session.cm, &mut session.events);

    // Not an item, and items we don't have: no event for these.
    send(cm, ESOMsg::k_ESOMsg_Create, &object(2, econ_item(9, 9)));
    send(cm, ESOMsg::k_ESOMsg_Update, &object(1, econ_item(99, 9)));
    send(cm, ESOMsg::k_ESOMsg_Destroy, &object(1, econ_item(99, 9)));

    send(cm, ESOMsg::k_ESOMsg_Create, &object(1, econ_item(4, 8)));
    let GcEvent::ItemAcquired(item) = next_event(events).await else {
        panic!()
    };
    assert_eq!((item.id.0, item.def_index), (4, 8));

    send(cm, ESOMsg::k_ESOMsg_Update, &object(1, econ_item(2, 9)));
    let GcEvent::ItemChanged { old, new } = next_event(events).await else {
        panic!()
    };
    assert_eq!((old.def_index, new.def_index, new.id.0), (7, 9, 2));

    send(cm, ESOMsg::k_ESOMsg_Destroy, &object(1, econ_item(1, 0)));
    let GcEvent::ItemRemoved(item) = next_event(events).await else {
        panic!()
    };
    assert_eq!((item.id.0, item.def_index), (1, 7));

    let modified = |id, def_index| SingleObject {
        type_id: Some(1),
        object_data: Some(econ_item(id, def_index)),
        ..Default::default()
    };
    let both = CMsgSOMultipleObjects {
        objects_modified: vec![modified(3, 11), modified(4, 12)],
        ..Default::default()
    };
    send(cm, ESOMsg::k_ESOMsg_UpdateMultiple, &both);
    for expected in [(3, 11), (4, 12)] {
        let GcEvent::ItemChanged { new, .. } = next_event(events).await else {
            panic!()
        };
        assert_eq!((new.id.0, new.def_index), expected);
    }

    let left: Vec<_> = session
        .client
        .inventory()
        .iter()
        .map(|item| (item.id.0, item.def_index))
        .collect();
    assert_eq!(left, [(2, 9), (3, 11), (4, 12)]);
}

fn contents_loaded(cm: &Cm, unit: ItemId, kind: u32) {
    let notice = CMsgGCItemCustomizationNotification {
        item_id: vec![unit.0],
        request: Some(kind),
        ..Default::default()
    };
    send(
        cm,
        EGCItemMsg::k_EMsgGCItemCustomizationNotification,
        &notice,
    );
}

#[tokio::test(start_paused = true)]
async fn loads_a_storage_unit_then_answers_from_memory() {
    let mut session = playing([goldens::item("storage unit with items").bytes()]).await;
    let client = session.client.clone();
    let loading = tokio::spawn(async move { client.load_casket(UNIT).await });
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("casket load"));

    // Notices about another unit or another action don't end the wait.
    contents_loaded(&session.cm, ItemId(5), CONTENTS_LOADED);
    contents_loaded(&session.cm, UNIT, 1006);
    let stored = goldens::item("item inside a storage unit").bytes();
    send(
        &session.cm,
        ESOMsg::k_ESOMsg_Create,
        &object(1, stored.clone()),
    );
    let mut second = CSOEconItem::parse_from_bytes(&stored).unwrap();
    second.id = Some(6);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(!loading.is_finished());
    send(
        &session.cm,
        ESOMsg::k_ESOMsg_Create,
        &object(1, second.write_to_bytes().unwrap()),
    );
    contents_loaded(&session.cm, UNIT, CONTENTS_LOADED);
    assert_eq!(ids(&loading.await.unwrap().unwrap()), [STORED.0, 6]);

    // The unit says it holds two, and we have two.
    let start = Instant::now();
    assert_eq!(session.client.load_casket(UNIT).await.unwrap().len(), 2);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn a_storage_unit_can_be_empty_missing_or_stuck() {
    let units = ["storage unit with items", "storage unit never used"];
    let mut session = playing(units.map(|name| goldens::item(name).bytes())).await;
    let client = &session.client;
    assert!(client.load_casket(ItemId(77)).await.unwrap().is_empty());
    let missing = client.load_casket(ItemId(1)).await;
    assert!(matches!(missing, Err(CasketError::NotFound(ItemId(1)))));

    let start = Instant::now();
    assert!(matches!(
        client.load_casket(UNIT).await,
        Err(CasketError::TimedOut)
    ));
    assert_eq!(start.elapsed().as_secs(), 30);

    session.cm.next_gc().await;
    let client = session.client.clone();
    let loading = tokio::spawn(async move { client.load_casket(UNIT).await });
    session.cm.next_gc().await;
    drop(session.cm);
    let lost = loading.await.unwrap();
    assert!(matches!(
        lost,
        Err(CasketError::Steam(SteamError::NotLoggedOn))
    ));
}

#[tokio::test(start_paused = true)]
async fn asks_to_move_items_like_globaloffensive() {
    let mut session = playing([]).await;
    let item = ItemId(30_355_550_001);
    session.client.add_to_casket(UNIT, item).unwrap();
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("casket add"));
    session.client.remove_from_casket(UNIT, item).unwrap();
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("casket remove"));
}
