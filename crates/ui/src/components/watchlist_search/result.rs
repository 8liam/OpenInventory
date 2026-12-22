use super::config::{ICON_SIZE, THUMB_SIDE};
use super::view::WatchlistSearch;
use crate::assets::icons;
use crate::components::button::small_button;
use crate::components::icon::icon;
use crate::components::item_label::{Item, NameFit, item_label};
use crate::components::text::text;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Context, FocusHandle, Role, SharedString, Stateful, Window, div, prelude::*, px};
use oi_core::copy::watchlist as copy;
use oi_core::utils::format::format_money;
use oi_core::watchlist::types::{WatchlistCatalogItem, WatchlistSearchResponse};

/// Where adding a result to the watchlist is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adding {
    Possible,
    Running,
    Done,
}

/// What the server found.
pub struct Found {
    pub response: WatchlistSearchResponse,
    /// Of the button of each result.
    pub buttons: Vec<FocusHandle>,
}

impl Found {
    pub fn new(response: WatchlistSearchResponse, cx: &App) -> Self {
        let button = |_| cx.focus_handle().tab_index(0).tab_stop(true);
        Self {
            buttons: response.results.iter().map(button).collect(),
            response,
        }
    }
}

/// One result. It has one button for every state, so the focus stays when it says "Added".
pub fn result_row(
    item: &WatchlistCatalogItem,
    currency: &str,
    adding: Adding,
    focus: &FocusHandle,
    window: &Window,
    cx: &Context<WatchlistSearch>,
) -> Stateful<gpui::Div> {
    let colors = colors(cx);
    let name = SharedString::from(item.market_hash_name.clone());
    let price = item.price.map_or_else(
        || copy::NO_PRICE.to_owned(),
        |price| format_money(price, currency),
    );
    let (drawing, words) = match adding {
        Adding::Possible => (icons::PLUS, copy::ADD),
        Adding::Running => (icons::PLUS, copy::ADDING),
        Adding::Done => (icons::CHECK, copy::ADDED),
    };
    let label = if adding == Adding::Done {
        copy::added_aria(&name)
    } else {
        copy::add_aria(&name)
    };
    let selector = format!("text:{label}");
    let added = name.clone();
    let button = small_button("add", label, false, cx)
        .debug_selector(|| selector)
        .track_focus(focus)
        .child(icon(drawing, ICON_SIZE, colors.foreground))
        .child(text(words))
        .on_click(cx.listener(move |this, _, _, cx| this.add(&added, cx)));
    let fit = if Viewport::of(window).is_medium_up() {
        NameFit::Single
    } else {
        NameFit::Double
    };
    div()
        .id(name.clone())
        .role(Role::ListItem)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.0))
        .px(px(12.0))
        .py(px(8.0))
        .child(item_label(Item::from(item), THUMB_SIDE, fit, cx).flex_1())
        .child(
            text(price)
                .flex_none()
                .type_sm()
                .tabular()
                .text_color(colors.muted_foreground),
        )
        .child(button)
}
