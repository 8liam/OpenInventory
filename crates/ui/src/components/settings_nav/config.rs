use crate::assets::icons;
use gpui::{Pixels, px};
use oi_core::copy::settings::tabs;
use oi_core::settings::tabs_config::SettingsTab;

pub const RAIL_WIDTH: Pixels = px(176.0);
pub const ICON_SIZE: f32 = 15.0;
/// How far the row of tabs reaches beyond the content, so that it scrolls from edge to edge.
pub const OVERHANG: Pixels = px(4.0);

pub const fn label_of(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => tabs::APPEARANCE,
        SettingsTab::Items => tabs::ITEMS,
        SettingsTab::Pricing => tabs::PRICING,
        SettingsTab::Accounts => tabs::ACCOUNTS,
        SettingsTab::Data => tabs::DATA,
    }
}

pub const fn icon_of(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => icons::APPEARANCE,
        SettingsTab::Items => icons::PACKAGE_BOLD,
        SettingsTab::Pricing => icons::MONEY,
        SettingsTab::Accounts => icons::USERS,
        SettingsTab::Data => icons::DATABASE,
    }
}
