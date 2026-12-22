use super::config::{HEADER_LEFT, LOGO_TOP, SIGN_IN_NOT_PORTED, not_ported};
use super::nav::{sidebar_nav, tabs};
use super::skeleton::shell_skeleton;
use crate::components::account_status::account_status;
use crate::components::account_switcher::AccountSwitcher;
use crate::components::connection_problem::{connection_problem, lone_card, lone_title};
use crate::components::logo::logo;
use crate::components::page_header::page_title;
use crate::components::panel::card;
use crate::components::partial_notice::partial_notice;
use crate::components::stale_banner::stale_banner;
use crate::components::sync_error::sync_errors;
use crate::components::text::paragraph;
use crate::pages::dashboard::DashboardPage;
use crate::state::{AppState, Route, Scope};
use crate::theme::{TypeScale, colors, fonts};
use crate::viewport::{SIDEBAR_WIDTH, Viewport};
use gpui::{
    App, Context, Div, Entity, IntoElement, KeyBinding, Render, Role, Subscription, Window,
    WindowVisibility, actions, div, prelude::*, px,
};
use oi_core::copy::sign_in;
use oi_core::storage::types::SnapshotConnection;

actions!(openinventory, [FocusNext, FocusPrevious]);

/// The keys the shell acts on. GPUI leaves moving the focus to the app.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}

/// What every page sits in: navigation, the account switcher, banners, and the gates that decide
/// whether the page can be shown.
pub struct Shell {
    app: Entity<AppState>,
    switcher: Entity<AccountSwitcher>,
    /// The Dashboard and the accounts it was opened for. A page is made anew for other accounts,
    /// so no choice carries over from one to the next.
    dashboard: Option<(Scope, Entity<DashboardPage>)>,
    _watches: [Subscription; 3],
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = window.appearance();
        let app = cx.new(|cx| AppState::new(appearance, cx));
        let switcher = cx.new(|cx| AccountSwitcher::new(app.clone(), cx));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.sync_page(cx);
                cx.notify();
            }),
            cx.observe_window_visibility(window, |this, visibility, _, cx| {
                let visible = visibility == WindowVisibility::Visible;
                this.app.update(cx, |app, cx| app.set_visible(visible, cx));
            }),
            cx.observe_window_appearance(window, |this, window, cx| {
                let appearance = window.appearance();
                this.app
                    .update(cx, |app, cx| app.set_appearance(appearance, cx));
            }),
        ];
        Self {
            app,
            switcher,
            dashboard: None,
            _watches: watches,
        }
    }

    pub fn app(&self) -> &Entity<AppState> {
        &self.app
    }

    fn sync_page(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let is_open = app.route() == Route::Dashboard && app.has_ready_account();
        let scope = app.scope().filter(|_| is_open);
        let current = self.dashboard.as_ref().map(|(scope, _)| scope);
        if current != scope.as_ref() {
            self.dashboard = scope.map(|scope| {
                let page = cx.new(|cx| DashboardPage::new(self.app.clone(), cx));
                (scope, page)
            });
        }
    }

    /// The page, or what has to happen before it can be shown.
    fn page(&self, cx: &App) -> Div {
        let app = self.app.read(cx);
        let route = app.route();
        let page = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(16.0));
        if route != Route::Dashboard {
            let words = paragraph(not_ported(route.label()), None);
            return page
                .child(page_title(route.label(), None, cx))
                .child(card(cx).p(px(16.0)).child(words));
        }
        if let Some((_, dashboard)) = &self.dashboard {
            return page
                .children(partial_notice(app, cx))
                .child(dashboard.clone());
        }
        let accounts = app.scoped_accounts();
        let statuses = accounts
            .into_iter()
            .map(|account| account_status(account, &self.app, cx));
        page.child(page_title(route.label(), None, cx))
            .child(div().flex().flex_col().gap(px(12.0)).children(statuses))
    }

    fn frame(&self, window: &Window, cx: &App) -> Div {
        let viewport = Viewport::of(window);
        let gap = if viewport.is_medium_up() { 20.0 } else { 16.0 };
        let main = div()
            .id("main")
            .role(Role::Main)
            .flex()
            .flex_1()
            .flex_col()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .gap(px(gap))
            .p(viewport.page_padding())
            .overflow_hidden()
            .children(stale_banner(&self.app, cx))
            .children(sync_errors(&self.app, cx))
            .child(self.page(cx));
        let switcher = self.switcher.clone();
        if viewport.is_medium_up() {
            let sidebar = sidebar(sidebar_nav(&self.app, cx), switcher, cx);
            div().flex().size_full().child(sidebar).child(main)
        } else {
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(header(
                    div().flex_1().min_w(px(0.0)).child(switcher),
                    window,
                    cx,
                ))
                .child(main)
                .child(tabs(&self.app, window, cx))
        }
    }

    /// Everything inside needs at least one tracked Steam account.
    fn stage(&self, window: &mut Window, cx: &App) -> Div {
        let app = self.app.read(cx);
        if !app.received() {
            return if app.connection() == SnapshotConnection::Disconnected {
                connection_problem(&self.app, cx)
            } else {
                shell_skeleton(window, cx)
            };
        }
        if app.accounts().is_empty() {
            let words = paragraph(SIGN_IN_NOT_PORTED, None);
            let words = words.mt(px(6.0)).text_color(colors(cx).muted_foreground);
            return lone_card(card(cx).child(lone_title(sign_in::TITLE)).child(words), cx);
        }
        self.frame(window, cx)
    }
}

pub fn sidebar(navigation: impl IntoElement, account: impl IntoElement, cx: &App) -> Div {
    let border = colors(cx).border;
    div()
        .flex()
        .flex_none()
        .flex_col()
        .w(SIDEBAR_WIDTH)
        .border_r_1()
        .border_color(border)
        .child(
            div()
                .px(px(16.0))
                .pb(px(16.0))
                .pt(LOGO_TOP)
                .child(logo(true, cx)),
        )
        .child(navigation)
        .child(
            div()
                .border_t_1()
                .border_color(border)
                .p(px(12.0))
                .child(account),
        )
}

pub fn header(account: impl IntoElement, window: &Window, cx: &App) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .border_b_1()
        .border_color(colors(cx).border)
        .pl(HEADER_LEFT)
        .pr(px(16.0))
        .py(px(10.0))
        .child(logo(!Viewport::of(window).is_tiniest(), cx))
        .child(account)
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = colors(cx);
        div()
            .id("openinventory")
            .size_full()
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .bg(colors.background)
            .text_color(colors.foreground)
            .font_family(fonts::SANS)
            .type_body()
            .child(self.stage(window, cx))
    }
}
