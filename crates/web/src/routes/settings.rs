use crate::components::accounts_panel::AccountsPanel;
use crate::components::page_header::PageHeader;
use crate::components::settings_appearance::SettingsAppearance;
use crate::components::settings_data::SettingsData;
use crate::components::settings_items::SettingsItems;
use crate::components::settings_nav::{SettingsNav, SettingsNavItem};
use crate::components::settings_pricing::SettingsPricing;
use crate::icons::{self, IconRef};
use crate::router::{HistoryMode, Route, Search, TAB_KEY, use_router};
use leptos::prelude::*;
use oi_core::copy::settings::{DESCRIPTION, NAV_LABEL, TITLE, tabs};
use oi_core::settings::page_config::{CONTENT_CLASS, LAYOUT_CLASS, SCROLL_CLASS};
use oi_core::settings::tabs::parse_settings_tab;
use oi_core::settings::tabs_config::{DEFAULT_SETTINGS_TAB, SettingsTab};

const fn tab_item(tab: SettingsTab) -> SettingsNavItem<SettingsTab> {
    let (label, icon): (_, IconRef) = match tab {
        SettingsTab::Appearance => (tabs::APPEARANCE, &icons::PALETTE),
        SettingsTab::Items => (tabs::ITEMS, &icons::PACKAGE),
        SettingsTab::Pricing => (tabs::PRICING, &icons::BANKNOTE),
        SettingsTab::Accounts => (tabs::ACCOUNTS, &icons::USERS),
        SettingsTab::Data => (tabs::DATA, &icons::DATABASE),
    };
    SettingsNavItem {
        id: tab,
        label,
        icon,
    }
}

/// The settings page. `?tab=` picks the category so a section can be linked to; anything else
/// shows the first.
#[component]
pub fn SettingsPage() -> impl IntoView {
    let router = use_router();
    let tab = Memo::new(move |_| {
        let search = router.search().read();
        parse_settings_tab(search.text(TAB_KEY)).unwrap_or(DEFAULT_SETTINGS_TAB)
    });
    let open_tab = move |tab: SettingsTab| {
        let search = Search::default().with(TAB_KEY, tab.as_str());
        router.navigate(Route::Settings, search, HistoryMode::Replace);
    };
    let content = move || match tab.get() {
        SettingsTab::Appearance => view! { <SettingsAppearance /> }.into_any(),
        SettingsTab::Items => view! { <SettingsItems /> }.into_any(),
        SettingsTab::Pricing => view! { <SettingsPricing /> }.into_any(),
        SettingsTab::Accounts => view! { <AccountsPanel /> }.into_any(),
        SettingsTab::Data => view! { <SettingsData /> }.into_any(),
    };
    view! {
        <PageHeader title=TITLE description=DESCRIPTION />
        <div class=SCROLL_CLASS>
            <div class=LAYOUT_CLASS>
                <SettingsNav
                    aria_label=NAV_LABEL
                    value=tab
                    items=SettingsTab::ALL.iter().copied().map(tab_item).collect()
                    on_change=open_tab
                />
                <div class=CONTENT_CLASS>{content}</div>
            </div>
        </div>
    }
}
