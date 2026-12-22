use super::RemoteStatus;
use crate::components::page_header::HEADING_ID;
use crate::dom::{after_render, restore_lost_focus};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// The error and its Retry button stay mounted (and focused) while a retry runs, and unmount
/// only when the load recovers, which would leave focus on `<body>`. Put focus on the page
/// heading then, so keyboard and screen-reader users carry on from the top of the page. Focus
/// the user has already moved elsewhere is kept.
pub fn use_restore_focus_on_recovery(status: Signal<RemoteStatus>) {
    Effect::new(move |failed: Option<bool>| {
        let failed = failed.unwrap_or(false);
        match status.get() {
            RemoteStatus::Error => true,
            RemoteStatus::Loading => failed,
            RemoteStatus::Ready => {
                if failed {
                    after_render(|| {
                        let heading = document().get_element_by_id(HEADING_ID);
                        let heading = heading.and_then(|heading| heading.dyn_into().ok());
                        restore_lost_focus(heading.as_ref(), None);
                    });
                }
                false
            }
        }
    });
}
