use super::view::{TransferBar, TransferBarEvent};
use crate::components::item_collection::ItemCollection;
use crate::state::{AppState, post_json};
use gpui::{Context, Entity, SharedString, Subscription, Window};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::TransferRequest;

/// Lets a page's bar act: it unticks the page's items and asks the server for the moves.
pub fn connect<P: 'static>(
    app: &Entity<AppState>,
    collection: &Entity<ItemCollection>,
    bar: &Entity<TransferBar>,
    window: &mut Window,
    cx: &mut Context<P>,
) -> Subscription {
    let (app, collection) = (app.clone(), collection.clone());
    cx.subscribe_in(bar, window, move |_, bar, event, window, cx| match event {
        TransferBarEvent::Clear => {
            collection.update(cx, ItemCollection::clear_selection);
        }
        TransferBarEvent::Move(request) => send(request, &app, bar, window, cx),
    })
}

fn send<P: 'static>(
    request: &TransferRequest,
    app: &Entity<AppState>,
    bar: &Entity<TransferBar>,
    window: &mut Window,
    cx: &mut Context<P>,
) {
    let answer = post_json(storage_api::TRANSFER.to_owned(), request, cx);
    drop(post_json(storage_api::TRANSFER.to_owned(), request, cx));
    let (app, bar) = (app.clone(), bar.downgrade());
    cx.spawn_in(window, async move |_, cx| {
        let answer = answer
            .await
            .map_err(|error| SharedString::from(error.to_string()));
        // The page may be gone by now. The move goes on without it, and its banner is not on the
        // page.
        let _ = bar.update_in(cx, |bar, window, cx| {
            // The bar goes away with the selection, so its focus moves to what takes over.
            if answer.is_ok() {
                let banner = app.read(cx).transfer_status_focus().clone();
                window.focus(&banner, cx);
            }
            bar.answer(answer, cx);
        });
    })
    .detach();
}
