use crate::client::use_refresh_accounts;
use crate::components::button::{Button, ButtonVariant};
use crate::components::danger_dialog::DangerDialog;
use crate::components::settings_row::SettingsRow;
use crate::components::settings_section::SettingsSection;
use crate::icons::{self, Icon};
use crate::stores::reset_settings;
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::copy::common::REFRESHING;
use oi_core::copy::refresh;
use oi_core::copy::settings::data as copy;
use oi_core::settings::page_config::{
    ERROR_CLASS, REFRESH_ICON_SIZE, SCOPE_CLASS, SKIPPED_CLASS, SPINNING_CLASS,
};

/// Settings > Data: refresh cached data and reset local preferences.
#[component]
pub fn SettingsData() -> impl IntoView {
    let accounts = use_refresh_accounts();
    let busy = accounts.busy;
    let confirming_reset = RwSignal::new(false);
    let detail = Slot::new(move || {
        let skipped = move || {
            let count = Some(accounts.skipped.get()).filter(|count| *count > 0);
            count.map(|count| view! { <p class=SKIPPED_CLASS>{refresh::skipped(count)}</p> })
        };
        let error = move || {
            let message = accounts.error.get().filter(|message| !message.is_empty());
            message.map(|message| {
                view! {
                    <p role="alert" class=ERROR_CLASS>
                        {message}
                    </p>
                }
            })
        };
        view! {
            <p class=SCOPE_CLASS>{move || refresh::scope(&accounts.scope_label.read())}</p>
            {skipped}
            {error}
        }
    });
    let spin = Signal::derive(move || {
        let class = if busy.get() { SPINNING_CLASS } else { "" };
        class.to_owned()
    });
    view! {
        <SettingsSection title=copy::TITLE>
            <SettingsRow label=copy::REFRESH_TITLE description=copy::REFRESH_BODY detail=detail>
                <Button
                    disabled=Signal::derive(move || busy.get() || !accounts.can_refresh.get())
                    on:click=move |_| accounts.refresh.run(())
                >
                    <Icon icon=&icons::REFRESH_CW size=REFRESH_ICON_SIZE class=spin />
                    {move || if busy.get() { REFRESHING } else { copy::REFRESH_DATA }}
                </Button>
            </SettingsRow>
        </SettingsSection>
        <SettingsSection title=copy::RESET_TITLE>
            <SettingsRow label=copy::RESET description=copy::RESET_BODY>
                <Button
                    variant=ButtonVariant::DestructiveOutline
                    on:click=move |_| confirming_reset.set(true)
                >
                    {copy::RESET_BUTTON}
                </Button>
            </SettingsRow>
        </SettingsSection>
        <DangerDialog
            open=confirming_reset
            title=copy::RESET_DIALOG_TITLE
            warning=copy::RESET_WARNING
            effects=copy::RESET_EFFECTS.map(str::to_owned).to_vec()
            acknowledgement=copy::RESET_CHECKBOX
            confirm_label=copy::RESET_CONFIRM
            working_label=copy::RESET_WORKING
            cancel_label=copy::RESET_CANCEL
            on_confirm=|| {
                reset_settings();
                std::future::ready(Ok(()))
            }
            on_close=move |()| confirming_reset.set(false)
        />
    }
}
