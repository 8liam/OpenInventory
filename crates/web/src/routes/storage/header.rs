use crate::client::{post_json, use_single_account_id, use_single_account_label};
use crate::components::button::Button;
use crate::components::load_error::LoadError;
use crate::components::page_header::PageHeader;
use crate::dom::{aria, focus};
use crate::icons::{self, Icon};
use crate::stores::SETTINGS;
use leptos::html::{self, Div};
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::copy::storage as copy;
use oi_core::storage::config::storage_api::REFRESH;
use oi_core::storage::page_config::{ICON_SIZE, classes};
use oi_core::storage::types::AccountScoped;

/// The page's title with the organiser's switch and the button that reloads the units, and why
/// the last reload failed.
#[component]
pub fn StorageHeader(
    organising: RwSignal<bool>,
    no_units: Memo<bool>,
    /// The units are being loaded already.
    loading_units: Memo<bool>,
) -> impl IntoView {
    let account_id = use_single_account_id();
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let reloading = Memo::new(move |_| pending.get() || loading_units.get());
    let reload_button = NodeRef::<html::Button>::new();
    let error_box = NodeRef::<Div>::new();

    // The button stays enabled (and focusable) while busy; a second press is ignored instead. The
    // error stays up through a retry, and if its Retry had focus, focus returns to the button.
    let reload = Callback::new(move |()| {
        let Some(account_id) = account_id.get_untracked() else {
            return;
        };
        if reloading.get_untracked() {
            return;
        }
        let query = SETTINGS.with_untracked(|settings| settings.price_query());
        pending.set(true);
        spawn_local(async move {
            let path = format!("{REFRESH}?{query}");
            let outcome = post_json(&path, &AccountScoped { account_id }).await;
            // The page may be gone by now, and its signals with it: hence the `try_` forms.
            if outcome.is_ok() {
                let error_box = error_box.try_get_untracked().flatten();
                let focused = document().active_element();
                let retried = error_box.is_some_and(|error| error.contains(focused.as_deref()));
                let button = reload_button.try_get_untracked().flatten();
                if let Some(button) = button.filter(|_| retried) {
                    focus(&button);
                }
            }
            error.try_set(outcome.err().map(|error| error.to_string()));
            pending.try_set(false);
        });
    });
    let failed = Memo::new(move |_| error.read().is_some());
    let failure = move || {
        failed.get().then(|| {
            view! {
                <div node_ref=error_box class=classes::ERROR_WRAP>
                    <LoadError
                        title=copy::RELOAD_FAILED
                        message=Signal::derive(move || error.get().unwrap_or_default())
                        on_retry=reload
                    />
                </div>
            }
        })
    };
    view! {
        <PageHeader
            title=copy::TITLE
            description=copy::DESCRIPTION
            account=use_single_account_label()
        >
            <Button
                small=true
                attr:aria-pressed=move || aria(organising.get())
                disabled=no_units
                on:click=move |_| organising.update(|on| *on = !*on)
            >
                <Icon icon=&icons::LIST_CHECKS size=ICON_SIZE />
                {move || if organising.get() { copy::CLOSE_ORGANISER } else { copy::ORGANISE }}
            </Button>
            <Button
                node_ref=reload_button
                small=true
                attr:aria-busy=move || aria(reloading.get())
                on:click=move |_| reload.run(())
            >
                <Icon
                    icon=&icons::REFRESH_CW
                    size=ICON_SIZE
                    class=move || if reloading.get() { classes::SPINNING } else { "" }
                />
                {move || if reloading.get() { copy::LOADING_UNITS } else { copy::REFRESH_UNITS }}
            </Button>
        </PageHeader>
        {failure}
    }
}
