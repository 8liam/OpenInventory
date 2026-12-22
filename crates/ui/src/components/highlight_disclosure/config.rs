use gpui::{Pixels, px};

pub const WIDTH: Pixels = px(288.0);
pub const WINDOW_MARGIN: Pixels = px(8.0);
/// Between the button and the panel.
pub const GAP: Pixels = px(6.0);
/// With the selects, above the page.
pub const PRIORITY: usize = 1;
pub const MARKER_SIZE: f32 = 13.0;
pub const REASON_ICON_SIZE: f32 = 12.0;
pub const CLOSE_ICON_SIZE: f32 = 14.0;
pub const CLOSE_SIDE: Pixels = px(28.0);
/// The button in a narrow window, where a finger may press it.
pub const NARROW_SIDE: Pixels = px(36.0);
pub const COUNT_SHARE: f32 = 0.07;
pub const COUNT_TEXT_SHARE: f32 = 0.8;
/// Digits of the exact float; the table rounds to four.
pub const FLOAT_DIGITS: usize = 9;

pub const CLOSE: &str = "Close highlights";
pub const REASONS_HEADING: &str = "Why it stands out";
pub const SEED: &str = "Pattern seed";
pub const FLOAT: &str = "Float";
pub const STICKERS: &str = "Stickers";
pub const CHARMS: &str = "Charms";
/// The line already says what kind of attachment it lists, so the names drop it.
pub const STICKER_PREFIX: &str = "Sticker | ";
pub const CHARM_PREFIX: &str = "Charm | ";

/// Starts with what the button shows, "T2" for example, so that the name fits what is seen.
pub fn trigger_label(tier: Option<&str>, name: &str, count: usize, shows_count: bool) -> String {
    let mut visible = tier.unwrap_or_default().to_owned();
    if shows_count && count > 0 {
        visible.push_str(&format!("+{count}"));
    }
    let subject = if visible.is_empty() {
        "Highlights".to_owned()
    } else {
        format!("{visible} highlights")
    };
    let reasons = if count == 1 { "reason" } else { "reasons" };
    format!("{subject} for {name}: {count} {reasons}")
}

#[cfg(test)]
mod tests {
    use super::trigger_label;

    #[test]
    fn the_label_starts_with_what_the_button_shows() {
        let label = |tier, count, shows| trigger_label(tier, "AK-47", count, shows);
        assert_eq!(
            label(Some("T1"), 2, false),
            "T1 highlights for AK-47: 2 reasons"
        );
        assert_eq!(
            label(Some("T2"), 1, true),
            "T2+1 highlights for AK-47: 1 reason"
        );
        assert_eq!(label(None, 1, true), "+1 highlights for AK-47: 1 reason");
        assert_eq!(label(None, 1, false), "Highlights for AK-47: 1 reason");
    }
}
