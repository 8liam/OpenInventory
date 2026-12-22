//! Counted nouns in the copy.

use crate::utils::format::format_integer;

pub(super) struct PluralForms {
    pub one: &'static str,
    pub other: &'static str,
}

pub(super) const OPENING_NOUN: PluralForms = PluralForms {
    one: "opening",
    other: "openings",
};

/// A grouped count with its noun, e.g. "1 item" or "1,204 items".
pub(super) fn format_count(count: usize, forms: &PluralForms) -> String {
    let noun = if count == 1 { forms.one } else { forms.other };
    format!("{} {noun}", format_integer(count as f64))
}
