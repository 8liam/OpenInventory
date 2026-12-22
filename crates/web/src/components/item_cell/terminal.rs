use super::config::{EXPIRES_SEPARATOR, NOTE_LINE_CLASS, OFFER_LINK_CLASS};
use crate::dom::local_date_time;
use crate::router::{Link, Route};
use leptos::prelude::*;
use oi_core::copy::terminal as copy;
use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemView, TerminalView};

/// A Terminal's state, and for an active one in the inventory a link to its offers.
pub fn terminal_lines(item: &ItemView, terminal: TerminalView) -> impl IntoView + use<> {
    let state = if terminal.is_active {
        copy::ACTIVE
    } else {
        copy::SEALED
    };
    let expiry = terminal.expires_at.map(|expires_at| {
        let when = local_date_time(expires_at);
        format!("{EXPIRES_SEPARATOR}{} {when}", copy::EXPIRES)
    });
    let offers = (terminal.is_active && item.location_id == INVENTORY_LOCATION_ID).then(|| {
        view! {
            <Link to=Route::Terminals class=OFFER_LINK_CLASS>
                {copy::VIEW_OFFER}
            </Link>
        }
    });
    view! {
        <p class=NOTE_LINE_CLASS>{state} {expiry}</p>
        {offers}
    }
}
