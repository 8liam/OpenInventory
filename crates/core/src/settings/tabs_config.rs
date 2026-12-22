use crate::utils::string_enum;

string_enum! {
    /// The settings page's categories, in the order they are listed (`?tab=`).
    pub enum SettingsTab {
        Appearance = "appearance",
        Items = "items",
        Pricing = "pricing",
        Accounts = "accounts",
        Data = "data",
    }
}

pub const DEFAULT_SETTINGS_TAB: SettingsTab = SettingsTab::Appearance;
