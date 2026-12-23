use crate::assets::icons;
use crate::components::breakdown_panel::{BreakdownPanel, breakdown_skeleton};
use crate::components::button::small_button;
use crate::components::history_panel::HistoryPanel;
use crate::components::holdings::{holdings, holdings_skeleton};
use crate::components::icon::{busy_icon, icon};
use crate::components::insights::{insights, insights_skeleton};
use crate::components::load_error::load_error;
use crate::components::page_header::{page_header, page_title};
use crate::components::panel::panel;
use crate::components::portfolio_hero::{portfolio_hero, portfolio_hero_skeleton};
use crate::components::scroll_region::{rest_of_page, scrollable};
use crate::components::skeleton::Skeleton;
use crate::components::text::{paragraph, text};
use crate::platform::host;
use crate::state::{AppState, RefreshAccounts, Remote, RemoteData};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, Role, ScrollHandle, SharedString,
    Subscription, Task, Window, div, prelude::*, px,
};
use oi_core::copy::common::{REFRESH, REFRESHING};
use oi_core::copy::dashboard::{
    HOLDINGS_TITLE, INSIGHTS_TITLE, TITLE, UNITS_LOADING, UNITS_PARTIAL, prices_from,
    prices_updated,
};
use oi_core::copy::settings::marketplaces;
use oi_core::items::dashboard_types::Dashboard;
use oi_core::storage::config::storage_api;
use oi_core::utils::format::{RELATIVE_TIME_REFRESH_MS, format_relative_time};
use std::rc::Rc;
use std::time::Duration;

const REFRESH_ICON_SIZE: f32 = 12.0;
const COLUMNS: u16 = 5;
const HOLDINGS_COLUMNS: u16 = 3;
const BREAKDOWN_COLUMNS: u16 = 2;

/// The parts of the page that remember a choice. They live as long as there is data.
struct Panels {
    dashboard: Rc<Dashboard>,
    history: Entity<HistoryPanel>,
    breakdown: Entity<BreakdownPanel>,
}

/// The portfolio at a glance: what it is worth, how that moved, and where the value sits.
pub struct DashboardPage {
    app: Entity<AppState>,
    remote: Entity<Remote<Dashboard>>,
    refresh: Entity<RefreshAccounts>,
    panels: Option<Panels>,
    scroll: ScrollHandle,
    /// Keeps "updated 5 minutes ago" true.
    _clock: Task<()>,
    _watches: [Subscription; 3],
}

impl DashboardPage {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let refresh = cx.new(|_| RefreshAccounts::new(app.clone()));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.observe(&remote, |this, _, cx| {
                this.sync_panels(cx);
                cx.notify();
            }),
            cx.observe(&refresh, |_, _, cx| cx.notify()),
        ];
        let clock = cx.spawn(async move |this, cx| {
            let period = Duration::from_millis(RELATIVE_TIME_REFRESH_MS.into());
            loop {
                cx.background_executor().timer(period).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        let mut page = Self {
            app,
            remote,
            refresh,
            panels: None,
            scroll: ScrollHandle::new(),
            _clock: clock,
            _watches: watches,
        };
        page.sync(cx);
        page.sync_panels(cx);
        page
    }

    /// Asks for the data the settings and the accounts in view call for.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let path = format!(
            "{}?{}",
            storage_api::DASHBOARD,
            app.settings().price_query()
        );
        let (path, revision) = (app.scoped_path(&path), app.revision());
        self.remote
            .update(cx, |remote, cx| remote.sync(path, revision, cx));
    }

    fn sync_panels(&mut self, cx: &mut Context<Self>) {
        let RemoteData::Ready(dashboard) = self.remote.read(cx).data(cx) else {
            self.panels = None;
            return;
        };
        let currency = self.app.read(cx).currency();
        let Some(panels) = &mut self.panels else {
            let history = HistoryPanel::new(Rc::clone(&dashboard), currency);
            let breakdown = BreakdownPanel::new(Rc::clone(&dashboard), currency);
            self.panels = Some(Panels {
                dashboard,
                history: cx.new(|_| history),
                breakdown: cx.new(|_| breakdown),
            });
            return;
        };
        if Rc::ptr_eq(&panels.dashboard, &dashboard) {
            return;
        }
        panels.dashboard = Rc::clone(&dashboard);
        let shown = Rc::clone(&dashboard);
        panels
            .history
            .update(cx, |history, cx| history.show(shown, currency, cx));
        panels
            .breakdown
            .update(cx, |breakdown, cx| breakdown.show(dashboard, currency, cx));
    }

    fn header(&self, window: &Window, cx: &App) -> Div {
        let app = self.app.read(cx);
        let source = marketplaces::name(app.settings().marketplace);
        let updated_at = self
            .panels
            .as_ref()
            .and_then(|panels| panels.dashboard.price_updated_at);
        let description = match updated_at {
            None | Some(0) => prices_from(source),
            Some(at) => prices_updated(&format_relative_time(at, host(cx).now_ms()), source),
        };
        let note = app.is_loading_units().then(|| {
            text(format!("{UNITS_LOADING}…"))
                .type_xs()
                .text_color(colors(cx).muted_foreground)
                .into_any_element()
        });
        let actions = note.into_iter().chain([self.refresh_button(cx)]);
        let title = page_title(TITLE, app.single_account_label(), cx);
        page_header(title, description, actions, window, cx)
    }

    fn refresh_button(&self, cx: &App) -> AnyElement {
        let app = self.app.read(cx);
        let busy = self.refresh.read(cx).is_busy();
        let disabled = busy || app.is_loading_units() || !app.has_ready_account();
        let arrow = icon(icons::REFRESH, REFRESH_ICON_SIZE, colors(cx).foreground);
        let refresh = self.refresh.clone();
        small_button("refresh", app.refresh_label(), disabled, cx)
            .child(busy_icon(arrow, busy))
            .child(text(if busy { REFRESHING } else { REFRESH }))
            .when(!disabled, |button| {
                button.on_click(move |_, _, cx| refresh.update(cx, RefreshAccounts::refresh))
            })
            .into_any_element()
    }

    fn body(&self, window: &mut Window, cx: &App) -> AnyElement {
        if let Some(panels) = &self.panels {
            let hero = portfolio_hero(
                &panels.dashboard,
                self.app.read(cx).currency(),
                &panels.history,
                window,
                cx,
            );
            let totals = panels.dashboard.totals;
            let warning = (totals.units_loaded < totals.units_total).then(|| {
                let words = paragraph(UNITS_PARTIAL, None).type_xs();
                words.text_color(colors(cx).warning)
            });
            let holdings = holdings(&panels.dashboard.top_holdings, &self.app, window, cx);
            let insights = insights(&panels.dashboard.insights, &self.app, window, cx);
            let sections = Sections {
                warning,
                hero,
                holdings,
                breakdown: panels.breakdown.clone(),
                insights,
            };
            return sections
                .lay_out(&self.scroll, window, cx)
                .into_any_element();
        }
        match self.remote.read(cx).data(cx) {
            RemoteData::Error { message, retrying } => {
                let remote = self.remote.clone();
                let retry = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    remote.update(cx, Remote::retry);
                };
                load_error(message, retrying, retry, cx).into_any_element()
            }
            RemoteData::Loading | RemoteData::Ready(_) => {
                let skeleton = Skeleton::of(window, cx);
                let sections = Sections {
                    warning: None,
                    hero: portfolio_hero_skeleton(skeleton, window, cx),
                    holdings: holdings_skeleton(skeleton, window, cx),
                    breakdown: breakdown_skeleton(skeleton, cx),
                    insights: insights_skeleton(skeleton, window, cx),
                };
                sections
                    .lay_out(&self.scroll, window, cx)
                    .into_any_element()
            }
        }
    }
}

/// What the page shows under its header, with data or while it loads.
struct Sections<B> {
    warning: Option<Div>,
    hero: Div,
    holdings: Div,
    breakdown: B,
    insights: Div,
}

impl<B: IntoElement> Sections<B> {
    /// `scroll` is where the page is.
    fn lay_out(
        self,
        scroll: &ScrollHandle,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<B> {
        let holdings = panel(HOLDINGS_TITLE, self.holdings, cx);
        // The breakdown keeps its own height beside the (taller) holdings table.
        let breakdown = div().child(self.breakdown);
        let gap = px(16.0);
        let pair = if Viewport::of(window).is_large_up() {
            div()
                .grid()
                .grid_cols(COLUMNS)
                .gap(gap)
                .child(holdings.col_span(HOLDINGS_COLUMNS))
                .child(breakdown.col_span(BREAKDOWN_COLUMNS).self_start())
        } else {
            div()
                .flex()
                .flex_col()
                .gap(gap)
                .child(holdings)
                .child(breakdown)
        };
        let sections = div()
            .flex()
            .flex_col()
            .gap(gap)
            .pb(gap)
            .children(self.warning)
            .child(self.hero)
            .child(pair)
            .child(panel(INSIGHTS_TITLE, self.insights, cx));
        let region = div()
            .id("dashboard")
            .role(Role::Region)
            .aria_label(SharedString::new_static(TITLE));
        rest_of_page(scrollable(region, scroll).child(sections))
    }
}

impl Render for DashboardPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let error = self.refresh.read(cx).error().map(|error| {
            paragraph(error, None)
                .type_xs()
                .text_color(colors(cx).destructive)
        });
        div()
            .flex()
            .flex_1()
            .flex_col()
            .gap(px(gap))
            .child(self.header(window, cx))
            .children(error)
            .child(self.body(window, cx))
    }
}
