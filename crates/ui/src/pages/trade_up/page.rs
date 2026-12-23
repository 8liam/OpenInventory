use super::calculator::Calculator;
use super::finder::Finder;
use crate::components::button::pill;
use crate::components::page_header::{page_header, page_title};
use crate::components::rarity_picker::rarity_picker;
use crate::components::scroll_region::{rest_of_page, scroll_region};
use crate::components::tradeup_finder_results::OpenContract;
use crate::state::AppState;
use crate::viewport::Viewport;
use gpui::{
    Context, Div, Entity, IntoElement, Render, Role, ScrollHandle, Stateful, Subscription, Window,
    div, prelude::*, px,
};
use oi_core::copy::tradeup::{DESCRIPTION, TITLE};
use oi_core::tradeup::config::DEFAULT_INPUT_RARITY;
use oi_core::tradeup::page_config::TradeUpView;

/// The calculator and the finder, of which one shows. Both load at once and share the rarity.
pub struct TradeUpPage {
    app: Entity<AppState>,
    view: TradeUpView,
    rarity: &'static str,
    calculator: Entity<Calculator>,
    finder: Entity<Finder>,
    scroll: ScrollHandle,
    _watches: [Subscription; 2],
}

impl TradeUpPage {
    pub fn new(app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let rarity = DEFAULT_INPUT_RARITY;
        let calculator = cx.new(|cx| Calculator::new(app.clone(), rarity, window, cx));
        let finder = cx.new(|cx| Finder::new(app.clone(), rarity, window, cx));
        let watches = [
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.subscribe_in(&finder, window, |this, _, OpenContract(ids), window, cx| {
                this.calculator.update(cx, |calculator, cx| {
                    calculator.pick(ids.clone(), window, cx)
                });
                this.show(TradeUpView::TradeUp, cx);
            }),
        ];
        Self {
            app,
            view: TradeUpView::TradeUp,
            rarity,
            calculator,
            finder,
            scroll: ScrollHandle::new(),
            _watches: watches,
        }
    }

    fn show(&mut self, view: TradeUpView, cx: &mut Context<Self>) {
        self.view = view;
        cx.notify();
    }

    fn set_rarity(&mut self, rarity: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.rarity = rarity;
        self.calculator.update(cx, |calculator, cx| {
            calculator.set_rarity(rarity, window, cx);
        });
        self.finder
            .update(cx, |finder, cx| finder.set_rarity(rarity, cx));
        cx.notify();
    }

    fn header(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let view = cx.entity();
        let choose = move |rarity, window: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |this, cx| this.set_rarity(rarity, window, cx));
        };
        let picker = rarity_picker(self.rarity, choose, window, cx);
        let title = page_title(TITLE, self.app.read(cx).single_account_label(), cx);
        let actions = [picker.into_any_element()];
        page_header(title, DESCRIPTION.to_owned(), actions, window, cx)
    }

    fn views(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let pills = TradeUpView::ALL.iter().map(|&view| {
            let label = view.label();
            pill(label, label, view == self.view, false, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.show(view, cx)))
        });
        div()
            .id("views")
            .role(Role::Group)
            .aria_label(TITLE)
            .flex()
            .flex_none()
            .flex_wrap()
            .gap(px(6.0))
            .mb(px(16.0))
            .children(pills)
    }
}

impl Render for TradeUpPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let view = match self.view {
            TradeUpView::TradeUp => self.calculator.clone().into_any_element(),
            TradeUpView::Finder => self.finder.clone().into_any_element(),
        };
        let content = scroll_region("trade-up", TITLE, &self.scroll, cx);
        div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(gap))
            .child(self.header(window, cx))
            .child(self.views(cx))
            .child(rest_of_page(content.child(div().pb(px(8.0)).child(view))))
    }
}
