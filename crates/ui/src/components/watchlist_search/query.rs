use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api;
use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::SEARCH_MIN_LENGTH;
use url::form_urlencoded;

/// Where to ask for the items `query` names; `None` while it is too short to ask.
pub fn search_path(query: &str, settings: &Settings) -> Option<String> {
    let query = js_trim(query);
    if query.encode_utf16().count() < SEARCH_MIN_LENGTH {
        return None;
    }
    let query: String = form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let prices = settings.price_query();
    Some(format!(
        "{}?q={query}&{prices}",
        storage_api::WATCHLIST_SEARCH
    ))
}

#[cfg(test)]
mod tests {
    use super::search_path;
    use oi_core::settings::config::{Currency, Marketplace};
    use oi_core::settings::types::Settings;

    #[test]
    fn a_query_is_trimmed_and_encoded_like_a_form() {
        let settings = Settings {
            currency: Currency::Eur,
            marketplace: Marketplace::Steam,
            ..Settings::default()
        };
        assert_eq!(
            search_path("redline & more ", &settings).as_deref(),
            Some("/api/watchlist/search?q=redline+%26+more&currency=EUR&marketplace=steam")
        );
    }

    #[test]
    fn spaces_do_not_make_a_query_long_enough() {
        let settings = Settings::default();
        assert_eq!(search_path("", &settings), None);
        assert_eq!(search_path(" a ", &settings), None);
        assert!(search_path("ak", &settings).is_some());
        // As in the browser, an emoji is two units long.
        assert!(search_path("\u{1f52a}", &settings).is_some());
    }
}
