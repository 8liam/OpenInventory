//! What Items and Storage do the same way around their lists.

use crate::components::item_action::ItemAction;
use crate::components::item_collection::{ItemCollection, ItemsLook};
use crate::components::item_inspect::open_inspect;
use crate::components::terminal_activate::confirm_activation;
use crate::components::transfer_bar::{Move, TransferBar};
use crate::platform::open_link;
use crate::state::{AppState, Route, Scope};
use gpui::{App, Entity, SharedString, Window};
use oi_core::accounts::account_names::{account_name, account_text};
use oi_core::storage::types::{AccountState, ActivateTerminalRequest, TransferState};
use std::collections::HashMap;
use std::rc::Rc;

/// How the lists draw their items now, with prices in `currency`.
pub fn look(app: &AppState, currency: SharedString, show_location: bool) -> ItemsLook {
    let by_id = |words: fn(&AccountState) -> String| -> Rc<HashMap<String, SharedString>> {
        let accounts = app.accounts().iter();
        let words =
            accounts.map(|account| (account.account.steam_id.clone(), words(account).into()));
        Rc::new(words.collect())
    };
    let is_all = app.scope() == Some(Scope::All);
    ItemsLook {
        currency,
        threshold: app.settings().float_threshold,
        show_location,
        account_names: is_all.then(|| by_id(|account| account_name(account).to_owned())),
        account_texts: by_id(account_text),
    }
}

/// Does what was pressed inside an item.
pub fn act(
    action: &ItemAction,
    app: &Entity<AppState>,
    collection: &Entity<ItemCollection>,
    currency: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    match action {
        ItemAction::Inspect(item) => open_inspect(item.clone(), currency, window, cx),
        // GPUI plays no videos, so the reel opens in the browser.
        ItemAction::PlayHighlight { video_url, .. } => {
            open_link(&video_url.replace("https://", "http://"), cx)
        }
        ItemAction::ActivateTerminal(item) => {
            let owner = collection.update(cx, |collection, cx| collection.ask_about(item, cx));
            let request = ActivateTerminalRequest {
                account_id: item.account_id.clone(),
                id: item.id.clone(),
            };
            confirm_activation(app, &owner, request, &item.name, window, cx);
        }
        ItemAction::BrowseOffers => {
            app.update(cx, |app, cx| app.open(Route::Terminals, cx));
        }
    }
}

/// Tells the bar what is ticked in `collection`, and what the account it belongs to has now.
pub fn sync_bar(
    app: &Entity<AppState>,
    collection: &Entity<ItemCollection>,
    bar: &Entity<TransferBar>,
    cx: &mut App,
) {
    let selected = collection.read(cx).selected().to_vec();
    let app = app.read(cx);
    let accounts = app.accounts();
    // A move acts on one account. The bar itself refuses a selection of several.
    let account = selected.first().and_then(|first| {
        let mut accounts = accounts.iter();
        accounts.find(|account| account.account.steam_id == first.account_id)
    });
    let is_busy = accounts.iter().any(|account| {
        let is_running = matches!(account.snapshot.transfer, TransferState::Running { .. });
        let mut items = selected.iter();
        is_running && items.any(|item| item.account_id == account.account.steam_id)
    });
    let name = account.filter(|_| accounts.len() > 1);
    let now = Move {
        units: account.map_or_else(Vec::new, |account| account.snapshot.units.clone()),
        account_name: name.map(|account| account_name(account).to_owned().into()),
        busy: is_busy,
        selected,
    };
    bar.update(cx, |bar, cx| bar.set(now, cx));
}
