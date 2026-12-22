//! The page's two buttons, and what a reload that failed says.

use super::page::StoragePage;
use crate::assets::icons;
use crate::components::button::small_button;
use crate::components::icon::{busy_icon, icon};
use crate::components::load_error::titled_error;
use crate::components::text::text;
use crate::state::post;
use crate::theme::colors;
use gpui::{AnyElement, Context, Div, FocusHandle, SharedString, Toggled, Window, div, prelude::*};
use oi_core::copy::storage::{
    CLOSE_ORGANISER, LOADING_UNITS, ORGANISE, REFRESH_UNITS, RELOAD_FAILED,
};
use oi_core::storage::config::storage_api;

const ICON_SIZE: f32 = 12.0;

/// The reload the user asked for.
pub(super) struct Reload {
    pending: bool,
    /// Stays while the next try runs.
    error: Option<SharedString>,
    button: FocusHandle,
    /// What the error is in, to know whether its button has the focus.
    band: FocusHandle,
}

impl Reload {
    pub fn new(cx: &gpui::App) -> Self {
        Self {
            pending: false,
            error: None,
            button: cx.focus_handle().tab_index(0).tab_stop(true),
            band: cx.focus_handle(),
        }
    }
}

impl StoragePage {
    fn is_reloading(&self, cx: &gpui::App) -> bool {
        self.reload.pending || self.app.read(cx).is_loading_units()
    }

    fn reload_units(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = self.account(cx) else {
            return;
        };
        if self.is_reloading(cx) {
            return;
        }
        let query = self.app.read(cx).settings().price_query();
        let path = format!("{}?{query}", storage_api::REFRESH);
        let answer = post(path, &account.account.steam_id, cx);
        self.reload.pending = true;
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            // The page may be gone by now.
            let _ = this.update_in(cx, |this, window, cx| {
                this.reload.pending = false;
                match answer {
                    Ok(()) => {
                        // The error goes away, and its button with it.
                        if this.reload.band.contains_focused(window, cx) {
                            window.focus(&this.reload.button, cx);
                        }
                        this.reload.error = None;
                    }
                    Err(error) => this.reload.error = Some(error.to_string().into()),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn actions(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let ink = colors(cx).foreground;
        let is_organising = self.organiser.is_some();
        let has_units = self.has_units(cx);
        let words = if is_organising {
            CLOSE_ORGANISER
        } else {
            ORGANISE
        };
        let organise = small_button("organise", words, !has_units, cx)
            .aria_toggled(if is_organising {
                Toggled::True
            } else {
                Toggled::False
            })
            .child(icon(icons::LIST_CHECKS, ICON_SIZE, ink))
            .child(text(words))
            .when(has_units, |button| {
                button
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_organiser(window, cx)))
            });
        let busy = self.is_reloading(cx);
        let words = if busy { LOADING_UNITS } else { REFRESH_UNITS };
        // Enabled while busy, so it keeps the focus. A second press does nothing.
        let reload = small_button("reload", words, false, cx)
            .track_focus(&self.reload.button)
            .child(busy_icon(icon(icons::REFRESH, ICON_SIZE, ink), busy))
            .child(text(words))
            .on_click(cx.listener(|this, _, window, cx| this.reload_units(window, cx)));
        [organise.into_any_element(), reload.into_any_element()]
    }

    pub(super) fn reload_error(&self, cx: &mut Context<Self>) -> Option<Div> {
        let message = self.reload.error.clone()?;
        let retry = cx.listener(|this, _, window, cx| this.reload_units(window, cx));
        let error = titled_error(RELOAD_FAILED, message, false, retry, cx);
        // The page can have an error of its own below, so this one needs its own place.
        let place = div().id("reload-error").track_focus(&self.reload.band);
        Some(div().flex_none().child(place.child(error)))
    }
}
