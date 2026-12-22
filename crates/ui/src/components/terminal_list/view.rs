use super::expiry::expiry_text;
use crate::components::item_label::{Item, ItemLabel, NameFit};
use crate::components::offer_panel::OfferPanel;
use crate::components::panel::panel;
use crate::components::status_dot::live_dot;
use crate::components::terminal_activate::TerminalActivate;
use crate::components::text::{paragraph, text};
use crate::platform::{host, local_date_time};
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, Task, Window, div, prelude::*, px,
};
use oi_core::copy::terminal::{ACTIVE_HEADING, IN_STORAGE, SEALED_HEADING};
use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemView, TerminalView};
use oi_core::storage::types::ActivateTerminalRequest;
use std::time::Duration;

const PICTURE_SIDE: f32 = 48.0;
/// Half the time the live dot takes to blink. The countdowns are written again with it.
const BLINK: Duration = Duration::from_millis(800);
/// How often the countdowns are written again when nothing blinks.
const TICK: Duration = Duration::from_mins(1);

/// What can be done with a Terminal from here. The views last as long as it can.
#[derive(Clone)]
enum Part {
    Offers(Entity<OfferPanel>),
    Activate(Entity<TerminalActivate>),
    /// It is sealed and in a storage unit, so it has to be moved first.
    Stored,
    Nothing,
}

struct Row {
    item: ItemView,
    terminal: TerminalView,
    part: Part,
}

impl Row {
    fn is_of(&self, item: &ItemView) -> bool {
        self.item.id == item.id && self.item.account_id == item.account_id
    }
}

pub struct TerminalList {
    app: Entity<AppState>,
    rows: Vec<Row>,
    is_lit: bool,
    _clock: Task<()>,
}

impl TerminalList {
    pub fn new(app: Entity<AppState>, items: &[ItemView], cx: &mut Context<Self>) -> Self {
        let period = if cx.reduce_motion() { TICK } else { BLINK };
        let clock = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(period).await;
                let ticked = this.update(cx, |this: &mut Self, cx| {
                    this.is_lit = cx.reduce_motion() || !this.is_lit;
                    cx.notify();
                });
                if ticked.is_err() {
                    break;
                }
            }
        });
        let mut list = Self {
            app,
            rows: Vec::new(),
            is_lit: true,
            _clock: clock,
        };
        list.set_items(items, cx);
        list
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The Terminals among `items`. One that was here keeps its offers, and its open question.
    pub fn set_items(&mut self, items: &[ItemView], cx: &mut Context<Self>) {
        let terminals = items
            .iter()
            .filter_map(|item| Some((item, item.terminal?)))
            .map(|(item, terminal)| Row {
                item: item.clone(),
                terminal,
                part: self.part(item, terminal.is_active, cx),
            });
        self.rows = terminals.collect();
        cx.notify();
    }

    fn part(&self, item: &ItemView, is_active: bool, cx: &mut Context<Self>) -> Part {
        let known = self.rows.iter().find(|row| row.is_of(item));
        let request = || ActivateTerminalRequest {
            account_id: item.account_id.clone(),
            id: item.id.clone(),
        };
        let is_in_inventory = item.location_id == INVENTORY_LOCATION_ID;
        match (is_active, is_in_inventory, known.map(|row| &row.part)) {
            (true, true, Some(part @ Part::Offers(_)))
            | (false, true, Some(part @ Part::Activate(_))) => part.clone(),
            (true, true, _) => {
                let app = self.app.clone();
                Part::Offers(cx.new(|cx| OfferPanel::new(app, request(), cx)))
            }
            (false, true, _) => {
                let app = self.app.clone();
                let name = item.name.clone().into();
                Part::Activate(cx.new(|_| TerminalActivate::new(app, request(), name)))
            }
            (true, false, _) => Part::Nothing,
            (false, false, _) => Part::Stored,
        }
    }

    fn active(&self, row: &Row, window: &Window, cx: &App) -> Div {
        let expiry = row.terminal.expires_at.map(|expires_at| {
            let now = host(cx).now_ms();
            let words = expiry_text(expires_at, now, |at| local_date_time(at, cx));
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .mono()
                .text_size(px(11.0))
                .line_height(px(16.0))
                .text_color(colors(cx).muted_foreground)
                .child(live_dot(self.is_lit, cx))
                .child(text(words))
        });
        let offers = match &row.part {
            Part::Offers(offers) => Some(offers.clone()),
            Part::Activate(_) | Part::Stored | Part::Nothing => None,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(head().child(label(&row.item, window, cx)).children(expiry))
            .children(offers)
    }
}

fn head() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
}

fn label(item: &ItemView, window: &Window, cx: &App) -> Div {
    let fit = NameFit::responsive(window);
    let shown = Item {
        name: item.name.clone().into(),
        image_url: item.image_url.clone().map(Into::into),
        rarity: item.rarity_color.clone().map(Into::into),
    };
    let label = ItemLabel {
        custom_name: item.custom_name.clone().map(Into::into),
        ..ItemLabel::new(shown, PICTURE_SIDE, fit)
    };
    label.element(cx)
}

fn sealed(row: &Row, window: &Window, cx: &App) -> Div {
    let way_on: Option<AnyElement> = match &row.part {
        Part::Activate(activate) => Some(activate.clone().into_any_element()),
        Part::Stored => {
            let note = paragraph(IN_STORAGE, None).min_w(px(0.0)).type_xs();
            let note = note.text_color(colors(cx).muted_foreground);
            Some(note.into_any_element())
        }
        Part::Offers(_) | Part::Nothing => None,
    };
    head().child(label(&row.item, window, cx)).children(way_on)
}

/// Rows with a line between them, and `room` above and below it.
fn divided(rows: Vec<Div>, room: f32, cx: &App) -> Div {
    let last = rows.len().saturating_sub(1);
    let border = colors(cx).border;
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        row.when(index > 0, |row| row.pt(px(room)))
            .when(index < last, |row| {
                row.pb(px(room)).border_b_1().border_color(border)
            })
    });
    div().flex().flex_col().children(rows)
}

impl Render for TerminalList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (active, sealed): (Vec<_>, Vec<_>) =
            self.rows.iter().partition(|row| row.terminal.is_active);
        let active = active.into_iter().map(|row| self.active(row, window, cx));
        let active: Vec<_> = active.collect();
        let sealed: Vec<_> = sealed
            .into_iter()
            .map(|row| self::sealed(row, window, cx))
            .collect();
        let section = |heading: &'static str, rows: Vec<Div>, room| {
            (!rows.is_empty()).then(|| panel(heading, divided(rows, room, cx), cx))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .children(section(ACTIVE_HEADING, active, 16.0))
            .children(section(SEALED_HEADING, sealed, 10.0))
    }
}
