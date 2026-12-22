use oi_core::settings::config::Marketplace;
use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::{MARKET_HASH_NAME_MAX_LENGTH, SEARCH_MAX_LENGTH};
use serde_json::Value;

use super::search::js_length;
use crate::config::{is_control_character, is_currency_code};

/// The messages reach the user. The first three are bad requests; the HTTP layer raises the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WatchlistError {
    #[error("Invalid watchlist request")]
    InvalidRequest,
    #[error("Invalid market hash name")]
    InvalidName,
    #[error("Search query is too long")]
    QueryTooLong,
    #[error("That item isn't in the catalog")]
    UnknownItem,
    #[error("The watchlist is full")]
    Full,
}

/// A `WatchlistAddRequest` with its marketplace narrowed to a known one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchlistAdd {
    pub market_hash_name: String,
    pub currency: String,
    pub marketplace: Marketplace,
}

fn market_hash_name(body: &Value) -> Option<&str> {
    let name = body.get("marketHashName")?.as_str()?;
    let is_valid = !name.is_empty()
        && js_length(name) <= MARKET_HASH_NAME_MAX_LENGTH
        && !name.contains(is_control_character)
        && js_trim(name) == name;
    is_valid.then_some(name)
}

fn read_add_request(body: &Value) -> Option<WatchlistAdd> {
    let currency = body.get("currency")?.as_str()?;
    if !is_currency_code(currency) {
        return None;
    }
    Some(WatchlistAdd {
        market_hash_name: market_hash_name(body)?.to_owned(),
        currency: currency.to_owned(),
        marketplace: Marketplace::parse(body.get("marketplace")?.as_str()?)?,
    })
}

pub fn parse_add_request(body: &Value) -> Result<WatchlistAdd, WatchlistError> {
    read_add_request(body).ok_or(WatchlistError::InvalidRequest)
}

/// The market hash name to remove.
pub fn parse_remove_request(body: &Value) -> Result<&str, WatchlistError> {
    market_hash_name(body).ok_or(WatchlistError::InvalidName)
}

/// The `q=` search parameter, trimmed. Missing means empty; too short is fine (no results), too
/// long is not.
pub fn parse_query(raw: Option<&str>) -> Result<&str, WatchlistError> {
    let query = js_trim(raw.unwrap_or_default());
    if js_length(query) > SEARCH_MAX_LENGTH {
        return Err(WatchlistError::QueryTooLong);
    }
    Ok(query)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const NAME: &str = "AK-47 | Redline (Field-Tested)";

    fn add(name: &str, currency: &str, marketplace: &str) -> Value {
        json!({"marketHashName": name, "currency": currency, "marketplace": marketplace})
    }

    #[test]
    fn a_valid_add_request_reads_to_its_fields() {
        assert_eq!(
            parse_add_request(&add(NAME, "USD", "steam")),
            Ok(WatchlistAdd {
                market_hash_name: NAME.to_owned(),
                currency: "USD".to_owned(),
                marketplace: Marketplace::Steam,
            })
        );
        // Limits count UTF-16 units, as `String.length` does.
        assert!(parse_add_request(&add(&"😀".repeat(100), "USD", "steam")).is_ok());
        assert!(parse_add_request(&add(&"😀".repeat(101), "USD", "steam")).is_err());
    }

    #[test]
    fn bad_names_currencies_and_marketplaces_are_refused() {
        for body in [
            Value::Null,
            json!("AK"),
            json!({}),
            json!({"marketHashName": 7, "currency": "USD", "marketplace": "steam"}),
            add("", "USD", "steam"),
            add(&"a".repeat(201), "USD", "steam"),
            add(&format!("{NAME}\n"), "USD", "steam"),
            add("AK\u{0}", "USD", "steam"),
            add(&format!(" {NAME}"), "USD", "steam"),
            add(NAME, "usd", "steam"),
            add(NAME, "DOLLARS", "steam"),
            add(NAME, "USD", "ebay"),
        ] {
            assert_eq!(
                parse_add_request(&body),
                Err(WatchlistError::InvalidRequest),
                "{body}"
            );
        }
    }

    #[test]
    fn remove_takes_a_name_only() {
        let name = |name: &str| json!({ "marketHashName": name });
        assert_eq!(parse_remove_request(&name(NAME)), Ok(NAME));
        for body in [name("a\u{7f}"), json!({})] {
            assert_eq!(
                parse_remove_request(&body),
                Err(WatchlistError::InvalidName)
            );
        }
    }

    #[test]
    fn a_query_is_trimmed_and_may_be_short_but_not_too_long() {
        assert_eq!(parse_query(Some("  ak  ")), Ok("ak"));
        assert_eq!(parse_query(None), Ok(""));
        assert_eq!(parse_query(Some(&"a".repeat(100))).map(str::len), Ok(100));
        assert_eq!(
            parse_query(Some(&"a".repeat(101))),
            Err(WatchlistError::QueryTooLong)
        );
    }
}
