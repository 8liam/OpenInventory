use super::candidates::{Candidates, Picks};
use super::config::{LIST_HEIGHT, ROW_HEIGHT, ROWS_THAT_FIT, panel_title};
use super::row::CandidateRow;
use super::slots::{Remove, slots};
use crate::components::button::{DISABLED_OPACITY, ghost_button, small_button};
use crate::components::data_table::config::keys;
use crate::components::item_action::ItemContext;
use crate::components::item_grid::rows::Rows;
use crate::components::item_search::{item_search, needle, search_field};
use crate::components::long_list::whole_rows;
use crate::components::panel::{card, panel_title as title_text};
use crate::components::scrollbar::{Grip, ScrollArea, WIDTH as SCROLLBAR_WIDTH, scrollbar};
use crate::components::text::{paragraph, text};
use crate::components::text_field::{TextField, TextFieldEvent};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    AnyElement, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, KeyDownEvent,
    ListOffset, ListSizingBehavior, Pixels, Render, Role, Stateful, Subscription, Window, div,
    list, prelude::*, px,
};
use oi_core::copy::tradeup::{AUTO_FILL, CLEAR, INPUTS, NO_CANDIDATES};
use oi_core::tradeup::page_config::labels::NO_MATCHES;
use std::cell::Cell;
use std::rc::Rc;

const PANEL_PADDING: f32 = 16.0;
const PANEL_BORDER: f32 = 1.0;

/// What the user wants to do with the selection, which is the page's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TradeUpInputsEvent {
    /// Puts the item with this id in, or takes it out.
    Toggle(String),
    AutoFill,
    Clear,
}

/// A place for each input on top, a funnel down to the outcome, then every skin that can go in,
/// cheapest first.
pub struct TradeUpInputs {
    candidates: Rc<Candidates>,
    picks: Rc<Picks>,
    context: ItemContext,
    search: Entity<TextField>,
    /// The places of the candidates the search leaves.
    shown: Vec<usize>,
    rows: Rows,
    active: usize,
    focus: FocusHandle,
    grip: Grip,
    /// How far down the list was after the last turn of the wheel.
    scrolled: Rc<Cell<Pixels>>,
    _watch: Subscription,
}

impl EventEmitter<TradeUpInputsEvent> for TradeUpInputs {}

impl TradeUpInputs {
    pub fn new(
        candidates: Rc<Candidates>,
        picks: Rc<Picks>,
        context: ItemContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| search_field(window, cx));
        let watch = cx.subscribe(&search, |this, _, event, cx| {
            if matches!(event, TextFieldEvent::Changed(_)) {
                this.filter(cx);
                this.scroll_to_top();
            }
        });
        let mut inputs = Self {
            candidates,
            picks,
            context,
            search,
            shown: Vec::new(),
            rows: Rows::default(),
            active: 0,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            grip: Grip::default(),
            scrolled: Rc::default(),
            _watch: watch,
        };
        inputs.filter(cx);
        inputs
    }

    /// Other candidates of the same rarity, or other picks. The search and the scroll position stay.
    pub fn set(
        &mut self,
        candidates: Rc<Candidates>,
        picks: Rc<Picks>,
        context: ItemContext,
        cx: &mut Context<Self>,
    ) {
        let is_other = !Rc::ptr_eq(&self.candidates, &candidates);
        self.candidates = candidates;
        self.picks = picks;
        self.context = context;
        if is_other {
            self.filter(cx);
        }
        cx.notify();
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text(cx);
        self.shown = self.candidates.matching(&needle(&query));
        let last = self.shown.len().saturating_sub(1);
        self.active = self.active.min(last);
        let top = self.rows.list.logical_scroll_top();
        self.rows.reset(self.shown.len(), top, ROW_HEIGHT);
        cx.notify();
    }

    fn scroll_to_top(&mut self) {
        self.active = 0;
        self.rows.list.scroll_to(ListOffset::default());
    }

    fn toggle(&mut self, index: usize, cx: &mut Context<Self>) {
        self.active = index;
        let item = self.shown.get(index).map(|&at| &self.candidates.items[at]);
        if let Some(item) = item.filter(|item| self.picks.may_toggle(item)) {
            cx.emit(TradeUpInputsEvent::Toggle(item.id.clone()));
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Keys pressed on something inside a row are for that.
        if !self.focus.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let page = whole_rows(LIST_HEIGHT, ROW_HEIGHT);
        let last = self.shown.len().saturating_sub(1);
        let next = match event.keystroke.key.as_str() {
            keys::NEXT => self.active + 1,
            keys::PREVIOUS => self.active.saturating_sub(1),
            keys::PAGE_DOWN => self.active + page,
            keys::PAGE_UP => self.active.saturating_sub(page),
            keys::FIRST => 0,
            keys::LAST => last,
            key if keys::ACTIVATE.contains(&key) => {
                cx.stop_propagation();
                self.toggle(self.active, cx);
                return;
            }
            _ => return,
        };
        cx.stop_propagation();
        self.active = next.min(last);
        self.rows.reveal(self.active);
        cx.notify();
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        let nothing_to_pick = self.candidates.items.is_empty();
        let nothing_picked = self.picks.items.is_empty();
        let fill = small_button("auto-fill", AUTO_FILL, nothing_to_pick, cx)
            .child(text(AUTO_FILL))
            .when(!nothing_to_pick, |button| {
                let fill = |_: &mut Self, _: &_, _: &mut Window, cx: &mut Context<Self>| {
                    cx.emit(TradeUpInputsEvent::AutoFill);
                };
                button.on_click(cx.listener(fill))
            });
        let clear = ghost_button("clear", CLEAR, cx)
            .h(px(28.0))
            .px(px(8.0))
            .type_xs()
            .child(text(CLEAR))
            .map(|button| {
                if nothing_picked {
                    let button = button.opacity(DISABLED_OPACITY).tab_stop(false);
                    return button.cursor_default();
                }
                let clear = |_: &mut Self, _: &_, _: &mut Window, cx: &mut Context<Self>| {
                    cx.emit(TradeUpInputsEvent::Clear);
                };
                button.on_click(cx.listener(clear))
            });
        let title = panel_title(self.picks.items.len(), self.candidates.input_count);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .px(px(PANEL_PADDING))
            .pt(px(14.0))
            .child(title_text(title))
            .child(div().flex().gap(px(8.0)).child(fill).child(clear))
    }

    fn row(
        &self,
        index: usize,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let item = &self.candidates.items[self.shown[index]];
        let is_active = index == self.active;
        let row = CandidateRow {
            item,
            context: &self.context,
            width,
            is_picked: self.picks.contains(item),
            is_disabled: !self.picks.may_toggle(item),
            has_keyboard: is_active
                && self.focus.is_focused(window)
                && window.last_input_was_keyboard(),
        };
        let view = cx.entity();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |this, cx| this.toggle(index, cx));
        };
        row.element(toggle, window, cx)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.shown.len())
            .when(is_active, |row| row.aria_active_descendant())
    }

    fn list(&self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let muted = colors(cx).muted_foreground;
        if self.candidates.items.is_empty() {
            let words = paragraph(NO_CANDIDATES, None);
            return words.text_color(muted).into_any_element();
        }
        if self.shown.is_empty() {
            let words = text(NO_MATCHES).py(px(16.0));
            return words.text_color(muted).into_any_element();
        }
        self.rows.estimate(ROW_HEIGHT);
        let draw = cx.processor(move |this, index: usize, window, cx| {
            this.row(index, width, window, cx).into_any_element()
        });
        let rows = list(self.rows.list.clone(), draw).w_full();
        // A few rows are as high as they are; more scroll in a box of a known height.
        let rows = if self.shown.len() > ROWS_THAT_FIT {
            rows.h(LIST_HEIGHT)
        } else {
            rows.with_sizing_behavior(ListSizingBehavior::Infer)
                .max_h(LIST_HEIGHT)
        };
        let bar = scrollbar(ScrollArea::List(self.rows.list.clone()), self.grip.clone());
        let bar = div().absolute().top_0().bottom_0().right_0().child(bar);
        let (moving, scrolled) = (self.rows.list.clone(), Rc::clone(&self.scrolled));
        div()
            .id("candidates")
            .role(Role::List)
            .aria_label(INPUTS)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            // The page around it scrolls once the list is at its end, not together with it.
            .on_scroll(move |_, _, cx| {
                let now = moving.scroll_px_offset_for_scrollbar().y;
                if scrolled.replace(now) != now {
                    cx.stop_propagation();
                }
            })
            .relative()
            .child(rows)
            .child(self.rows.watch_width(cx))
            .child(bar.w(px(SCROLLBAR_WIDTH)))
            .into_any_element()
    }
}

impl Render for TradeUpInputs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inset = 2.0 * (PANEL_PADDING + PANEL_BORDER);
        let width = f32::from(Viewport::of(window).content_width()) - inset;
        let remove: Remove = Rc::new(cx.listener(|_, id: &str, _, cx| {
            cx.emit(TradeUpInputsEvent::Toggle(id.to_owned()));
        }));
        let slots = slots(&self.candidates, &self.picks, &remove, width, window, cx);
        let search = item_search(&self.search, window, cx);
        card(cx).child(self.header(cx)).child(
            div()
                .p(px(PANEL_PADDING))
                .pt(px(12.0))
                .child(slots)
                .child(search)
                .child(self.list(width, cx)),
        )
    }
}
