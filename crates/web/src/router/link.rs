use super::config::{ACTIVE_CLASS, ACTIVE_STATUS, CURRENT_PAGE};
use super::route::is_active;
use super::{HistoryMode, Route, Search, use_router};
use leptos::ev::MouseEvent;
use leptos::prelude::*;

/// Left button, no modifier: anything else is the browser's to handle, such as a new tab.
fn is_plain_click(event: &MouseEvent) -> bool {
    event.button() == 0
        && !event.default_prevented()
        && !(event.meta_key() || event.alt_key() || event.ctrl_key() || event.shift_key())
}

/// A link to a page of the app. While that page is open it is marked with `data-status="active"`
/// and `aria-current="page"`.
#[component]
pub fn Link(
    to: Route,
    #[prop(optional, into)] search: Signal<Search>,
    /// Marks the link active only on this very page, not on what is under it.
    #[prop(optional)]
    exact: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let router = use_router();
    let active = Memo::new(move |_| {
        is_active(
            to,
            &search.read(),
            &router.pathname().read(),
            &router.search().read(),
            exact,
        )
    });
    let classes = move || match (class.get(), active.get()) {
        (Some(class), true) => Some(format!("{class} {ACTIVE_CLASS}")),
        (None, true) => Some(ACTIVE_CLASS.to_owned()),
        (class, false) => class,
    };
    let on_click = move |event: MouseEvent| {
        if is_plain_click(&event) {
            event.prevent_default();
            router.navigate(to, search.get_untracked(), HistoryMode::Push);
        }
    };
    view! {
        <a
            class=classes
            href=move || format!("{}{}", to.path(), search.read())
            data-status=move || active.get().then_some(ACTIVE_STATUS)
            aria-current=move || active.get().then_some(CURRENT_PAGE)
            on:click=on_click
        >
            {children()}
        </a>
    }
}
