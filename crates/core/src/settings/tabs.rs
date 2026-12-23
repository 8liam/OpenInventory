use super::tabs_config::SettingsTab;

/// The `?tab=` search param if it names a category, otherwise `None` (so the default shows).
pub fn parse_settings_tab(value: Option<&str>) -> Option<SettingsTab> {
    value.and_then(SettingsTab::parse)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tabs_config::DEFAULT_SETTINGS_TAB;

    #[test]
    fn known_categories_parse_and_anything_else_is_dropped() {
        assert_eq!(
            parse_settings_tab(Some("pricing")),
            Some(SettingsTab::Pricing)
        );
        assert_eq!(parse_settings_tab(Some("nope")), None);
        assert_eq!(parse_settings_tab(Some("3")), None);
        assert_eq!(parse_settings_tab(None), None);
    }

    #[test]
    fn the_default_is_the_first_category() {
        assert_eq!(SettingsTab::ALL.first(), Some(&DEFAULT_SETTINGS_TAB));
    }
}
