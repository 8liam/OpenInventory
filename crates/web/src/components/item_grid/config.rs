use oi_core::utils::plural_types::PluralForms;

/// Cards share the row evenly, so this is the narrowest a card may get before a column is dropped.
pub const MIN_CARD_WIDTH: f64 = 160.0;
pub const GAP: f64 = 12.0;
pub const PADDING: f64 = 12.0;
/// Room kept for the focus outline between a card and the edge of the scroll area.
pub const FOCUS_INSET: f64 = 6.0;
/// Only a first guess for rows not yet on screen; each row is measured and takes the height of its
/// tallest card, so a card is only as tall as what it holds.
pub const CARD_HEIGHT_WITH_LOCATION: f64 = 270.0;
pub const CARD_HEIGHT_WITHOUT_LOCATION: f64 = 250.0;
pub const OVERSCAN: usize = 3;
pub const SELECT_ALL_LABEL: &str = "Select all items";
pub const SELECT_ALL_TEXT: &str = "Select all";
pub const EMPTY_LABEL: &str = "No items";
pub const COUNT: PluralForms = PluralForms {
    one: "item",
    other: "items",
};

pub const MIN_HEIGHT_CLASS: &str = "min-h-[23rem]";
pub const HEADER_CLASS: &str = "flex h-11 shrink-0 items-center justify-between gap-3 border-b px-4 text-xs text-muted-foreground";
pub const SELECT_ALL_CLASS: &str = "flex items-center gap-2";
pub const CHECKBOX_CLASS: &str = "size-4 accent-accent-ink";
pub const SORT_CLASS: &str = "w-48";
pub const SCROLL_CLASS: &str = "min-h-0 flex-1 overflow-auto";
pub const EMPTY_CLASS: &str = "p-6 text-muted-foreground";
pub const ROW_CLASS: &str = "absolute inset-x-0 top-0 grid";
pub const FOOTER_CLASS: &str = "shrink-0 border-t px-4 py-1.5 text-xs text-muted-foreground";

pub const KEY_LEFT: &str = "ArrowLeft";
pub const KEY_RIGHT: &str = "ArrowRight";
pub const KEY_UP: &str = "ArrowUp";
pub const KEY_DOWN: &str = "ArrowDown";
