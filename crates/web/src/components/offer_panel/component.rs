use super::card::OfferCard;
use super::config::{
    EARLIER_IMAGE_SIZE, EARLIER_PRICE_CLASS, EARLIER_ROW_CLASS, EARLIER_TITLE_CLASS, FINAL_CLASS,
};
use crate::client::{RequestError, post_for_json};
use crate::components::button::Button;
use crate::components::danger_dialog::DangerDialog;
use crate::components::item_thumb::ItemThumb;
use crate::stores::SETTINGS;
use crate::view::keyed;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::copy::common::EMPTY;
use oi_core::copy::terminal as copy;
use oi_core::items::types::{TerminalOffer, TerminalOfferResponse};
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api::{TERMINAL_NEXT_OFFER, TERMINAL_OFFER};
use oi_core::storage::types::ActivateTerminalRequest;
use oi_core::utils::format::format_money;

/// An offer seen before the current one, numbered in the order they were passed.
type EarlierOffer = (usize, TerminalOffer);

/// What the panel shows below the offer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// No offer is on the table.
    Empty,
    /// There may be another offer after this one.
    MoreToCome,
    Final,
}

/// Browse an active Terminal's offer and, after a confirmation, move on to the next one.
#[component]
pub fn OfferPanel(
    #[prop(into)] terminal_id: Signal<String>,
    /// The account that owns the Terminal; offers are asked of that account only.
    #[prop(into)]
    account_id: Signal<String>,
) -> impl IntoView {
    let price_query = Memo::new(|_| SETTINGS.with(Settings::price_query));
    let response = RwSignal::new(None::<TerminalOfferResponse>);
    let earlier = RwSignal::new(Vec::<EarlierOffer>::new());
    let error = RwSignal::new(None::<String>);
    let confirming = RwSignal::new(false);

    let ask = move |path: &'static str| {
        let path = format!("{path}?{}", price_query.get_untracked());
        // Reading an offer names the Terminal just as activating it does.
        let request = ActivateTerminalRequest {
            account_id: account_id.get_untracked(),
            id: terminal_id.get_untracked(),
        };
        async move {
            let next = post_for_json(&path, &request).await?;
            // The panel may be gone by now.
            response.try_set(Some(next));
            Ok::<(), RequestError>(())
        }
    };

    // The terminal's id changes when an offer is taken, and prices can change; refetch for either.
    let asked = Memo::new(move |_| (terminal_id.get(), price_query.get()));
    Effect::new(move |_| {
        // Read, as tracking alone does not make a memo look at what it depends on.
        drop(asked.read());
        error.set(None);
        let pending = ask(TERMINAL_OFFER);
        spawn_local(async move {
            if let Err(failure) = pending.await {
                error.try_set(Some(failure.to_string()));
            }
        });
    });

    let next_offer = move || {
        let before = response.with_untracked(|response| response.as_ref()?.offers.first().cloned());
        let pending = ask(TERMINAL_NEXT_OFFER);
        async move {
            pending.await?;
            if let Some(before) = before {
                earlier.try_update(|earlier| earlier.insert(0, (earlier.len(), before)));
            }
            Ok(())
        }
    };

    let standing = Memo::new(move |_| {
        let response = response.read();
        let response = response.as_ref()?;
        Some(match response.offers.first() {
            None => Standing::Empty,
            Some(_) if response.is_final_offer => Standing::Final,
            Some(_) => Standing::MoreToCome,
        })
    });
    let alert = move || {
        let message = error.get().filter(|message| !message.is_empty())?;
        Some(view! {
            <p role="alert" class="text-sm text-destructive">
                {message}
            </p>
        })
    };
    let note = move || {
        let text = match standing.get() {
            None if error.read().is_none() => copy::OFFER_LOADING,
            Some(Standing::Empty) => copy::OFFER_EMPTY,
            _ => return None,
        };
        Some(view! { <p class="text-sm text-muted-foreground">{text}</p> })
    };
    let card = move || {
        let response = response.read();
        let response = response.as_ref()?;
        let offer = response.offers.first()?.clone();
        Some(view! { <OfferCard offer=offer currency=response.currency.clone() /> })
    };
    // The button stays the same element from one offer to the next, so it gets focus back when
    // the confirmation closes.
    let footer = move || {
        let action = match standing.get()? {
            Standing::Empty => return None,
            Standing::Final => {
                view! { <span class=FINAL_CLASS>{copy::FINAL_OFFER}</span> }.into_any()
            }
            Standing::MoreToCome => view! {
                <Button on:click=move |_| confirming.set(true)>{copy::NEXT_OFFER}</Button>
            }
            .into_any(),
        };
        Some(view! {
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="text-xs text-muted-foreground">{copy::OFFER_NOTE}</p>
                {action}
            </div>
        })
    };
    let currency = Memo::new(move |_| {
        let response = response.read();
        response
            .as_ref()
            .map(|response| response.currency.clone())
            .unwrap_or_default()
    });
    view! {
        <div class="flex flex-col gap-3">
            {alert} {note} {card} {footer} <EarlierOffers offers=earlier currency=currency />
            <DangerDialog
                open=confirming
                title=copy::NEXT_TITLE
                warning=copy::NEXT_WARNING
                effects=copy::NEXT_EFFECTS.map(str::to_owned).to_vec()
                acknowledgement=copy::NEXT_CHECKBOX
                confirm_label=copy::NEXT_CONFIRM
                working_label=copy::NEXT_WORKING
                cancel_label=copy::CANCEL
                on_confirm=next_offer
                on_close=move |()| confirming.set(false)
            />
        </div>
    }
}

/// The offers passed over since the page opened, latest first.
#[component]
fn EarlierOffers(
    #[prop(into)] offers: Signal<Vec<EarlierOffer>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let any = Memo::new(move |_| !offers.read().is_empty());
    let row = move |row: Signal<EarlierOffer>| {
        let price = move || match row.read().1.price {
            Some(price) => format_money(price, &currency.read()),
            None => EMPTY.to_owned(),
        };
        view! {
            <div class=EARLIER_ROW_CLASS>
                <div class="flex min-w-0 items-center gap-2">
                    <ItemThumb
                        image_url=Signal::derive(move || row.read().1.image_url.clone())
                        rarity_color=Signal::derive(move || row.read().1.rarity_color.clone())
                        size=EARLIER_IMAGE_SIZE
                    />
                    <span class="truncate">{move || row.read().1.name.clone()}</span>
                </div>
                <span class=EARLIER_PRICE_CLASS>{price}</span>
            </div>
        }
    };
    move || {
        any.get().then(|| {
            view! {
                <div class="flex flex-col gap-1.5">
                    <p class=EARLIER_TITLE_CLASS>{copy::EARLIER_OFFERS}</p>
                    {keyed(offers, |_, (number, _)| *number, row)}
                </div>
            }
        })
    }
}
