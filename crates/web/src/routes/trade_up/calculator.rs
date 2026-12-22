use crate::client::{Remote, RemoteData, RemoteStatus};
use crate::components::empty_state::EmptyState;
use crate::components::load_error::LoadError;
use crate::components::tradeup_inputs::TradeUpInputs;
use crate::components::tradeup_outcomes::TradeUpOutcomes;
use crate::components::tradeup_skeleton::TradeUpSkeleton;
use crate::components::tradeup_summary::TradeUpSummary;
use crate::icons;
use crate::signals::latest;
use leptos::prelude::*;
use oi_core::copy::tradeup as copy;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::tradeup_types::{
    Refusable, TradeUpCandidates, TradeUpCandidatesResponse, TradeUpOdds, TradeUpOddsResponse,
};
use oi_core::items::types::ItemView;
use oi_core::tradeup::page_config::classes::{CALCULATOR, MUTED, NOTE};
use std::collections::HashSet;
use std::sync::Arc;

/// The skins of one rarity to choose from.
pub struct CandidateList {
    pub items: Vec<Arc<ListedItem>>,
    pub input_count: u32,
    pub currency: String,
}

impl CandidateList {
    pub fn new(found: &TradeUpCandidates) -> Self {
        let items = found.candidates.iter().cloned();
        Self {
            items: items.map(ListedItem::new).map(Arc::new).collect(),
            input_count: found.input_count,
            currency: found.currency.clone(),
        }
    }

    /// The cheapest skins that go together: all StatTrak or none, as the cheapest one is.
    fn cheapest(&self) -> Option<Vec<String>> {
        let first = self.items.first()?;
        let alike = self
            .items
            .iter()
            .filter(|item| item.is_stat_trak == first.is_stat_trak);
        let picks = alike.take(self.input_count as usize);
        Some(picks.map(|item| item.id.clone()).collect())
    }
}

/// What the calculator shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Loading,
    Error,
    Refused,
    Inputs,
}

/// Pick inputs, and see what they can turn into.
#[component]
pub fn Calculator(
    candidates: Remote<TradeUpCandidatesResponse>,
    /// The candidates, once they are those of the chosen rarity.
    ready: Memo<Option<Arc<CandidateList>>>,
    /// The ids picked among them, in the order they were picked.
    picks: Memo<Vec<String>>,
    selection: RwSignal<Vec<String>>,
    odds: Remote<TradeUpOddsResponse>,
) -> impl IntoView {
    let shown = Memo::new(move |_| match &*candidates.data().read() {
        RemoteData::Loading => Shown::Loading,
        RemoteData::Error { .. } => Shown::Error,
        RemoteData::Ready(response) => match **response {
            Refusable::Refused { .. } => Shown::Refused,
            Refusable::Ready(_) if ready.read().is_some() => Shown::Inputs,
            Refusable::Ready(_) => Shown::Loading,
        },
    });
    let refusal = Signal::derive(move || refusal(candidates));
    move || match shown.get() {
        Shown::Loading => view! { <TradeUpSkeleton /> }.into_any(),
        Shown::Error => view! {
            <LoadError
                message=candidates.message()
                on_retry=candidates.retry()
                retrying=candidates.retrying()
            />
        }
        .into_any(),
        Shown::Refused => view! {
            <EmptyState icon=&icons::PACKAGE_SEARCH title=copy::CALCULATOR_EMPTY body=refusal />
        }
        .into_any(),
        Shown::Inputs => latest(ready)
            .map(|list| {
                view! {
                    <div class=CALCULATOR>
                        <Inputs list=list picks=picks selection=selection />
                        <Results list=list picks=picks odds=odds />
                    </div>
                }
            })
            .into_any(),
    }
}

/// Why the server would not answer, or nothing.
fn refusal<T: Send + Sync + 'static>(remote: Remote<Refusable<T>>) -> String {
    match &*remote.data().read() {
        RemoteData::Ready(response) => match &**response {
            Refusable::Refused { reason } => reason.clone(),
            Refusable::Ready(_) => String::new(),
        },
        _ => String::new(),
    }
}

#[component]
fn Inputs(
    list: Signal<Arc<CandidateList>>,
    picks: Memo<Vec<String>>,
    selection: RwSignal<Vec<String>>,
) -> impl IntoView {
    let toggle = move |id: String| {
        selection.update(|selection| {
            let picked = selection.len();
            selection.retain(|known| *known != id);
            if selection.len() == picked {
                selection.push(id);
            }
        });
    };
    let auto_fill = move |()| {
        if let Some(cheapest) = list.read_untracked().cheapest() {
            selection.set(cheapest);
        }
    };
    let selected_ids = Memo::new(move |_| {
        let picks = picks.read();
        Arc::new(picks.iter().cloned().collect::<HashSet<_>>())
    });
    view! {
        <TradeUpInputs
            candidates=Signal::derive(move || list.read().items.clone())
            selected_ids=selected_ids
            input_count=Signal::derive(move || list.read().input_count)
            currency=Signal::derive(move || list.read().currency.clone())
            on_toggle=toggle
            on_auto_fill=auto_fill
            on_clear=move |()| selection.set(Vec::new())
        />
    }
}

/// What there is to say about the picks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    NothingPicked,
    /// The first answer is on its way.
    Unknown,
    Error,
    Refused,
    Odds,
}

#[component]
fn Results(
    list: Signal<Arc<CandidateList>>,
    picks: Memo<Vec<String>>,
    odds: Remote<TradeUpOddsResponse>,
) -> impl IntoView {
    let result = Memo::new_with_compare(
        move |_| match &*odds.data().read() {
            RemoteData::Ready(response) => match &**response {
                Refusable::Ready(odds) => Some(Arc::new(odds.clone())),
                Refusable::Refused { .. } => None,
            },
            _ => None,
        },
        |_, _| true,
    );
    let verdict = Memo::new(move |_| {
        if picks.read().is_empty() {
            return Verdict::NothingPicked;
        }
        match odds.status().get() {
            RemoteStatus::Loading => Verdict::Unknown,
            RemoteStatus::Error => Verdict::Error,
            RemoteStatus::Ready if result.read().is_some() => Verdict::Odds,
            RemoteStatus::Ready => Verdict::Refused,
        }
    });
    let picked = Memo::new(move |_| {
        let list = list.read();
        let picks: HashSet<String> = picks.get().into_iter().collect();
        let picked = list.items.iter().filter(|item| picks.contains(&item.id));
        picked.map(|item| ItemView::clone(item)).collect::<Vec<_>>()
    });
    move || match verdict.get() {
        Verdict::NothingPicked => view! { <p class=MUTED>{copy::PICK_PROMPT}</p> }.into_any(),
        Verdict::Unknown => ().into_any(),
        Verdict::Error => view! {
            <LoadError message=odds.message() on_retry=odds.retry() retrying=odds.retrying() />
        }
        .into_any(),
        Verdict::Refused => view! { <p class=MUTED>{move || refusal(odds)}</p> }.into_any(),
        Verdict::Odds => latest(result)
            .map(|result| view! { <Odds result=result inputs=picked /> })
            .into_any(),
    }
}

/// The odds of the picks so far.
#[component]
fn Odds(
    result: Signal<Arc<TradeUpOdds>>,
    #[prop(into)] inputs: Signal<Vec<ItemView>>,
) -> impl IntoView {
    let missing = move || {
        let result = result.read();
        let missing = result.input_count.checked_sub(result.selected);
        missing.filter(|missing| *missing > 0).map(|missing| {
            view! { <p class=NOTE>{copy::select_more(missing as usize)}</p> }
        })
    };
    view! {
        <TradeUpSummary
            result=Signal::derive(move || TradeUpOdds::clone(&result.read()))
            inputs=inputs
        />
        {missing}
        <TradeUpOutcomes
            outcomes=Signal::derive(move || result.read().outcomes.clone())
            input_cost=Signal::derive(move || result.read().input_cost)
            currency=Signal::derive(move || result.read().currency.clone())
        />
        <p class=NOTE>{copy::FORMULA_NOTE}</p>
    }
}
