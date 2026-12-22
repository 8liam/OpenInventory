use super::config::{GAP, MIN_CARD_WIDTH, PADDING};

/// How many cards fit across `width` px, never fewer than one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few dozen at most, and at least one"
)]
pub fn columns_for(width: f64) -> usize {
    let cards = (width - PADDING * 2.0 + GAP) / (MIN_CARD_WIDTH + GAP);
    cards.floor().max(1.0) as usize
}

#[cfg(test)]
mod tests {
    use super::columns_for;

    #[test]
    fn as_many_cards_as_the_width_allows() {
        assert_eq!(columns_for(1168.0), 6);
        assert_eq!(columns_for(358.0), 2);
    }

    #[test]
    fn never_fewer_than_one_column() {
        assert_eq!(columns_for(0.0), 1);
        assert_eq!(columns_for(120.0), 1);
    }
}
