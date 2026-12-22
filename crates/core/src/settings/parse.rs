use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::config::{DEFAULT_FLOAT_THRESHOLD, DEFAULT_MARKETPLACE, LEGACY_THEME_KEY};
use super::types::Settings;
use crate::items::item_sort_config::DEFAULT_ITEM_SORT;

const COLOR_SCHEME_KEY: &str = "colorScheme";

/// Parses the persisted JSON, migrating old shapes; anything unusable falls back to defaults.
pub fn parse_stored_settings(raw: Option<&str>) -> Settings {
    raw.and_then(|raw| serde_json::from_str(raw).ok())
        .and_then(|stored| read_settings(&stored))
        .unwrap_or_default()
}

/// `None` when the currency or marketplace is unusable, which discards every setting.
fn read_settings(stored: &Map<String, Value>) -> Option<Settings> {
    // Settings saved before the split carried the colour scheme as `theme`.
    let color_scheme = stored
        .get(COLOR_SCHEME_KEY)
        .or_else(|| stored.get(LEGACY_THEME_KEY));
    Some(Settings {
        currency: read(stored.get("currency"))?,
        marketplace: match stored.get("marketplace") {
            None => DEFAULT_MARKETPLACE,
            present => read(present)?,
        },
        color_scheme: read(color_scheme).unwrap_or_default(),
        palette: read(stored.get("palette")).unwrap_or_default(),
        default_sort: read(stored.get("defaultSort")).unwrap_or(DEFAULT_ITEM_SORT),
        float_threshold: read(stored.get("floatThreshold")).unwrap_or(DEFAULT_FLOAT_THRESHOLD),
    })
}

/// A stored value, or `None` when it is missing or no longer valid.
fn read<T: DeserializeOwned>(value: Option<&Value>) -> Option<T> {
    serde_json::from_value(value?.clone()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::item_sort_config::ItemSortId;
    use crate::settings::config::{Currency, FloatThresholdId, Marketplace};
    use crate::theme::{ColorScheme, PaletteId};

    #[test]
    fn old_theme_settings_migrate_to_color_scheme_with_the_default_palette() {
        let raw = r#"{"currency":"EUR","marketplace":"steam","theme":"dark"}"#;
        assert_eq!(
            parse_stored_settings(Some(raw)),
            Settings {
                currency: Currency::Eur,
                marketplace: Marketplace::Steam,
                color_scheme: ColorScheme::Dark,
                palette: PaletteId::Default,
                default_sort: ItemSortId::PriceDesc,
                float_threshold: FloatThresholdId::Three,
            }
        );
    }

    #[test]
    fn new_settings_round_trip() {
        let raw = r#"{"currency":"GBP","marketplace":"skinport","colorScheme":"light","palette":"nord","defaultSort":"float-asc","floatThreshold":"off"}"#;
        let settings = parse_stored_settings(Some(raw));
        assert_eq!(settings.palette, PaletteId::Nord);
        assert_eq!(serde_json::to_string(&settings).unwrap(), raw);
        assert_eq!(settings.price_query(), "currency=GBP&marketplace=skinport");
    }

    #[test]
    fn missing_fields_default_and_unknown_values_fall_back_without_dropping_the_rest() {
        let raw =
            r#"{"currency":"GBP","palette":"nope","defaultSort":"random","floatThreshold":"50"}"#;
        assert_eq!(
            parse_stored_settings(Some(raw)),
            Settings {
                currency: Currency::Gbp,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn an_existing_color_scheme_wins_over_a_stray_theme() {
        let raw = r#"{"currency":"USD","theme":"dark","colorScheme":"light"}"#;
        assert_eq!(
            parse_stored_settings(Some(raw)).color_scheme,
            ColorScheme::Light
        );
    }

    #[test]
    fn garbage_falls_back_to_defaults() {
        assert_eq!(parse_stored_settings(None), Settings::default());
        assert_eq!(parse_stored_settings(Some("{nope")), Settings::default());
    }
}
