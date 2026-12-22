use oi_core::copy::settings::marketplaces;
use oi_core::copy::watchlist::{CHANGE_NO_PRICE, CHANGE_UNKNOWN, change_other_scope};
use oi_core::settings::config::Marketplace;
use oi_core::watchlist::types::WatchlistEntry;

/// Price movement since an entry was added, or why it can't be shown.
#[derive(Clone, Debug, PartialEq)]
pub enum WatchlistChange {
    Known { amount: f64, ratio: Option<f64> },
    Unknown { reason: String },
}

impl WatchlistChange {
    pub fn amount(&self) -> Option<f64> {
        match self {
            Self::Known { amount, .. } => Some(*amount),
            Self::Unknown { .. } => None,
        }
    }
}

/// The entry's price change since it was added. Only prices taken in the same currency and
/// marketplace compare; anything else would be a conversion or a different market, not a change.
pub fn watchlist_change(
    entry: &WatchlistEntry,
    currency: &str,
    marketplace: &str,
) -> WatchlistChange {
    let unknown = |reason: &str| WatchlistChange::Unknown {
        reason: reason.to_owned(),
    };
    let Some(added) = &entry.added_price else {
        return unknown(CHANGE_UNKNOWN);
    };
    let Some(price) = entry.item.price else {
        return unknown(CHANGE_NO_PRICE);
    };
    if added.currency != currency || added.marketplace != marketplace {
        let marketplace = marketplace_label(&added.marketplace);
        return unknown(&change_other_scope(&added.currency, marketplace));
    }
    let amount = price - added.price;
    WatchlistChange::Known {
        amount,
        ratio: (added.price != 0.0).then(|| amount / added.price),
    }
}

/// A marketplace's display name; an id this build doesn't know shows as sent.
fn marketplace_label(id: &str) -> &str {
    match Marketplace::parse(id) {
        Some(marketplace) => marketplaces::name(marketplace),
        None => id,
    }
}

#[cfg(test)]
mod tests {
    use super::{WatchlistChange, watchlist_change};
    use oi_core::watchlist::types::{WatchlistAddedPrice, WatchlistCatalogItem, WatchlistEntry};

    fn added(price: f64, marketplace: &str) -> Option<WatchlistAddedPrice> {
        Some(WatchlistAddedPrice {
            price,
            currency: "USD".to_owned(),
            marketplace: marketplace.to_owned(),
        })
    }

    fn entry(price: Option<f64>, added_price: Option<WatchlistAddedPrice>) -> WatchlistEntry {
        WatchlistEntry {
            item: WatchlistCatalogItem {
                market_hash_name: "AK-47 | Redline (Field-Tested)".to_owned(),
                image_url: None,
                rarity_color: None,
                price,
            },
            added_at: 0,
            added_price,
            owned_count: 0,
        }
    }

    fn known(amount: f64, ratio: Option<f64>) -> WatchlistChange {
        WatchlistChange::Known { amount, ratio }
    }

    fn unknown(reason: &str) -> WatchlistChange {
        let reason = reason.to_owned();
        WatchlistChange::Unknown { reason }
    }

    #[test]
    fn a_price_in_the_same_scope_gives_the_amount_and_ratio_moved() {
        let change = |price| {
            let entry = entry(Some(price), added(20.0, "steam"));
            watchlist_change(&entry, "USD", "steam")
        };
        assert_eq!(change(25.0), known(5.0, Some(0.25)));
        assert_eq!(change(15.0), known(-5.0, Some(-0.25)));
    }

    #[test]
    fn a_zero_added_price_has_an_amount_but_no_ratio() {
        let entry = entry(Some(3.0), added(0.0, "steam"));
        assert_eq!(watchlist_change(&entry, "USD", "steam"), known(3.0, None));
    }

    #[test]
    fn a_missing_price_is_unknown_with_the_reason() {
        assert_eq!(
            watchlist_change(&entry(Some(25.0), None), "USD", "steam"),
            unknown("No price was recorded when this item was added.")
        );
        assert_eq!(
            watchlist_change(&entry(None, added(20.0, "steam")), "USD", "steam"),
            unknown("The price feed has no current price to compare.")
        );
    }

    #[test]
    fn a_price_taken_in_another_scope_does_not_compare() {
        let entry = entry(Some(25.0), added(20.0, "steam"));
        let elsewhere = unknown(
            "Added while pricing in USD on Steam Market (24h average). Switch back to see the change.",
        );
        assert_eq!(watchlist_change(&entry, "EUR", "steam"), elsewhere);
        assert_eq!(watchlist_change(&entry, "USD", "skinport"), elsewhere);
    }

    #[test]
    fn a_marketplace_this_build_does_not_know_shows_as_sent() {
        let entry = entry(Some(25.0), added(20.0, "gone"));
        assert_eq!(
            watchlist_change(&entry, "USD", "steam"),
            unknown("Added while pricing in USD on gone. Switch back to see the change.")
        );
    }
}
