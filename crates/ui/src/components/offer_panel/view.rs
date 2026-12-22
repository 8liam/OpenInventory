use super::card::offer_card;
use super::config::EARLIER_PICTURE_SIDE;
use crate::components::button::button;
use crate::components::dialog::{Confirmation, confirm_danger_for};
use crate::components::item_thumb::{ItemThumb, ThumbSize};
use crate::components::spaced_text::kicker;
use crate::components::text::{paragraph, text, truncated};
use crate::platform::{LocalFuture, RequestError};
use crate::state::{AppState, Offer, ask_for_offer};
use crate::theme::{TypeScale, colors};
use gpui::{
    App, AsyncApp, Context, Div, Entity, IntoElement, Render, Role, SharedString, Stateful,
    Subscription, Task, WeakEntity, Window, div, prelude::*, px,
};
use oi_core::copy::terminal;
use oi_core::items::types::{TerminalOffer, TerminalOfferResponse};
use oi_core::storage::types::ActivateTerminalRequest;
use oi_core::utils::format::{EMPTY_VALUE, format_money};

/// The offer of one active Terminal and, after a confirmation, the next one.
pub struct OfferPanel {
    app: Entity<AppState>,
    terminal: ActivateTerminalRequest,
    /// The prices the offer was last asked for in. `None` when it has to be asked for again.
    prices: Option<String>,
    response: Option<TerminalOfferResponse>,
    /// The offers that are gone, latest first.
    earlier: Vec<TerminalOffer>,
    error: Option<SharedString>,
    /// Asks for the offer on the table. Replacing it means a late answer changes nothing.
    reading: Option<Task<()>>,
    /// The next offer was confirmed and the answer is not in yet.
    is_moving_on: bool,
    _watch: Subscription,
}

fn message(error: RequestError) -> SharedString {
    error.to_string().into()
}

impl OfferPanel {
    pub fn new(
        app: Entity<AppState>,
        terminal: ActivateTerminalRequest,
        cx: &mut Context<Self>,
    ) -> Self {
        let watch = cx.observe(&app, |this, _, cx| this.follow_prices(cx));
        let mut panel = Self {
            app,
            terminal,
            prices: None,
            response: None,
            earlier: Vec::new(),
            error: None,
            reading: None,
            is_moving_on: false,
            _watch: watch,
        };
        panel.follow_prices(cx);
        panel
    }

    fn ask(
        &self,
        offer: Offer<'_>,
        cx: &App,
    ) -> LocalFuture<Result<TerminalOfferResponse, RequestError>> {
        let prices = self.app.read(cx).settings().price_query();
        ask_for_offer(offer, &self.terminal, &prices, cx)
    }

    /// Asks again when the settings ask for other prices. While the Terminal moves on that waits,
    /// or the answer could be of either offer.
    fn follow_prices(&mut self, cx: &mut Context<Self>) {
        let prices = Some(self.app.read(cx).settings().price_query());
        if self.is_moving_on || self.prices == prices {
            return;
        }
        self.prices = prices;
        self.error = None;
        let answer = self.ask(Offer::Current, cx);
        self.reading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The Terminal may be gone by now.
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(response) => this.show(response),
                    Err(error) => this.error = Some(message(error)),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn current(&self) -> Option<&TerminalOffer> {
        self.response.as_ref()?.offers.first()
    }

    /// Another offer on the table means that the one before is gone.
    fn show(&mut self, response: TerminalOfferResponse) {
        let next = response.offers.first().map(|offer| &offer.id);
        let gone = self
            .current()
            .filter(|offer| Some(&offer.id) != next)
            .cloned();
        self.earlier.splice(0..0, gone);
        self.response = Some(response);
    }

    /// Gives up the offer `shown`, which is the one that was confirmed.
    fn move_on(&mut self, shown: String, cx: &mut Context<Self>) -> Task<Result<(), SharedString>> {
        self.reading = None;
        self.is_moving_on = true;
        cx.spawn(async move |this, cx| {
            let outcome = ask_for_next(&this, &shown, cx).await;
            // The Terminal may be gone by now.
            let _ = this.update(cx, |this, cx| {
                this.is_moving_on = false;
                if outcome.is_err() {
                    // The answer may be all that was lost, so look at what is on the table now.
                    this.prices = None;
                }
                this.follow_prices(cx);
                cx.notify();
            });
            outcome
        })
    }

    fn confirm_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.current().map(|offer| offer.id.clone()) else {
            return;
        };
        let words = Confirmation {
            title: terminal::NEXT_TITLE.into(),
            warning: terminal::NEXT_WARNING.into(),
            effects: terminal::NEXT_EFFECTS.map(Into::into).to_vec(),
            acknowledgement: terminal::NEXT_CHECKBOX.into(),
            confirm: terminal::NEXT_CONFIRM.into(),
            working: terminal::NEXT_WORKING.into(),
            cancel: terminal::CANCEL.into(),
        };
        let this = cx.weak_entity();
        confirm_danger_for(&cx.entity(), words, window, cx, move |_, cx| {
            let shown = shown.clone();
            this.update(cx, |this, cx| this.move_on(shown, cx))
                // Without its Terminal the dialog closes, and there is nothing to ask for.
                .unwrap_or_else(|_| Task::ready(Ok(())))
        });
    }

    fn footer(&self, is_final: bool, cx: &mut Context<Self>) -> Div {
        let colors = colors(cx);
        let way_on = if is_final {
            text(terminal::FINAL_OFFER)
                .rounded_sm()
                .border_1()
                .border_color(colors.border_strong)
                .px(px(6.0))
                .mono()
                .text_size(px(10.0))
                .line_height(px(20.0))
                .text_color(colors.muted_foreground)
                .into_any_element()
        } else {
            button("next-offer", terminal::NEXT_OFFER, false, cx)
                .child(text(terminal::NEXT_OFFER))
                .on_click(cx.listener(|this, _, window, cx| this.confirm_next(window, cx)))
                .into_any_element()
        };
        let note = paragraph(terminal::OFFER_NOTE, None)
            .min_w(px(0.0))
            .type_xs()
            .text_color(colors.muted_foreground);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(note)
            .child(way_on)
    }

    fn earlier(&self, currency: &str, cx: &App) -> Option<Div> {
        let colors = colors(cx);
        let row = |offer: &TerminalOffer| {
            let price = offer.price.map_or_else(
                || EMPTY_VALUE.to_owned(),
                |price| format_money(price, currency),
            );
            let item = div()
                .flex()
                .min_w(px(0.0))
                .items_center()
                .gap(px(8.0))
                .child(ItemThumb {
                    url: offer.image_url.clone().map(Into::into),
                    rarity: offer.rarity_color.clone().map(Into::into),
                    size: ThumbSize::Square(EARLIER_PICTURE_SIDE),
                })
                .child(truncated(offer.name.clone()));
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .border_b_1()
                .border_color(colors.border)
                .py(px(6.0))
                .type_sm()
                .child(item)
                .child(
                    text(price)
                        .flex_none()
                        .type_xs()
                        .mono()
                        .text_color(colors.muted_foreground),
                )
        };
        (!self.earlier.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(kicker(terminal::EARLIER_OFFERS, colors.muted_foreground))
                .children(self.earlier.iter().map(row))
        })
    }
}

/// What the user confirmed was to give up the offer on their screen. So look first: when another
/// one is on the table (the last answer was lost, or CS2 moved on), show that and ask for nothing.
async fn ask_for_next(
    panel: &WeakEntity<OfferPanel>,
    shown: &str,
    cx: &mut AsyncApp,
) -> Result<(), SharedString> {
    let Ok(answer) = panel.update(cx, |panel, cx| panel.ask(Offer::Current, cx)) else {
        return Ok(());
    };
    let now = answer.await.map_err(message)?;
    let answer = panel.update(cx, |panel, cx| {
        let is_the_one = now.offers.first().is_some_and(|offer| offer.id == shown);
        if is_the_one {
            return Some(panel.ask(Offer::Next { seen: shown }, cx));
        }
        panel.show(now);
        None
    });
    let Ok(Some(answer)) = answer else {
        return Ok(());
    };
    let next = answer.await.map_err(message)?;
    // The Terminal may be gone by now.
    let _ = panel.update(cx, |panel, _| panel.show(next));
    Ok(())
}

fn error_line(error: SharedString, cx: &App) -> Stateful<Div> {
    div()
        .id("offer-error")
        .role(Role::Alert)
        .aria_label(error.clone())
        .type_sm()
        .text_color(colors(cx).destructive)
        .child(paragraph(error, None))
}

impl Render for OfferPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = |words: &'static str| {
            paragraph(words, None)
                .type_sm()
                .text_color(colors(cx).muted_foreground)
        };
        let panel = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(self.error.clone().map(|error| error_line(error, cx)));
        let Some(response) = &self.response else {
            let waiting = self.error.is_none().then(|| quiet(terminal::OFFER_LOADING));
            return panel.children(waiting);
        };
        let currency = &response.currency;
        let panel = match response.offers.first() {
            Some(offer) => panel
                .child(offer_card(offer, currency, cx))
                .child(self.footer(response.is_final_offer, cx)),
            None => panel.child(quiet(terminal::OFFER_EMPTY)),
        };
        panel.children(self.earlier(currency, cx))
    }
}
