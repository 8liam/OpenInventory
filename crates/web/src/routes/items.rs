use crate::router::{QUERY_KEY, use_router};
use leptos::prelude::*;

/// Still to be ported from `src/routes/items.tsx`.
#[component]
pub fn ItemsPage() -> impl IntoView {
    let router = use_router();
    let _linked_query = Memo::new(move |_| {
        router
            .search()
            .with(|search| search.text(QUERY_KEY).unwrap_or_default().to_owned())
    });
}
