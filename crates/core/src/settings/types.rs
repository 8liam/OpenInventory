use serde::{Deserialize, Serialize};

use super::config::{
    Currency, DEFAULT_CURRENCY, DEFAULT_FLOAT_THRESHOLD, DEFAULT_MARKETPLACE, FloatThresholdId,
    Marketplace,
};
use crate::items::item_sort_config::{DEFAULT_ITEM_SORT, ItemSortId};
use crate::theme::{ColorScheme, PaletteId};

/// Every local preference, in the order it is stored. Read stored text with
/// [`parse_stored_settings`](super::parse::parse_stored_settings), which repairs old shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub currency: Currency,
    pub marketplace: Marketplace,
    pub color_scheme: ColorScheme,
    pub palette: PaletteId,
    pub default_sort: ItemSortId,
    pub float_threshold: FloatThresholdId,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            currency: DEFAULT_CURRENCY,
            marketplace: DEFAULT_MARKETPLACE,
            color_scheme: ColorScheme::default(),
            palette: PaletteId::default(),
            default_sort: DEFAULT_ITEM_SORT,
            float_threshold: DEFAULT_FLOAT_THRESHOLD,
        }
    }
}

impl Settings {
    /// Query-string fragment that tells the API which currency and marketplace to price in.
    pub fn price_query(&self) -> String {
        format!(
            "currency={}&marketplace={}",
            self.currency, self.marketplace
        )
    }
}
