//! Attribute values written the way React writes them.

use oi_core::utils::js_number::to_js_string;

/// An ARIA state as React renders a boolean: the words "true" and "false". A bare `bool` would
/// become an empty attribute, or none at all.
pub fn aria(state: bool) -> &'static str {
    if state { "true" } else { "false" }
}

/// A number as JavaScript prints it: no "-0", exponents for the very small.
pub fn number(value: f64) -> String {
    to_js_string(value)
}

/// A CSS length; React adds the same unit to bare numbers in `style`.
pub fn px(value: f64) -> String {
    format!("{}px", number(value))
}

pub fn percent(value: f64) -> String {
    format!("{}%", number(value))
}

/// An item's rarity colour, made safe on the card. A colour that does not parse is used as it is;
/// the TypeScript threw, which took the page down with it.
pub fn data_color(hex: &str) -> String {
    oi_core::theme::data_color(hex).unwrap_or_else(|_| hex.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{percent, px};

    #[test]
    fn whole_numbers_have_no_decimals_and_fractions_keep_theirs() {
        assert_eq!(px(280.0), "280px");
        assert_eq!(px(12.5), "12.5px");
        assert_eq!(px(-0.0), "0px");
        assert_eq!(percent(100.0 / 3.0), "33.333333333333336%");
    }
}
