use super::candidate::Candidate;
use super::config::LIST_CLASS;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::tradeup::page_config::labels::NO_MATCHES;
use oi_core::utils::js_text::js_trim;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Every skin the search leaves, cheapest first. There can be thousands, so a row looks its item
/// up instead of the list handing each its own, and only follows what it shows.
#[component]
pub fn Candidates(
    #[prop(into)] candidates: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] selected_ids: Signal<Arc<HashSet<String>>>,
    /// Every slot is filled.
    full: Memo<bool>,
    /// Whether the trade-up takes StatTrak skins or not, once its first input decided that.
    stat_trak: Memo<Option<bool>>,
    #[prop(into)] currency: Signal<String>,
    on_toggle: Callback<String>,
) -> impl IntoView {
    let by_id = Memo::new(move |_| {
        let candidates = candidates.read();
        let entries = candidates
            .iter()
            .map(|item| (item.id.clone(), Arc::clone(item)));
        entries.collect::<HashMap<_, _>>()
    });
    let visible = Memo::new(move |_| {
        let query = js_trim(&query.read()).to_lowercase();
        let candidates = candidates.read();
        let matching = candidates
            .iter()
            .filter(|item| item.name.to_lowercase().contains(&query));
        matching.cloned().collect::<Vec<_>>()
    });
    let row = move |first: Arc<ListedItem>| {
        let id = StoredValue::new(first.id.clone());
        let item = Memo::new(move |_| {
            // A row whose item is gone keeps the first one until it is removed.
            let now = id.with_value(|id| by_id.read().get(id).cloned());
            now.unwrap_or_else(|| Arc::clone(&first))
        });
        let selected = Memo::new(move |_| id.with_value(|id| selected_ids.read().contains(id)));
        let disabled = Memo::new(move |_| {
            let other_kind = || {
                let kind = stat_trak.get();
                kind.is_some_and(|kind| kind != item.read().is_stat_trak)
            };
            !selected.get() && (full.get() || other_kind())
        });
        view! {
            <Candidate
                item=item
                currency=currency
                selected=selected
                disabled=disabled
                on_toggle=Callback::new(move |()| on_toggle.run(id.get_value()))
            />
        }
    };
    let no_matches = move || {
        let none = visible.read().is_empty();
        none.then(|| view! { <li class="py-4 text-muted-foreground">{NO_MATCHES}</li> })
    };
    view! {
        <ul class=LIST_CLASS>
            {no_matches}
            <For each=move || visible.get() key=|item| item.id.clone() children=row />
        </ul>
    }
}
