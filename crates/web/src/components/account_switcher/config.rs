pub const ADD_ICON_SIZE: u32 = 16;
/// Not a real account: choosing it opens the add-account dialog instead of switching.
pub const ADD_OPTION_ID: &str = "__add-account__";
pub const ROOT_CLASS: &str = "min-w-0";
pub const ROW_CLASS: &str = "flex items-center justify-between gap-2";
pub const NAME_CLASS: &str = "flex min-w-0 items-center gap-2 font-semibold";
pub const HINT_CLASS: &str = "mt-0.5 truncate pl-4 text-xs text-muted-foreground";
/// Wide enough for a long persona name, its SteamID tail and its status line.
pub const LIST_MIN_WIDTH: f64 = 272.0;
/// At least 36px square, so the add button is an easy touch target.
pub const ADD_BUTTON_CLASS: &str = "flex size-9 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground";
