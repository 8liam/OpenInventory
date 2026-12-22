use crate::components::accounts_panel::AccountsPanel;
use crate::components::page_header::{page_header, page_title};
use crate::components::scroll_region::{rest_of_page, scrollable};
use crate::components::settings_appearance::SettingsAppearance;
use crate::components::settings_data::SettingsData;
use crate::components::settings_items::settings_items;
use crate::components::settings_nav::{NavLayout, RAIL_WIDTH, settings_nav};
use crate::components::settings_pricing::settings_pricing;
use crate::state::AppState;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Pixels, Render, ScrollHandle, Subscription,
    Window, div, prelude::*, px,
};
use oi_core::copy::settings::TITLE;
use oi_core::settings::tabs_config::SettingsTab;

/// The React app says "in this browser", and this one has none.
const DESCRIPTION: &str = "Stored on this computer.";
/// From this width on, the categories stand beside the settings.
const RAIL_FROM: Pixels = px(672.0);
const RAIL_GAP: Pixels = px(24.0);
const ROW_GAP: Pixels = px(16.0);

/// The category on screen, with what it has to remember.
enum Category {
    Appearance(Entity<SettingsAppearance>),
    Items,
    Pricing,
    Accounts(Entity<AccountsPanel>),
    Data(Entity<SettingsData>),
}

impl Category {
    fn open(tab: SettingsTab, app: &Entity<AppState>, cx: &mut App) -> Self {
        let app = app.clone();
        match tab {
            SettingsTab::Appearance => {
                Self::Appearance(cx.new(|cx| SettingsAppearance::new(app, cx)))
            }
            SettingsTab::Items => Self::Items,
            SettingsTab::Pricing => Self::Pricing,
            SettingsTab::Accounts => Self::Accounts(cx.new(|cx| AccountsPanel::new(app, cx))),
            SettingsTab::Data => Self::Data(cx.new(|cx| SettingsData::new(app, cx))),
        }
    }
}

pub struct SettingsPage {
    app: Entity<AppState>,
    tab: SettingsTab,
    category: Category,
    scroll: ScrollHandle,
    nav_scroll: ScrollHandle,
    _watch: Subscription,
}

impl SettingsPage {
    pub fn new(app: Entity<AppState>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let tab = app.read(cx).settings_tab();
        Self {
            _watch: cx.observe(&app, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            category: Category::open(tab, &app, cx),
            scroll: ScrollHandle::new(),
            nav_scroll: ScrollHandle::new(),
            tab,
            app,
        }
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let tab = self.app.read(cx).settings_tab();
        if tab != self.tab {
            self.tab = tab;
            self.category = Category::open(tab, &self.app, cx);
        }
    }

    /// The settings of the open category. They are `width` wide, and the page has `room`.
    fn content(
        &self,
        room: Pixels,
        width: Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match &self.category {
            Category::Appearance(view) => {
                view.update(cx, |view, _| view.set_room(room));
                vec![view.clone().into_any_element()]
            }
            Category::Items => settings_items(&self.app, window, cx)
                .map(IntoElement::into_any_element)
                .into(),
            Category::Pricing => vec![settings_pricing(&self.app, window, cx).into_any_element()],
            Category::Accounts(view) => {
                view.update(cx, |view, _| view.set_width(width));
                vec![view.clone().into_any_element()]
            }
            Category::Data(view) => vec![view.clone().into_any_element()],
        }
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = Viewport::of(window);
        let gap = px(if viewport.is_medium_up() { 20.0 } else { 16.0 });
        let room = viewport.content_width();
        let has_rail = room >= RAIL_FROM;
        let (layout, width) = if has_rail {
            (NavLayout::Rail, room - RAIL_WIDTH - RAIL_GAP)
        } else {
            (NavLayout::Row, room)
        };
        let nav = settings_nav(layout, &self.nav_scroll, &self.app, window, cx);
        let content = div()
            .flex()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(20.0))
            .children(self.content(room, width, window, cx));
        // The rail does not scroll away, and the scroll area is as wide as what is left.
        let settings = div().id("settings").pb(px(16.0));
        let settings = scrollable(settings, &self.scroll);
        let title = page_title(TITLE, None, cx);
        let page = div().flex().flex_1().flex_col().gap(gap).child(page_header(
            title,
            DESCRIPTION.to_owned(),
            [],
            window,
            cx,
        ));
        let body = div().flex().flex_1();
        if has_rail {
            page.child(
                body.gap(RAIL_GAP)
                    .child(nav)
                    .child(rest_of_page(settings.child(content))),
            )
        } else {
            page.child(
                body.child(rest_of_page(
                    settings
                        .flex()
                        .flex_col()
                        .gap(ROW_GAP)
                        .child(nav)
                        .child(content.flex_none()),
                )),
            )
        }
    }
}
