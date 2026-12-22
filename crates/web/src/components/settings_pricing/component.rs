use crate::components::select::{Select, SelectOption};
use crate::components::settings_row::SettingsRow;
use crate::components::settings_section::SettingsSection;
use crate::stores::{SETTINGS, update_settings};
use leptos::prelude::*;
use oi_core::copy::settings::{marketplaces, pricing as copy};
use oi_core::settings::config::{Currency, Marketplace};
use oi_core::settings::page_config::SELECT_WIDTH;

const fn marketplace_name(marketplace: Marketplace) -> &'static str {
    match marketplace {
        Marketplace::Skinport => marketplaces::SKINPORT,
        Marketplace::Steam => marketplaces::STEAM,
        Marketplace::Buff163 => marketplaces::BUFF163,
        Marketplace::Csfloat => marketplaces::CSFLOAT,
        Marketplace::Csmoney => marketplaces::CSMONEY,
        Marketplace::Youpin => marketplaces::YOUPIN,
        Marketplace::Lisskins => marketplaces::LISSKINS,
    }
}

fn option(id: &str, label: &str) -> SelectOption {
    SelectOption {
        id: id.to_owned(),
        label: label.to_owned(),
        ..SelectOption::default()
    }
}

/// Settings > Pricing: the currency prices are shown in and the marketplace they come from.
#[component]
pub fn SettingsPricing() -> impl IntoView {
    let currency_options: Vec<_> = Currency::ALL
        .iter()
        .map(|currency| {
            let code = currency.as_str();
            option(code, code)
        })
        .collect();
    let marketplace_options: Vec<_> = Marketplace::ALL
        .iter()
        .map(|marketplace| option(marketplace.as_str(), marketplace_name(*marketplace)))
        .collect();
    let set_currency = |id: String| {
        if let Some(currency) = Currency::parse(&id) {
            update_settings(|settings| settings.currency = currency);
        }
    };
    let set_marketplace = |id: String| {
        if let Some(marketplace) = Marketplace::parse(&id) {
            update_settings(|settings| settings.marketplace = marketplace);
        }
    };
    view! {
        <SettingsSection title=copy::TITLE>
            <SettingsRow label=copy::CURRENCY description=copy::CURRENCY_HINT>
                <Select
                    value=Signal::derive(|| SETTINGS.with(|settings| settings.currency.to_string()))
                    aria_label=copy::CURRENCY
                    class=SELECT_WIDTH
                    options=currency_options
                    on_change=set_currency
                />
            </SettingsRow>
            <SettingsRow label=copy::MARKETPLACE description=copy::MARKETPLACE_HINT>
                <Select
                    value=Signal::derive(|| {
                        SETTINGS.with(|settings| settings.marketplace.to_string())
                    })
                    aria_label=copy::MARKETPLACE
                    class=SELECT_WIDTH
                    options=marketplace_options
                    on_change=set_marketplace
                />
            </SettingsRow>
        </SettingsSection>
    }
}
