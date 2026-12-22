use super::config::ROOT_CLASS;
use crate::components::button::Button;
use crate::dom::controlled_input;
use leptos::prelude::*;
use oi_core::copy;
use oi_core::items::items_page_config::SEARCH_CLASS;

/// A search box, with a button to clear it once it holds text.
#[component]
pub fn ItemSearch(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let filled = Memo::new(move |_| !value.read().is_empty());
    let clear = move |_| on_change.run(String::new());
    view! {
        <div class=ROOT_CLASS>
            <input
                type="search"
                value=value
                prop:value=value
                on:input=controlled_input(value, on_change)
                placeholder=copy::common::SEARCH_PLACEHOLDER
                aria-label=copy::common::SEARCH_PLACEHOLDER
                class=SEARCH_CLASS
            />
            {move || {
                filled
                    .get()
                    .then(|| {
                        view! {
                            <Button small=true on:click=clear>
                                {copy::tradeup::CLEAR}
                            </Button>
                        }
                    })
            }}
        </div>
    }
}
