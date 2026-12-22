use super::config::ADD_ICON_SIZE;
use crate::client::use_app_snapshot;
use crate::components::account_row::AccountRow;
use crate::components::button::Button;
use crate::components::settings_section::SettingsSection;
use crate::dom::{Guard, next_frame, restore_lost_focus};
use crate::icons::{self, Icon};
use crate::stores::open_add_account;
use crate::view::{Slot, keyed};
use leptos::html;
use leptos::prelude::*;
use oi_core::copy::accounts::{ADD, SETTINGS_BODY, SETTINGS_TITLE};
use oi_core::settings::page_config::ACCOUNTS_LIST_CLASS;

/// Settings: every tracked account with its label and a way to remove it, plus adding another.
#[component]
pub fn AccountsPanel() -> impl IntoView {
    let snapshot = use_app_snapshot();
    let accounts = Memo::new(move |_| snapshot.read().accounts.clone());
    let add_button = NodeRef::<html::Button>::new();
    // The removed account's row (and its dialog, which held focus) goes when both the POST has
    // finished and the snapshot without it has arrived, in either order; only then move focus.
    let removed_id = RwSignal::new(None::<String>);
    let removed_row_gone = Memo::new(move |_| {
        let removed_id = removed_id.read();
        let accounts = accounts.read();
        let mut ids = accounts.iter().map(|own| &own.account.steam_id);
        removed_id
            .as_ref()
            .is_some_and(|removed| ids.all(|id| id != removed))
    });
    Effect::new(move |_| {
        if !removed_row_gone.get() {
            return;
        }
        // The removed row may disappear before the dialog's close event restores focus.
        // Wait until that close has finished so the browser cannot move focus back to <body>.
        next_frame(move || {
            let add_button = add_button.try_get_untracked().flatten();
            restore_lost_focus(add_button.as_deref().map(AsRef::as_ref), None);
        })
        .until_cleanup();
    });
    let on_removed = Callback::new(move |id| removed_id.set(Some(id)));
    let add = Slot::new(move || {
        view! {
            <Button small=true node_ref=add_button on:click=|_| open_add_account()>
                <Icon icon=&icons::PLUS size=ADD_ICON_SIZE />
                {ADD}
            </Button>
        }
    });
    view! {
        <SettingsSection title=SETTINGS_TITLE description=SETTINGS_BODY action=add>
            <ul class=ACCOUNTS_LIST_CLASS>
                {keyed(
                    accounts.into(),
                    |_, account| account.account.steam_id.clone(),
                    move |account| view! { <AccountRow account=account on_removed=on_removed /> },
                )}
            </ul>
        </SettingsSection>
    }
}
