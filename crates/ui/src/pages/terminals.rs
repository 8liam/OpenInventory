use crate::components::load_error::load_error;
use crate::components::page_header::{page_header, page_title};
use crate::components::scroll_region::{rest_of_page, scrollable};
use crate::components::terminal_list::TerminalList;
use crate::components::text::text;
use crate::state::{AppState, Remote, RemoteData};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div,
    prelude::*, px,
};
use oi_core::copy::common::LOADING;
use oi_core::copy::terminal::{NO_TERMINALS, PAGE_DESCRIPTION, PAGE_TITLE};
use oi_core::items::types::InventoryResponse;
use oi_core::storage::config::storage_api;
use std::rc::Rc;

/// The Terminals of one account: activate a sealed one, and look through an active one's offers.
pub struct TerminalsPage {
    app: Entity<AppState>,
    remote: Entity<Remote<InventoryResponse>>,
    /// The answer the list was last made of.
    shown: Option<Rc<InventoryResponse>>,
    list: Option<Entity<TerminalList>>,
    scroll: ScrollHandle,
    _watches: [Subscription; 2],
}

impl TerminalsPage {
    pub fn new(app: Entity<AppState>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.observe(&remote, |this, _, cx| {
                this.sync_list(cx);
                cx.notify();
            }),
        ];
        let mut page = Self {
            app,
            remote,
            shown: None,
            list: None,
            scroll: ScrollHandle::new(),
            _watches: watches,
        };
        page.sync(cx);
        page.sync_list(cx);
        page
    }

    /// Asks for the items the settings and the account in view call for.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let path = format!("{}?{}", storage_api::ITEMS, app.settings().price_query());
        let (path, revision) = (app.scoped_path(&path), app.revision());
        self.remote
            .update(cx, |remote, cx| remote.sync(path, revision, cx));
    }

    /// The list only ever says what the server's inventory does. A Terminal that is gone from it
    /// takes its open question along.
    fn sync_list(&mut self, cx: &mut Context<Self>) {
        let RemoteData::Ready(response) = self.remote.read(cx).data(cx) else {
            self.shown = None;
            self.list = None;
            return;
        };
        let is_shown = |shown: &Rc<_>| Rc::ptr_eq(shown, &response);
        if self.shown.as_ref().is_some_and(is_shown) {
            return;
        }
        match &self.list {
            Some(list) => list.update(cx, |list, cx| list.set_items(&response.items, cx)),
            None => {
                let app = self.app.clone();
                self.list = Some(cx.new(|cx| TerminalList::new(app, &response.items, cx)));
            }
        }
        self.shown = Some(response);
    }

    fn body(&self, cx: &App) -> AnyElement {
        let quiet = |words: &'static str| {
            let words = text(words).type_sm();
            words.text_color(colors(cx).muted_foreground)
        };
        if let Some(list) = &self.list {
            return if list.read(cx).is_empty() {
                quiet(NO_TERMINALS).into_any_element()
            } else {
                list.clone().into_any_element()
            };
        }
        match self.remote.read(cx).data(cx) {
            RemoteData::Error { message, retrying } => {
                let remote = self.remote.clone();
                let retry = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    remote.update(cx, Remote::retry);
                };
                load_error(message, retrying, retry, cx).into_any_element()
            }
            RemoteData::Loading | RemoteData::Ready(_) => quiet(LOADING).into_any_element(),
        }
    }
}

impl Render for TerminalsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let title = page_title(PAGE_TITLE, self.app.read(cx).single_account_label(), cx);
        div()
            .flex()
            .flex_1()
            .flex_col()
            .gap(px(gap))
            .child(page_header(
                title,
                PAGE_DESCRIPTION.to_owned(),
                [],
                window,
                cx,
            ))
            .child(rest_of_page(
                scrollable(div().id("terminals"), &self.scroll).child(self.body(cx)),
            ))
    }
}
