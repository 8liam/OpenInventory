//! What the query string of a request asks for.

use std::fmt;

use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::accounts::types::is_steam_id;
use oi_core::cases::config::DEFAULT_OPENING_KIND;
use oi_core::cases::types::OpeningKind;
use oi_core::items::tradeup_types::TradeUpStatTrakFilter;
use oi_core::settings::config::{
    DEFAULT_CURRENCY, DEFAULT_MARKETPLACE, LEGACY_HISTORY_MARKETPLACE, Marketplace,
};
use oi_core::tradeup::config::finder::DEFAULT_STAT_TRAK_FILTER;
use url::Url;

use super::config::{SCOPE_SEPARATOR, message};
use super::failure::ApiFailure;
use crate::config::is_currency_code;

/// The first value of a parameter, decoded.
pub(super) fn parameter(url: &Url, name: &str) -> Option<String> {
    let mut pairs = url.query_pairs();
    let (_, value) = pairs.find(|(key, _)| key == name)?;
    Some(value.into_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Accounts {
    One(String),
    All,
}

impl Accounts {
    /// `?account=<steamId>`, or `all` for the read-only views that can combine accounts.
    pub(super) fn read(url: &Url) -> Result<Self, ApiFailure> {
        let value = parameter(url, "account");
        if value.as_deref() == Some(ALL_ACCOUNTS) {
            return Ok(Self::All);
        }
        one_account(value).map(Self::One)
    }
}

fn one_account(value: Option<String>) -> Result<String, ApiFailure> {
    value
        .filter(|id| is_steam_id(id))
        .ok_or_else(|| ApiFailure::bad_request(message::CHOOSE_ACCOUNT))
}

/// The account of a view that shows one at a time.
pub(super) fn account(url: &Url) -> Result<String, ApiFailure> {
    one_account(parameter(url, "account"))
}

/// The currency and marketplace items are priced in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PriceScope {
    pub currency: String,
    pub marketplace: Marketplace,
}

impl Default for PriceScope {
    fn default() -> Self {
        Self {
            currency: DEFAULT_CURRENCY.as_str().to_owned(),
            marketplace: DEFAULT_MARKETPLACE,
        }
    }
}

/// The scope's id, `USD:buff163`.
impl fmt::Display for PriceScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{SCOPE_SEPARATOR}{}", self.currency, self.marketplace)
    }
}

impl PriceScope {
    pub(super) fn read(url: &Url) -> Result<Self, ApiFailure> {
        let mut scope = Self::default();
        if let Some(currency) = parameter(url, "currency") {
            if !is_currency_code(&currency) {
                return Err(ApiFailure::bad_request(message::INVALID_CURRENCY));
            }
            scope.currency = currency;
        }
        if let Some(marketplace) = parameter(url, "marketplace") {
            scope.marketplace = Marketplace::parse(&marketplace)
                .ok_or_else(|| ApiFailure::bad_request(message::INVALID_MARKETPLACE))?;
        }
        Ok(scope)
    }

    /// The scope with this id. The currency is not checked.
    pub(super) fn parse(id: &str) -> Option<Self> {
        let mut parts = id.split(SCOPE_SEPARATOR);
        Some(Self {
            currency: parts.next()?.to_owned(),
            marketplace: Marketplace::parse(parts.next()?)?,
        })
    }

    /// History rows are keyed by this; the legacy marketplace keeps its pre-marketplace rows.
    pub(super) fn history_key(&self) -> String {
        let _ = LEGACY_HISTORY_MARKETPLACE;
        if self.marketplace == DEFAULT_MARKETPLACE {
            self.currency.clone()
        } else {
            self.to_string()
        }
    }
}

pub(super) fn opening_kind(url: &Url) -> Result<OpeningKind, ApiFailure> {
    parameter(url, "kind").map_or(Ok(DEFAULT_OPENING_KIND), |kind| {
        OpeningKind::parse(&kind).ok_or_else(|| ApiFailure::bad_request(message::INVALID_KIND))
    })
}

pub(super) fn stat_trak_filter(url: &Url) -> Result<TradeUpStatTrakFilter, ApiFailure> {
    parameter(url, "statTrak").map_or(Ok(DEFAULT_STAT_TRAK_FILTER), |filter| {
        TradeUpStatTrakFilter::parse(&filter)
            .ok_or_else(|| ApiFailure::bad_request(message::INVALID_STAT_TRAK))
    })
}
