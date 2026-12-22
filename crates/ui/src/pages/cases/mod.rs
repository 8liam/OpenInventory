//! What the account's cases, capsules, trade-ups and drops brought, from its Steam history.

mod body;
mod sync;

use self::body::{KindViews, kind_body};
use self::sync::HistorySync;
use crate::components::cases_skeleton::{cases_body_skeleton, cases_skeleton};
use crate::components::kind_pills::kind_pills;
use crate::components::load_error::load_error;
use crate::components::page_header::{page_header, page_title};
use crate::components::scroll_region::scroll_region;
use crate::components::skeleton::Skeleton;
use crate::components::sync_banner::sync_banner;
use crate::components::text::paragraph;
use crate::state::{AppState, Remote, RemoteData};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Task,
    Window, div, prelude::*, px,
};
use oi_core::cases::config::{DEFAULT_OPENING_KIND, POLL_INTERVAL};
use oi_core::cases::types::{CasesResponse, HistorySyncState, OpeningKind};
use oi_core::copy::cases::{DESCRIPTION, EMPTY, EMPTY_OTHER, TITLE};
use oi_core::storage::config::storage_api;
use std::rc::Rc;

pub struct CasesPage {
    app: Entity<AppState>,
    remote: Entity<Remote<CasesResponse>>,
    kind: OpeningKind,
    /// Counts up to fetch the page again.
    reload: u64,
    sync: HistorySync,
    /// Fetches again and again while the server reads the history.
    polling: Option<Task<()>>,
    /// The parts of the kind on screen that remember something.
    views: Option<KindViews>,
    scroll: ScrollHandle,
    _watches: [Subscription; 2],
}

const fn empty_text(kind: OpeningKind) -> &'static str {
    match kind {
        OpeningKind::Case => EMPTY,
        OpeningKind::Souvenir | OpeningKind::Capsule | OpeningKind::TradeUp | OpeningKind::Drop => {
            EMPTY_OTHER
        }
    }
}

fn is_running(response: &CasesResponse) -> bool {
    response.sync.state == HistorySyncState::Running
}

impl CasesPage {
    pub fn new(app: Entity<AppState>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.ask(cx);
                this.poll(cx);
                cx.notify();
            }),
            cx.observe(&remote, |this, _, cx| {
                this.follow(cx);
                cx.notify();
            }),
        ];
        let mut page = Self {
            app,
            remote,
            kind: DEFAULT_OPENING_KIND,
            reload: 0,
            sync: HistorySync::default(),
            polling: None,
            views: None,
            scroll: ScrollHandle::new(),
            _watches: watches,
        };
        page.ask(cx);
        page.follow(cx);
        page
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let path = format!("{}?kind={}", storage_api::CASES, self.kind.as_str());
        let path = self.app.read(cx).scoped_path(&path);
        let reload = self.reload;
        self.remote
            .update(cx, |remote, cx| remote.sync(path, reload, cx));
    }

    fn fetch_again(&mut self, cx: &mut Context<Self>) {
        self.reload += 1;
        self.ask(cx);
    }

    fn response(&self, cx: &App) -> Option<Rc<CasesResponse>> {
        match self.remote.read(cx).data(cx) {
            RemoteData::Ready(response) => Some(response),
            RemoteData::Loading | RemoteData::Error { .. } => None,
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.poll(cx);
        let response = self.response(cx);
        // A refetch keeps the previous response, which may be of another kind.
        let stats = response.as_deref().map(|response| &response.stats);
        let stats = stats.filter(|stats| stats.kind == self.kind && stats.total > 0);
        self.views = match (stats, self.views.take()) {
            (Some(stats), Some(views)) => {
                views.show(stats, cx);
                Some(views)
            }
            (Some(stats), None) => Some(KindViews::new(stats, cx)),
            (None, _) => None,
        };
    }

    /// The server reads the history in the background, so ask how far it is while it does and
    /// somebody looks.
    fn poll(&mut self, cx: &mut Context<Self>) {
        let is_running = self
            .response(cx)
            .is_some_and(|response| is_running(&response));
        if !is_running || !self.app.read(cx).is_visible() {
            self.polling = None;
        } else if self.polling.is_none() {
            self.polling = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(POLL_INTERVAL).await;
                    if this.update(cx, Self::fetch_again).is_err() {
                        break;
                    }
                }
            }));
        }
    }

    fn select(&mut self, kind: OpeningKind, cx: &mut Context<Self>) {
        self.kind = kind;
        self.ask(cx);
        self.follow(cx);
        cx.notify();
    }

    fn content(
        &self,
        response: &CasesResponse,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sync = &response.sync;
        let start = cx.listener(|this, _, _, cx| this.start_sync(cx));
        let banner = sync_banner(sync, self.sync.is_pending(), self.sync.error(), start, cx);
        let page = cx.weak_entity();
        let select = move |kind, _: &mut Window, cx: &mut App| {
            // The page may be gone by now.
            let _ = page.update(cx, |this, cx| this.select(kind, cx));
        };
        let pills = kind_pills(self.kind, &response.stats.kind_counts, select, cx);
        let empty = empty_text(self.kind);
        let body = if response.stats.kind != self.kind {
            let skeleton = Skeleton::of(window, cx);
            Some(cases_body_skeleton(skeleton, window, cx).into_any_element())
        } else if let Some(views) = &self.views {
            Some(kind_body(&response.stats, views, empty, window, cx).into_any_element())
        } else {
            (!is_running(response)).then(|| {
                let words = paragraph(empty, None).flex_none();
                let words = words.text_color(colors(cx).muted_foreground);
                words.into_any_element()
            })
        };
        let sections = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .pb(px(16.0))
            .child(banner)
            .child(pills)
            .children(body);
        scroll_region("cases", TITLE, &self.scroll, cx)
            .child(sections)
            .into_any_element()
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.remote.read(cx).data(cx) {
            RemoteData::Ready(response) => self.content(&response, window, cx),
            RemoteData::Loading => {
                let skeleton = Skeleton::of(window, cx);
                cases_skeleton(skeleton, window, cx).into_any_element()
            }
            RemoteData::Error { message, retrying } => {
                let remote = self.remote.clone();
                let retry = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    remote.update(cx, Remote::retry);
                };
                load_error(message, retrying, retry, cx).into_any_element()
            }
        }
    }
}

impl Render for CasesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let title = page_title(TITLE, self.app.read(cx).single_account_label(), cx);
        div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(gap))
            .child(page_header(title, DESCRIPTION.to_owned(), [], window, cx))
            .child(self.body(window, cx))
    }
}
