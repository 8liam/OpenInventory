use oi_core::utils::plural_types::PluralForms;

pub const ROW_HEIGHT: f64 = 40.0;
pub const OVERSCAN: usize = 12;
pub const EMPTY_LABEL: &str = "No rows";
/// Pluralised row count in the footer.
pub const ROW_COUNT: PluralForms = PluralForms {
    one: "row",
    other: "rows",
};
/// Checkbox column in px; touch screens get a 44px hit area instead of the 16px box.
pub const SELECTION_COLUMN_WIDTH: f64 = 28.0;
pub const TOUCH_SELECTION_COLUMN_WIDTH: f64 = 44.0;
pub const TOUCH_QUERY: &str = "(pointer: coarse), (max-width: 639px)";
/// Gap between columns, so two right-aligned headers never run together.
pub const COLUMN_GAP: f64 = 12.0;
/// Rows and the header inset their cells by this much on each side (px).
pub const EDGE_PADDING: f64 = 16.0;
/// Both edges' padding, which the fitted columns can't use.
pub const HORIZONTAL_PADDING: f64 = EDGE_PADDING * 2.0;
pub const SORT_ICON_SIZE: u32 = 12;
pub const SELECT_ALL_LABEL: &str = "Select all rows";
pub const SELECT_ROW_LABEL: &str = "Select row";
/// Carries the row's index, for moving focus to it.
pub const ROW_INDEX_ATTRIBUTE: &str = "data-row-index";
/// The header is the grid's first row, and rows are counted from one.
pub const FIRST_BODY_ROW: usize = 2;

pub const KEY_NEXT: &str = "ArrowDown";
pub const KEY_PREVIOUS: &str = "ArrowUp";
pub const KEY_PAGE_DOWN: &str = "PageDown";
pub const KEY_PAGE_UP: &str = "PageUp";
pub const KEY_FIRST: &str = "Home";
pub const KEY_LAST: &str = "End";
pub const KEY_ACTIVATE: [&str; 2] = ["Enter", " "];

/// The table never squeezes below this height; on a short window the page scrolls instead.
/// Shared with the card grid, which sits in the same spot.
pub const FRAME_CLASS: &str = "flex min-h-72 flex-1 flex-col rounded-lg border bg-card";
/// A stable gutter keeps the rows' width (and so the chosen layout) the same with or without a
/// scrollbar.
pub const SCROLL_CLASS: &str = "min-h-0 flex-1 overflow-auto [scrollbar-gutter:stable]";
pub const SKELETON_SCROLL_CLASS: &str = "min-h-0 flex-1 overflow-hidden [scrollbar-gutter:stable]";
pub const HEADER_CLASS: &str =
    "grid shrink-0 border-b border-border-strong text-[11px] text-muted-foreground";
pub const ROW_CLASS: &str =
    "absolute inset-x-0 grid items-center border-b px-4 focus-visible:outline-offset-[-2px]";
pub const ROW_CLICKABLE_CLASS: &str = "cursor-pointer hover:bg-muted";
/// Selected: a lime tint, an ink tick down the left and a ticked box. Reads without colour.
pub const ROW_CHECKED_CLASS: &str =
    "bg-accent/12 shadow-[inset_2px_0_0_var(--accent-ink)] hover:bg-accent/15";
pub const CELL_CLASS: &str = "truncate";
pub const NUMERIC_CELL_CLASS: &str = "text-right font-mono text-xs tabular-nums";
pub const CHECKBOX_CLASS: &str = "flex h-9 items-center";
/// The label around the checkbox is the hit area: 44px tall, the column's full width.
pub const TOUCH_CHECKBOX_CLASS: &str = "flex h-11 w-full items-center";
pub const CHECKBOX_INPUT_CLASS: &str = "size-4 accent-accent-ink";
pub const SORT_SELECT_CLASS: &str = "w-full max-w-48";
pub const SORT_BUTTON_CLASS: &str = "flex h-9 w-full items-center gap-1 hover:text-foreground";
pub const PLAIN_HEADER_CLASS: &str = "flex h-9 w-full items-center";
pub const RIGHT_ALIGNED_CLASS: &str = "justify-end";
pub const EMPTY_CLASS: &str = "p-6 text-muted-foreground";
pub const FOOTER_CLASS: &str = "shrink-0 border-t px-4 py-1.5 text-xs text-muted-foreground";

pub const SKELETON_HEADER_CLASS: &str = "flex h-9 items-center";
pub const SKELETON_ROW_CLASS: &str = "grid items-center border-b px-4";
pub const SKELETON_CELL_CLASS: &str = "min-w-0";
pub const SKELETON_NUMERIC_CELL_CLASS: &str = "flex justify-end";
pub const SKELETON_CHECKBOX_CLASS: &str = "size-4 rounded-sm";
pub const SKELETON_FOOTER_CLASS: &str = "shrink-0 border-t px-4 py-1.5";
pub const SKELETON_COUNT_CLASS: &str = "h-4 w-16";
