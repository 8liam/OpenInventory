use super::format::format_integer;
use super::plural_types::PluralForms;

/// The form of `forms` that fits `count`: "item" for 1, "items" for 0 or 2+.
pub const fn pluralize(count: usize, forms: PluralForms) -> &'static str {
    if count == 1 { forms.one } else { forms.other }
}

/// A grouped count with its noun, e.g. "1 item" or "1,204 items".
pub fn format_count(count: usize, forms: PluralForms) -> String {
    format!(
        "{} {}",
        format_integer(count as f64),
        pluralize(count, forms)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: PluralForms = PluralForms {
        one: "row",
        other: "rows",
    };

    #[test]
    fn pluralize_picks_the_singular_only_for_exactly_one() {
        assert_eq!(pluralize(1, ROW), "row");
        assert_eq!(pluralize(0, ROW), "rows");
        assert_eq!(pluralize(2, ROW), "rows");
    }

    #[test]
    fn format_count_groups_the_number_and_keeps_the_noun_in_step() {
        assert_eq!(format_count(1, ROW), "1 row");
        assert_eq!(format_count(0, ROW), "0 rows");
        assert_eq!(format_count(1204, ROW), "1,204 rows");
    }
}
