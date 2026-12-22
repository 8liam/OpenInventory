use super::contract::{contract_key, mentions};
use super::details::details;
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::empty_state::empty_state;
use crate::components::item_search::{item_search, needle, search_field};
use crate::components::panel::card;
use crate::components::text::{paragraph, text};
use crate::components::text_field::TextField;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, Entity, EventEmitter, IntoElement, Pixels, Render, Role, SharedString,
    Stateful, Subscription, Window, div, prelude::*, px,
};
use oi_core::copy::common::EMPTY;
use oi_core::items::tradeup_types::{TradeUpFinderResponse, TradeUpFinderResult};
use oi_core::tradeup::page_config::labels::{CONTRACT, NO_MATCHES, ROI};
use oi_core::utils::format::{format_money, format_percent};
use std::collections::HashSet;
use std::rc::Rc;

const EXPECTED_VALUE: &str = "EV";
const COST: &str = "Cost";
const NONE_TITLE: &str = "No contracts found";
const NONE_BODY: &str = "No complete contract can be built from these skins. Try including storage unit items or another StatTrak filter.";
const HEAD_HEIGHT: Pixels = px(36.0);
const ROW_HEIGHT: Pixels = px(40.0);
const PADDING: Pixels = px(16.0);
const NARROW_PADDING: Pixels = px(8.0);
const BORDER: f32 = 1.0;

/// The user wants these items in the calculator.
pub struct OpenContract(pub Vec<String>);

/// In place of the table when the search found nothing.
pub fn no_contracts(cx: &App) -> Div {
    empty_state(icons::SEARCH_EMPTY, NONE_TITLE, NONE_BODY, cx)
}

/// The best contracts first, each a row that opens.
pub struct TradeUpFinderResults {
    found: Rc<TradeUpFinderResponse>,
    search: Entity<TextField>,
    /// The keys of the open contracts. They stay open when others are found.
    open: HashSet<String>,
    _watch: Subscription,
}

impl EventEmitter<OpenContract> for TradeUpFinderResults {}

impl TradeUpFinderResults {
    pub fn new(
        found: Rc<TradeUpFinderResponse>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| search_field(window, cx));
        Self {
            found,
            _watch: cx.observe(&search, |_, _, cx| cx.notify()),
            search,
            open: HashSet::new(),
        }
    }

    pub fn set(&mut self, found: Rc<TradeUpFinderResponse>, cx: &mut Context<Self>) {
        self.found = found;
        cx.notify();
    }

    fn toggle(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.open.remove(key) {
            self.open.insert(key.to_owned());
        }
        cx.notify();
    }

    /// `rank` is its place among those the search leaves.
    fn contract(
        &self,
        rank: usize,
        contract: &TradeUpFinderResult,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let key = SharedString::from(contract_key(contract));
        let is_open = self.open.contains(key.as_ref());
        let money = |amount| text(format_money(amount, &self.found.currency)).tabular();
        let value_color = if contract.profit >= 0.0 {
            colors.success
        } else {
            colors.destructive
        };
        let roi = if contract.input_cost > 0.0 {
            format_percent(contract.profit / contract.input_cost)
        } else {
            EMPTY.to_owned()
        };
        let name = format!("{CONTRACT} #{}", rank + 1);
        let press = |key: SharedString| {
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                // The button is inside the row, which does the same.
                cx.stop_propagation();
                this.toggle(&key, cx);
            })
        };
        let button = pressable("toggle", name.clone(), cx)
            .aria_expanded(is_open)
            .min_w(px(0.0))
            .rounded_sm()
            .py(px(8.0))
            .child(paragraph(name, None))
            .on_click(press(key.clone()));
        let row = div()
            .id("row")
            .role(Role::Row)
            .flex()
            .items_center()
            .min_h(ROW_HEIGHT)
            .cursor_pointer()
            .border_b_1()
            .border_color(colors.border)
            .hover(|style| style.bg(colors.muted))
            .on_click(press(key.clone()))
            .child(cell(window).flex().child(button))
            .child(cell(window).child(money(contract.expected_value).text_color(value_color)))
            .child(cell(window).child(money(contract.input_cost)))
            .child(cell(window).child(text(roi).tabular()));
        let details = is_open.then(|| {
            let ids: Vec<String> = contract.input_ids.iter().skip(1).cloned().collect();
            let view = cx.entity();
            let open = move |_: &mut Window, cx: &mut App| {
                view.update(cx, |_, cx| cx.emit(OpenContract(ids.clone())));
            };
            let width = f32::from(Viewport::of(window).content_width()) - 2.0 * BORDER;
            details(contract, &self.found.currency, width, open, window, cx)
        });
        div().id(key).child(row).children(details)
    }
}

/// One of four columns, all as wide as each other.
fn cell(window: &Window) -> Div {
    let padding = if Viewport::of(window).is_small_up() {
        PADDING
    } else {
        NARROW_PADDING
    };
    div()
        .flex_1()
        .min_w(px(0.0))
        .px(padding)
        .whitespace_nowrap()
}

impl Render for TradeUpFinderResults {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = colors(cx);
        let needle = needle(&self.search.read(cx).text(cx));
        let shown = self.found.results.iter();
        let shown = shown.filter(|contract| mentions(contract, &needle));
        let contracts: Vec<_> = shown
            .enumerate()
            .map(|(rank, found)| self.contract(rank, found, window, cx))
            .collect();
        let headings = [CONTRACT, EXPECTED_VALUE, COST, ROI];
        let head = div()
            .id("head")
            .role(Role::Row)
            .flex()
            .items_center()
            .h(HEAD_HEIGHT)
            .border_b_1()
            .border_color(colors.border)
            .type_xs()
            .text_color(colors.muted_foreground)
            .children(headings.map(|heading| cell(window).child(text(heading))));
        let nothing = contracts.is_empty().then(|| {
            let words = text(NO_MATCHES).p(px(16.0));
            words.type_body().text_color(colors.muted_foreground)
        });
        let table = card(cx)
            .id("contracts")
            .role(Role::Table)
            .aria_label(CONTRACT)
            .overflow_hidden()
            .type_sm()
            .child(head)
            .children(contracts)
            .children(nothing);
        div()
            .child(item_search(&self.search, window, cx))
            .child(table)
    }
}
