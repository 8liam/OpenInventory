use super::calculator::{column, retry};
use super::paths;
use crate::components::load_error::load_error;
use crate::components::skeleton::Skeleton;
use crate::components::tradeup_finder_controls::{FinderFilters, tradeup_finder_controls};
use crate::components::tradeup_finder_results::{
    OpenContract, TradeUpFinderResults, finder_skeleton, no_contracts,
};
use crate::state::{AppState, Remote, RemoteData};
use gpui::{
    AnyElement, Context, Entity, EventEmitter, IntoElement, Render, Subscription, Window,
    prelude::*,
};
use oi_core::items::tradeup_types::TradeUpFinderResponse;
use oi_core::tradeup::config::finder::DEFAULT_STAT_TRAK_FILTER;

/// Looks for the best contracts among the skins of a rarity. The server does the search; another
/// choice drops the one under way.
pub struct Finder {
    app: Entity<AppState>,
    rarity: &'static str,
    filters: FinderFilters,
    remote: Entity<Remote<TradeUpFinderResponse>>,
    /// Kept while others are searched for, with what is open and searched in it.
    results: Option<(Entity<TradeUpFinderResults>, Subscription)>,
    _watches: [Subscription; 2],
}

impl EventEmitter<OpenContract> for Finder {}

impl Finder {
    pub fn new(
        app: Entity<AppState>,
        rarity: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // A contract of other filters must not be there to open while the new ones load.
        let remote = cx.new(|cx| Remote::new(app.clone(), cx).without_previous());
        let watches = [
            cx.observe(&app, |this, _, cx| this.sync(cx)),
            cx.observe_in(&remote, window, |this, _, window, cx| {
                this.show_results(window, cx);
            }),
        ];
        let mut finder = Self {
            app,
            rarity,
            filters: FinderFilters {
                stat_trak: DEFAULT_STAT_TRAK_FILTER,
                include_storage: false,
            },
            remote,
            results: None,
            _watches: watches,
        };
        finder.sync(cx);
        finder.show_results(window, cx);
        finder
    }

    pub fn set_rarity(&mut self, rarity: &'static str, cx: &mut Context<Self>) {
        self.rarity = rarity;
        self.sync(cx);
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let path = paths::finder(self.rarity, self.filters, &app.settings().price_query());
        let (path, revision) = (app.scoped_path(&path), app.revision());
        self.remote
            .update(cx, |remote, cx| remote.sync(path, revision, cx));
        cx.notify();
    }

    fn show_results(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let RemoteData::Ready(found) = self.remote.read(cx).data(cx) else {
            return;
        };
        if let Some((results, _)) = &self.results {
            results.update(cx, |results, cx| results.set(found, cx));
            return;
        }
        let results = cx.new(|cx| TradeUpFinderResults::new(found, window, cx));
        let watch = cx.subscribe(&results, |_, _, OpenContract(ids), cx| {
            cx.emit(OpenContract(ids.clone()));
        });
        self.results = Some((results, watch));
    }

    fn found(&self, window: &mut Window, cx: &Context<Self>) -> AnyElement {
        match (self.remote.read(cx).data(cx), &self.results) {
            (RemoteData::Error { message, retrying }, _) => {
                load_error(message, retrying, retry(&self.remote), cx).into_any_element()
            }
            (RemoteData::Ready(found), _) if found.results.is_empty() => {
                no_contracts(cx).into_any_element()
            }
            (RemoteData::Ready(_), Some((results, _))) => results.clone().into_any_element(),
            (RemoteData::Loading, _) | (RemoteData::Ready(_), None) => {
                let skeleton = Skeleton::of(window, cx);
                finder_skeleton(skeleton, window, cx).into_any_element()
            }
        }
    }
}

impl Render for Finder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let change = move |filters, _: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |this, cx| {
                this.filters = filters;
                this.sync(cx);
            });
        };
        column(16.0)
            .child(tradeup_finder_controls(self.filters, change, cx))
            .child(self.found(window, cx))
    }
}
