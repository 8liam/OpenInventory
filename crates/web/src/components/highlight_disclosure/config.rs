/// Panel width in px, narrowed to fit the viewport on phones.
pub const WIDTH: f64 = 288.0;
pub const VIEWPORT_MARGIN: f64 = 8.0;
pub const GAP: f64 = 6.0;
/// Below this much room under the trigger (px), the panel opens upwards when there is more above.
pub const MIN_ROOM_BELOW: f64 = 220.0;
/// The panel stays inside this element's box (the page content), so on phones it never covers
/// the header or the bottom navigation.
pub const BOUNDS_SELECTOR: &str = "main";
pub const KEY_CLOSE: &str = "Escape";
pub const KEY_TAB: &str = "Tab";
/// What the panel can move focus between, in order; the panel itself comes first.
pub const FOCUSABLE_SELECTOR: &str =
    "button, [href], input, select, textarea, [tabindex]:not([tabindex='-1'])";
pub const ICON_SIZE: u32 = 12;
pub const CLOSE_ICON_SIZE: u32 = 14;
/// Digits shown for the exact float in the panel; the table rounds to four.
pub const FLOAT_DIGITS: u8 = 9;

pub const CLOSE: &str = "Close highlights";
pub const REASONS_HEADING: &str = "Why it stands out";
pub const SEED: &str = "Pattern seed";
pub const FLOAT: &str = "Float";
pub const STICKERS: &str = "Stickers";
pub const CHARMS: &str = "Charms";
/// The row already says what kind of attachment each list holds, so the name's prefix is dropped.
pub const STICKER_PREFIX: &str = "Sticker | ";
pub const CHARM_PREFIX: &str = "Charm | ";
pub const LIST_SEPARATOR: &str = ", ";

/// Starts with the badge's visible text (e.g. "T2"), so the spoken name matches what's shown.
pub fn trigger_label(
    visible_tier: Option<&str>,
    name: &str,
    count: usize,
    show_count: bool,
) -> String {
    let mut visible = visible_tier.unwrap_or_default().to_owned();
    if show_count && count > 0 {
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

/// Touch screens and phones (the table's touch rule) get a 36px button, and an invisible
/// overhang stretches its tap area to 44px without growing the row; desktop stays compact.
pub const TRIGGER_CLASS: &str = "relative inline-flex shrink-0 items-center justify-center gap-1 rounded-md p-0.5 text-muted-foreground outline-offset-1 hover:bg-muted aria-expanded:bg-muted max-sm:min-h-9 max-sm:min-w-9 pointer-coarse:min-h-9 pointer-coarse:min-w-9 max-sm:before:absolute max-sm:before:-inset-1 pointer-coarse:before:absolute pointer-coarse:before:-inset-1 max-sm:before:content-[''] pointer-coarse:before:content-['']";
pub const MARKER_CLASS: &str = "m-0.5";
pub const COUNT_CLASS: &str = "tabular inline-flex items-center gap-0.5 rounded bg-foreground/[0.07] px-1.5 py-px text-[11px] leading-4 text-foreground/80";
pub const PANEL_CLASS: &str = "fixed z-50 flex flex-col gap-2 overflow-y-auto rounded-md border bg-card p-3 text-xs text-foreground border-border-strong outline-none";
pub const CLOSE_CLASS: &str = "-mr-1 -mt-1 flex size-7 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground max-sm:size-9 pointer-coarse:size-9";
pub const HEAD_CLASS: &str = "flex items-start justify-between gap-2";
pub const TITLE_BLOCK_CLASS: &str = "min-w-0";
pub const TITLE_CLASS: &str = "text-sm font-medium";
pub const TIER_CLASS: &str = "mt-0.5 text-muted-foreground";
pub const REASONS_HEADING_CLASS: &str = "font-medium text-muted-foreground";
pub const REASONS_CLASS: &str = "mt-1 flex flex-col gap-1";
pub const REASON_CLASS: &str = "flex items-center gap-1.5";
pub const REASON_ICON_CLASS: &str = "shrink-0 text-muted-foreground";
pub const DETAILS_CLASS: &str = "grid grid-cols-[auto_1fr] gap-x-3 gap-y-1";
pub const TERM_CLASS: &str = "text-muted-foreground";
pub const NUMBER_CLASS: &str = "tabular";
pub const ATTACHMENT_CLASS: &str = "contents";

#[cfg(test)]
mod tests {
    use super::trigger_label;

    #[test]
    fn the_label_starts_with_what_the_button_shows() {
        let label = |tier, count, show| trigger_label(tier, "AK-47", count, show);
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
