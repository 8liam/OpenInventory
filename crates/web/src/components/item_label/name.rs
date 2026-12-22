use super::config::NAME_SEPARATOR;

/// "AK-47 | Redline" becomes "AK-47" and "Redline"; a name without a skin has no weapon.
pub fn split_item_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(NAME_SEPARATOR) {
        Some((weapon, skin)) => (Some(weapon), skin),
        None => (None, name),
    }
}

#[cfg(test)]
mod tests {
    use super::split_item_name;

    #[test]
    fn splits_weapon_and_skin_at_the_first_separator() {
        assert_eq!(
            split_item_name("AK-47 | Redline"),
            (Some("AK-47"), "Redline")
        );
        assert_eq!(split_item_name("A | B | C"), (Some("A"), "B | C"));
    }

    #[test]
    fn a_name_without_a_skin_has_no_weapon() {
        assert_eq!(
            split_item_name("Dreams & Nightmares Case"),
            (None, "Dreams & Nightmares Case")
        );
    }
}
