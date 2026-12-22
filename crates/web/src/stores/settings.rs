use super::theme::{apply_theme, on_system_scheme_change};
use super::{Persisted, Store, VIEW_MODE};
use oi_core::items::view_mode::DEFAULT_VIEW_MODE;
use oi_core::settings::config::{FloatThresholdId, SETTINGS_STORAGE_KEY};
use oi_core::settings::parse::parse_stored_settings;
use oi_core::settings::types::Settings;

/// Every local preference. Change it with `update_settings`, which applies the theme too.
pub static SETTINGS: Store<Settings> = Store::new();

impl Persisted for Settings {
    const KEY: &'static str = SETTINGS_STORAGE_KEY;

    fn parse(stored: Option<&str>) -> Self {
        parse_stored_settings(stored)
    }

    fn to_stored(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
}

/// Changes some settings: `update_settings(|settings| settings.currency = currency)`.
pub fn update_settings(change: impl FnOnce(&mut Settings)) {
    let mut settings = SETTINGS.get_untracked();
    change(&mut settings);
    SETTINGS.set(settings);
    apply_theme(settings.color_scheme, settings.palette);
}

/// How near the end of its skin's range a float counts as notable. Highlights are worked out when
/// they are drawn; the setting is on a page without items, so nothing has to follow it live.
pub fn float_threshold() -> FloatThresholdId {
    SETTINGS.with_untracked(|settings| settings.float_threshold)
}

pub fn reset_settings() {
    update_settings(|settings| *settings = Settings::default());
    VIEW_MODE.set(DEFAULT_VIEW_MODE);
}

/// Applies the stored theme and keeps it current when the OS scheme changes. Call once, before
/// the app is mounted.
pub fn init_theme() {
    let apply = || {
        let settings = SETTINGS.get_untracked();
        apply_theme(settings.color_scheme, settings.palette);
    };
    apply();
    on_system_scheme_change(apply);
}
