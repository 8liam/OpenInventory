/// The dark half of a split preview starts here.
pub const SPLIT_CLIP: &str = "inset(0 0 0 50%)";

/// Share of its colour a placeholder shape is filled with, in percent, so shapes read as text and
/// not as UI.
pub const FADE_TEXT: u32 = 55;
pub const FADE_MUTED: u32 = 22;
pub const FADE_TINT: u32 = 14;
pub const FADE_NAV_ICON: u32 = 60;
pub const FADE_NAV_LABEL: u32 = 32;
pub const FADE_NAV_LABEL_ACTIVE: u32 = 70;

/// Which rows of the mock-up's sidebar are drawn as the open page.
pub const NAV_ROWS: [bool; 4] = [false, true, false, false];
/// Item cards in the mock-up's grid; their count sets how many columns it shows.
pub const CARD_COUNT: usize = 3;

pub const ROOT_CLASS: &str = "relative aspect-[16/10] w-full overflow-hidden rounded-md";
pub const LAYER_CLASS: &str = "absolute inset-0";
pub const UI_CLASS: &str = "flex h-full w-full overflow-hidden rounded-md border";
pub const SIDEBAR_CLASS: &str = "flex w-[24%] shrink-0 flex-col gap-1 border-r p-1.5";
pub const LOGO_CLASS: &str = "mb-1 flex items-center gap-1";
pub const LOGO_MARK_CLASS: &str = "h-2.5 w-1.5 shrink-0 rounded-[2px]";
pub const LOGO_NAME_CLASS: &str = "h-1.5 w-8 rounded-full";
pub const NAV_ITEM_CLASS: &str = "flex h-3.5 items-center gap-1 rounded px-1";
pub const NAV_ICON_CLASS: &str = "size-1.5 shrink-0 rounded-sm";
pub const NAV_LABEL_CLASS: &str = "h-1 flex-1 rounded-full";
pub const ACCOUNT_CLASS: &str = "mt-auto flex items-center gap-1 border-t pt-1.5";
pub const ACCOUNT_DOT_CLASS: &str = "size-1.5 shrink-0 rounded-full";
pub const ACCOUNT_NAME_CLASS: &str = "h-1.5 flex-1 rounded-full";
pub const MAIN_CLASS: &str = "flex min-w-0 flex-1 flex-col gap-2 p-2.5";
pub const TITLE_CLASS: &str = "h-2.5 w-1/3 rounded-full";
pub const DESCRIPTION_CLASS: &str = "mt-1 h-1.5 w-1/2 rounded-full";
pub const TOOLBAR_CLASS: &str = "flex items-center gap-1.5";
pub const SEARCH_CLASS: &str = "flex h-4 flex-1 items-center gap-1 rounded border px-1";
pub const SEARCH_ICON_CLASS: &str = "size-1.5 rounded-full border";
pub const SEARCH_LINE_CLASS: &str = "h-1 w-1/3 rounded-full";
pub const FILTER_CLASS: &str = "h-4 w-[14%] rounded border";
pub const GRID_CLASS: &str = "grid min-h-0 flex-1 grid-cols-3 gap-1.5";
pub const CARD_CLASS: &str = "flex min-w-0 flex-col gap-1 rounded-md border p-1";
pub const THUMB_CLASS: &str = "min-h-0 flex-1 rounded-sm";
pub const WEAPON_LINE_CLASS: &str = "h-1 w-1/3 rounded-full";
pub const NAME_LINE_CLASS: &str = "h-1.5 w-3/4 rounded-full";
pub const PRICE_LINE_CLASS: &str = "h-2 w-1/2 rounded-full";
pub const CHIP_CLASS: &str = "h-2 w-2/5 rounded-sm";
