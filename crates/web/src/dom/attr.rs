//! Attribute values written the way React writes them.

/// An ARIA state as React renders a boolean: the words "true" and "false". A bare `bool` would
/// become an empty attribute, or none at all.
pub fn aria(state: bool) -> &'static str {
    if state { "true" } else { "false" }
}

/// A CSS length; React adds the same unit to bare numbers in `style`.
pub fn px(value: f64) -> String {
    format!("{value}px")
}

pub fn percent(value: f64) -> String {
    format!("{value}%")
}

#[cfg(test)]
mod tests {
    use super::{percent, px};

    #[test]
    fn whole_numbers_have_no_decimals_and_fractions_keep_theirs() {
        assert_eq!(px(280.0), "280px");
        assert_eq!(px(12.5), "12.5px");
        assert_eq!(percent(100.0 / 3.0), "33.333333333333336%");
    }
}
