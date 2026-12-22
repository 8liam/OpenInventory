use super::config::TRANSFER_STATUS_ID;
use crate::dom::focus_without_scroll;
use leptos::prelude::document;
use wasm_bindgen::JsCast;

/// Puts focus on the transfer status region. Call it while the control that has focus is still
/// mounted and is about to go away because a transfer started, so focus never falls to `<body>`.
pub fn focus_transfer_status() {
    let region = document().get_element_by_id(TRANSFER_STATUS_ID);
    if let Some(region) = region.and_then(|region| region.dyn_into().ok()) {
        focus_without_scroll(&region);
    }
}
