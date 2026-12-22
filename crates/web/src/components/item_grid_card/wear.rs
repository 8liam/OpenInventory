/// "Point Disarray (Minimal Wear)" becomes the bare skin and its wear, so the wear can be its own
/// label. A name that is nothing but its wear is left whole.
pub fn split_wear<'a>(skin: &'a str, wear_name: Option<&'a str>) -> (&'a str, Option<&'a str>) {
    let bare = wear_name.and_then(|wear| {
        let bare = skin.strip_suffix(')')?.strip_suffix(wear)?;
        bare.strip_suffix(" (").filter(|bare| !bare.is_empty())
    });
    bare.map_or((skin, None), |bare| (bare, wear_name))
}

#[cfg(test)]
mod tests {
    use super::split_wear;

    const FULL: &str = "Point Disarray (Minimal Wear)";
    const WEAR: Option<&str> = Some("Minimal Wear");

    #[test]
    fn the_trailing_wear_moves_out_of_the_name() {
        assert_eq!(split_wear(FULL, WEAR), ("Point Disarray", WEAR));
    }

    #[test]
    fn a_name_without_that_wear_is_left_alone() {
        assert_eq!(split_wear(FULL, None), (FULL, None));
        assert_eq!(split_wear("Point Disarray", WEAR), ("Point Disarray", None));
        assert_eq!(
            split_wear(" (Minimal Wear)", WEAR),
            (" (Minimal Wear)", None)
        );
    }
}
