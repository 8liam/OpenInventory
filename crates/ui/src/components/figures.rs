use oi_core::utils::format::{format_integer, format_money};

/// What the numbers of a chart's slices are.
#[derive(Clone, Copy, Debug)]
pub enum Figures<'a> {
    /// In this currency.
    Money(&'a str),
    /// How many there are of something.
    Count,
}

impl Figures<'_> {
    pub fn format(self, value: f64) -> String {
        match self {
            Self::Money(currency) => format_money(value, currency),
            Self::Count => format_integer(value),
        }
    }
}
