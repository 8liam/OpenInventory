//! The data of `test/fake-api.ts` and `test/fixtures.ts`. Change what a test is about with
//! struct update syntax: `ItemView { price: None, ..item() }`.
#![allow(
    dead_code,
    reason = "the pages that need the rest are still being ported"
)]

use oi_core::accounts::types::Account;
use oi_core::cases::types::{
    CaseOpening, CaseRarityStat, CaseStats, CaseTier, KindCounts, OpeningKind, RaritySlice,
};
use oi_core::items::dashboard_types::{
    Dashboard, DashboardInsights, DashboardTotals, HistoryPoint, Holding, LocationSlice, Slice,
    ValueChange,
};
use oi_core::items::types::ItemView;
use oi_core::storage::config::dashboard::DAY_MS;
use oi_core::storage::types::{
    AccountState, AppSnapshot, AuthState, StorageSnapshot, TransferState,
};
use oi_web::dom::now_ms;

pub const STEAM_ID_A: &str = "76561198000000001";
pub const STEAM_ID_B: &str = "76561198000000002";

pub fn storage_snapshot() -> StorageSnapshot {
    StorageSnapshot {
        auth: AuthState::Ready {
            display_name: Some("Alpha".to_owned()),
        },
        units: Vec::new(),
        loading_units: false,
        transfer: TransferState::Idle,
        sync_error: None,
        revision: 1,
    }
}

pub fn account_state(steam_id: &str) -> AccountState {
    AccountState {
        account: Account {
            steam_id: steam_id.to_owned(),
            label: None,
            added_at: 0,
        },
        display_name: Some("Alpha".to_owned()),
        snapshot: storage_snapshot(),
    }
}

pub fn app_snapshot(accounts: impl IntoIterator<Item = AccountState>) -> AppSnapshot {
    AppSnapshot {
        accounts: accounts.into_iter().collect(),
        login: AuthState::SignedOut,
        last_login: None,
        revision: 1,
    }
}

pub fn item() -> ItemView {
    ItemView {
        id: "item-1".to_owned(),
        name: "AK-47 | Redline".to_owned(),
        market_hash_name: Some("AK-47 | Redline (Field-Tested)".to_owned()),
        image_url: None,
        rarity_color: Some("#eb4b4b".to_owned()),
        rarity_name: Some("Classified".to_owned()),
        category: "Rifle".to_owned(),
        custom_name: None,
        wear: Some(0.2),
        paint_seed: None,
        paint_index: None,
        min_wear: None,
        max_wear: None,
        wear_name: Some("Field-Tested".to_owned()),
        is_stat_trak: false,
        is_souvenir: false,
        stickers: Vec::new(),
        charms: Vec::new(),
        pattern: None,
        terminal: None,
        video_url: None,
        tradable_after: None,
        price: Some(12.5),
        location_id: "inventory".to_owned(),
        location_name: "Inventory".to_owned(),
        collections: Vec::new(),
        account_id: STEAM_ID_A.to_owned(),
        note: None,
        inspect_link: None,
    }
}

pub fn slice(label: &str, value: f64, count: u32) -> Slice {
    Slice {
        label: label.to_owned(),
        value,
        count,
        color: None,
    }
}

pub fn holding() -> Holding {
    Holding {
        name: "Dreams & Nightmares Case".to_owned(),
        image_url: None,
        rarity_color: None,
        count: 3,
        unit_price: 1.5,
        total_value: 4.5,
    }
}

/// One point a day, the last one now.
pub fn history(count: u32) -> Vec<HistoryPoint> {
    let point = |index: u32| HistoryPoint {
        taken_at: now_ms() - i64::from(count - 1 - index) * DAY_MS,
        total_value: 100.0 + f64::from(index) * 10.0,
        inventory_value: 60.0 + f64::from(index) * 5.0,
        storage_value: 40.0 + f64::from(index) * 5.0,
    };
    (0..count).map(point).collect()
}

pub fn dashboard() -> Dashboard {
    let location = |id: &str, slice| LocationSlice {
        id: id.to_owned(),
        slice,
    };
    Dashboard {
        currency: "USD".to_owned(),
        price_updated_at: None,
        totals: DashboardTotals {
            value: 1234.56,
            item_count: 42,
            inventory_value: 800.0,
            storage_value: 434.56,
            charms_value: 0.0,
            units_loaded: 2,
            units_total: 3,
        },
        change: ValueChange {
            day: Some(5.0),
            week: None,
            month: None,
        },
        history: history(5),
        by_category: vec![
            slice("Rifles", 600.0, 10),
            slice("Pistols", 300.0, 5),
            slice("Knives", 100.0, 1),
        ],
        by_rarity: vec![slice("Covert", 700.0, 3), slice("Classified", 200.0, 4)],
        by_wear: vec![
            slice("Factory New", 500.0, 2),
            slice("Field-Tested", 400.0, 8),
        ],
        by_location: vec![
            location("inventory", slice("Inventory", 800.0, 30)),
            location("unit-1", slice("Unit A", 434.56, 12)),
        ],
        top_holdings: vec![holding()],
        insights: DashboardInsights {
            lowest_floats: Vec::new(),
            highest_floats: Vec::new(),
            stacks: Vec::new(),
        },
    }
}

pub fn case_stats() -> CaseStats {
    let rarity = |key, label: &str, color: &str, count, since_last| CaseRarityStat {
        key,
        slice: RaritySlice {
            label: label.to_owned(),
            color: color.to_owned(),
            count,
        },
        since_last,
        has_drop: true,
        uncertain: false,
    };
    CaseStats {
        kind: OpeningKind::Case,
        kind_counts: KindCounts {
            case: 100,
            ..KindCounts::default()
        },
        total: 100,
        gold: 2,
        stat_trak: 10,
        first_opened_at: Some(1_577_836_800_000),
        last_opened_at: Some(1_767_225_600_000),
        cases_since_gold: Some(5),
        cases_to_first_gold: Some(40),
        rarity: Vec::new(),
        case_rarities: vec![
            rarity(CaseTier::MilSpec, "Mil-spec", "4b69ff", 80, 0),
            rarity(CaseTier::Restricted, "Restricted", "8847ff", 16, 3),
            rarity(CaseTier::Classified, "Classified", "d32ce6", 3, 12),
            rarity(CaseTier::Covert, "Covert", "eb4b4b", 1, 40),
        ],
        rarest: Vec::new(),
        top_items: Vec::new(),
        top_cases: Vec::new(),
        per_month: Vec::new(),
        recent: Vec::new(),
    }
}

pub fn opening() -> CaseOpening {
    CaseOpening {
        item_name: "AK-47 | Redline".to_owned(),
        image_url: None,
        color: Some("eb4b4b".to_owned()),
        is_stat_trak: false,
        is_gold: false,
        case_name: Some("Prisma Case".to_owned()),
        opened_at: 1_748_736_000_000,
    }
}
