use super::config::{GAP, MIN_CARD_WIDTH, PADDING};

/// How many cards fit across `width` px, never fewer than one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few dozen at most, and at least one"
)]
pub fn columns_for(width: f32) -> usize {
    let cards = (width - PADDING * 2.0 + GAP) / (MIN_CARD_WIDTH + GAP);
    cards.floor().max(1.0) as usize
}

/// How wide a card is when `columns` of them share `width` px.
#[expect(clippy::cast_precision_loss, reason = "a few dozen at most")]
pub fn card_width(width: f32, columns: usize) -> f32 {
    let columns = columns as f32;
    (width - PADDING * 2.0 - GAP * (columns - 1.0)) / columns
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_cards_fill_the_width() {
        assert_eq!(card_width(358.0, 2), 161.0);
        assert_eq!(card_width(1156.0, 6), 178.666_67);
    }
}
