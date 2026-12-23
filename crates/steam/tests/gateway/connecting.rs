use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use oi_core::storage::types::{AuthState, TransferState};
use oi_steam::gateway::StorageGateway;
use tokio::time::{Instant, sleep};

use crate::items::{loose, stored, unit};
use crate::world::{World, refused, settle};

const CS2_RUNNING: &str = "CS2 is running on another device, so OpenInventory can't open a session right now. Close CS2 to continue.";

#[tokio::test(start_paused = true)]
async fn nothing_touches_steam_until_something_asks_for_the_account() {
    let world = World::new(vec![loose(1)]);
    sleep(Duration::from_secs(60)).await;
    assert!(world.steam.cell_ids.lock().unwrap().is_empty());
    assert_eq!(world.gateway.snapshot().auth, AuthState::Idle);
    assert_eq!(world.gateway.snapshot().revision, 0);
}

#[tokio::test(start_paused = true)]
async fn connects_once_reads_the_inventory_and_every_unit_and_lets_go_of_the_gc() {
    let world = World::new(vec![
        loose(1),
        unit(30_355_550_178, "Cases"),
        stored(2, 30_355_550_178),
        stored(3, 30_355_550_178),
        unit(20, "Empty"),
    ]);
    world.gc.rules(|rules| rules.answers_logons = false);
    let ready = world.gateway.subscribe_ready();
    world.gateway.ensure_connected();
    world.gateway.ensure_connected();
    // A snapshot replaces the one before it, so Steam must not answer until this one was seen.
    // The next one lasts by itself: there is a pause before the first hello.
    world.until_detail("Connecting to Steam…").await;
    world.gc.until_asked("logon").await;
    world.gc.accept_logon();
    world.until_detail("Connecting to CS2…").await;
    let snapshot = world.synced().await;
    let units: Vec<_> = snapshot
        .units
        .iter()
        .map(|unit| (unit.id.as_str(), unit.name.as_str(), unit.item_count))
        .collect();
    assert_eq!(units, [("30355550178", "Cases", 2), ("20", "Empty", 0)]);
    assert_eq!(snapshot.auth, AuthState::Ready { display_name: None });
    assert_eq!(snapshot.transfer, TransferState::Idle);
    assert_eq!(snapshot.sync_error, None);
    assert_eq!(*ready.borrow(), 1);
    assert_eq!(world.loose(), [1]);
    assert_eq!(
        world.contents(),
        [("Cases".into(), vec![2, 3]), ("Empty".into(), vec![])]
    );
    assert_eq!(
        *world.store.saves.lock().unwrap(),
        ["30355550178:2", "20:0"]
    );

    let log = ["logon", "play", "hello", "load 30355550178"];
    assert_eq!(world.gc.take_log(), log);
    sleep(Duration::from_millis(4_900)).await;
    assert_eq!(world.gc.take_log(), [""; 0], "held in case more follows");
    sleep(Duration::from_millis(200)).await;
    assert_eq!(world.gc.take_log(), ["stop"]);
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.take_log(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn work_in_quick_succession_shares_one_gc_session() {
    let world = World::ready(vec![loose(1)]).await;
    for _ in 0..3 {
        sleep(Duration::from_secs(4)).await;
        world.gateway.refresh_units(false).await.unwrap();
    }
    assert_eq!(world.gc.take_log(), [""; 0]);
    sleep(Duration::from_secs(6)).await;
    assert_eq!(world.gc.take_log(), ["stop"]);
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.gc.take_log(), ["play", "hello"]);
}

#[tokio::test(start_paused = true)]
async fn keeps_the_name_steam_shows_to_friends() {
    let world = World::ready(vec![]).await;
    world.gc.persona_name("  Liam ");
    let snapshot = world
        .until(|snapshot| {
            snapshot.auth
                == AuthState::Ready {
                    display_name: Some("Liam".into()),
                }
        })
        .await;
    assert!(snapshot.revision > 0);
    let saved = world.file.load().unwrap();
    assert_eq!(saved.display_name.as_deref(), Some("Liam"));
    let path = world.dir.path().join("sessions");
    let file = std::fs::read_dir(path).unwrap().next().unwrap().unwrap();
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    world.gc.persona_name("   ");
    settle().await;
    assert_eq!(world.gateway.snapshot().revision, snapshot.revision);
}

#[tokio::test(start_paused = true)]
async fn waits_for_cs2_to_close_on_the_other_device_and_never_plays_meanwhile() {
    let world = World::new(vec![loose(1)]);
    // The GC only answers once nobody else plays.
    world.gc.rules(|rules| rules.welcomes = false);
    world.gateway.ensure_connected();
    world.until_detail("Connecting to CS2…").await;
    settle().await;
    world.gc.play_elsewhere(true);
    world.until_detail(CS2_RUNNING).await;
    settle().await;
    let snapshot = world.gateway.snapshot();
    assert_eq!(snapshot.sync_error.as_deref(), Some(CS2_RUNNING));
    assert_eq!(world.gc.take_log().last().unwrap(), "stop");

    let revision = world.gateway.snapshot().revision;
    sleep(Duration::from_secs(900)).await;
    assert_eq!(world.gc.take_log(), [""; 0]);
    assert_eq!(
        world.gateway.snapshot().revision,
        revision,
        "not even a try"
    );
    assert_eq!(world.detail().as_deref(), Some(CS2_RUNNING));

    world.gc.rules(|rules| rules.welcomes = true);
    world.gc.play_elsewhere(false);
    let snapshot = world.synced().await;
    assert_eq!(snapshot.sync_error, None);
    assert_eq!(world.gc.take_log(), ["play", "hello"]);
}

#[tokio::test(start_paused = true)]
async fn cs2_starting_elsewhere_later_only_blocks_new_sessions() {
    let world = World::ready(vec![loose(1)]).await;
    world.gc.play_elsewhere(true);
    let snapshot = world.until(|snapshot| snapshot.sync_error.is_some()).await;
    assert!(matches!(snapshot.auth, AuthState::Ready { .. }));
    settle().await;
    assert_eq!(world.gc.take_log(), ["stop"]);
    let refresh = world.gateway.refresh_units(true).await;
    assert_eq!(refused(refresh), (409, CS2_RUNNING.into()));
    assert_eq!(world.gc.take_log(), [""; 0]);
    assert_eq!(world.loose(), [1], "what we know stays on screen");

    world.gc.play_elsewhere(false);
    world.until(|snapshot| snapshot.sync_error.is_none()).await;
    world.gateway.refresh_units(true).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn tries_the_first_sync_again_with_backoff_until_the_gc_answers() {
    let world = World::new(vec![loose(1)]);
    world.gc.rules(|rules| rules.welcomes = false);
    world.gateway.ensure_connected();
    let silent = "The CS2 Game Coordinator didn't respond in time.";
    world.until_detail(silent).await;
    assert_eq!(world.gateway.snapshot().sync_error.as_deref(), Some(silent));
    let start = Instant::now();
    world.gc.take_log();
    // Tries start 2, 4 and 8 seconds after a failure, which takes 30.
    for due in [2, 2 + 30 + 4, 36 + 30 + 8] {
        world.gc.until_asked("play").await;
        let late = start.elapsed().as_secs_f32() - due as f32;
        assert!((0.0..0.2).contains(&late), "{late}");
        world.gc.take_log();
    }
    world.gc.rules(|rules| rules.welcomes = true);
    let snapshot = world.synced().await;
    assert_eq!(snapshot.sync_error, None);
}

#[tokio::test(start_paused = true)]
async fn a_fatal_gc_error_is_shown_and_does_not_end_anything() {
    use steam_vent_proto_common::protobuf::Enum;
    use steam_vent_proto_csgo::cstrike15_gcmessages::{
        CMsgGCCStrike15_v2_ClientLogonFatalError as FatalError, ECsgoGCMsg,
    };
    let kind = ECsgoGCMsg::k_EMsgGCCStrike15_v2_ClientLogonFatalError.value();
    for (message, shown) in [("Banned", "Banned"), ("", "4")] {
        let world = World::new(vec![loose(1)]);
        world.gc.rules(|rules| rules.welcomes = false);
        world.gateway.ensure_connected();
        world.until_detail("Connecting to CS2…").await;
        sleep(Duration::from_secs(1)).await;
        let error = FatalError {
            errorcode: Some(4),
            message: Some(message.into()),
            ..Default::default()
        };
        world.gc.gc_message(kind.cast_unsigned(), &error);
        world
            .until_detail(&format!("Logon Fatal Error: {shown}"))
            .await;
        world.gc.rules(|rules| rules.welcomes = true);
        world.synced().await;
    }
}

#[tokio::test(start_paused = true)]
async fn requests_before_the_first_sync_say_what_is_missing() {
    let world = World::new(vec![loose(1)]);
    let gateway = &world.gateway;
    let not_connected = (409, "Not connected to Steam.".to_owned());
    let no_gc = (409, "Not connected to the CS2 Game Coordinator".to_owned());
    assert_eq!(refused(gateway.refresh_units(true).await), not_connected);
    assert_eq!(refused(gateway.web_cookies(false).await), not_connected);
    assert_eq!(refused(world.transfer("inventory", "2", &[1]).await), no_gc);
    assert_eq!(refused(gateway.rename_unit("2", "x").await), no_gc);
    assert_eq!(refused(gateway.activate_terminal("1").await), no_gc);
    assert_eq!(refused(gateway.request_next_offer("1", None).await), no_gc);
}
