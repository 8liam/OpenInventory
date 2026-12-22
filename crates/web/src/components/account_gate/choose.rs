use super::config::{
    CARD_BODY_CLASS, CARD_CLASS, CARD_TITLE_CLASS, CHOICE_CLASS, CHOICE_NAME_CLASS, CHOICES_CLASS,
};
use crate::client::use_app_snapshot;
use crate::components::account_status_dot::AccountStatusDot;
use crate::components::button::Button;
use crate::components::page_header::restore_focus_to_heading;
use crate::dom::{Guard, next_frame, use_id};
use crate::stores::select_account;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{CHOOSE_ONE_TITLE, choose_one_body};
use oi_core::storage::types::AccountState;

/// Asks which account a one-account page is for.
#[component]
pub fn ChooseAccount(pathname: Signal<String>) -> impl IntoView {
    let snapshot = use_app_snapshot();
    let accounts = Signal::derive(move || snapshot.read().accounts.clone());
    let title_id = use_id();
    view! {
        <section class=CARD_CLASS aria-labelledby=title_id>
            <h2 id=title_id class=CARD_TITLE_CLASS>
                {CHOOSE_ONE_TITLE}
            </h2>
            <p class=CARD_BODY_CLASS>{move || choose_one_body(&pathname.read())}</p>
            <div class=CHOICES_CLASS>
                {keyed(
                    accounts,
                    |_, account| account.account.steam_id.clone(),
                    |account| view! { <Choice account=account /> },
                )}
            </div>
        </section>
    }
}

#[component]
fn Choice(account: Signal<AccountState>) -> impl IntoView {
    let choose = move |_| {
        select_account(&account.read_untracked().account.steam_id);
        // The account choice disappears when the scoped page mounts.
        next_frame(|| restore_focus_to_heading(None)).forever();
    };
    let status = Signal::derive(move || account.read().snapshot.auth.status());
    view! {
        <Button class=CHOICE_CLASS on:click=choose>
            <AccountStatusDot status=status />
            <span class=CHOICE_NAME_CLASS>
                {move || account_name(&account.read()).to_owned()}
            </span>
        </Button>
    }
}
