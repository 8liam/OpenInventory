use super::select::{Select, SelectOption};
use super::settings_section::{
    SectionExtras, select_box, settings_row, settings_rows, settings_section,
};
use crate::state::AppState;
use gpui::{App, Div, Entity, Stateful, Window};
use oi_core::copy::settings::{marketplaces, pricing as copy};
use oi_core::settings::config::{Currency, Marketplace};

/// Settings > Pricing: the currency prices are shown in and the market they come from.
pub fn settings_pricing(app: &Entity<AppState>, window: &Window, cx: &App) -> Stateful<Div> {
    let settings = app.read(cx).settings();
    let currencies: Vec<_> = Currency::ALL
        .iter()
        .map(|currency| SelectOption::new(*currency, currency.as_str()))
        .collect();
    let currency = {
        let app = app.clone();
        let choose = move |currency: &Currency, _: &mut Window, cx: &mut App| {
            let currency = *currency;
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.currency = currency, cx);
            });
        };
        let label = copy::CURRENCY;
        Select::new("currency", label, currencies, settings.currency, choose)
    };
    let marketplaces: Vec<_> = Marketplace::ALL
        .iter()
        .map(|marketplace| SelectOption::new(*marketplace, marketplaces::name(*marketplace)))
        .collect();
    let marketplace = {
        let app = app.clone();
        let choose = move |marketplace: &Marketplace, _: &mut Window, cx: &mut App| {
            let marketplace = *marketplace;
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.marketplace = marketplace, cx);
            });
        };
        let (label, chosen) = (copy::MARKETPLACE, settings.marketplace);
        Select::new("marketplace", label, marketplaces, chosen, choose)
    };
    let rows = [
        settings_row(
            copy::CURRENCY,
            copy::CURRENCY_HINT,
            [],
            select_box(currency, window),
            cx,
        ),
        settings_row(
            copy::MARKETPLACE,
            copy::MARKETPLACE_HINT,
            [],
            select_box(marketplace, window),
            cx,
        ),
    ];
    settings_section(
        copy::TITLE,
        SectionExtras::default(),
        settings_rows(rows, cx),
        cx,
    )
}
