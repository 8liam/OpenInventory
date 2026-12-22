/// Filter value meaning "no filter" for the account, location and type pickers.
pub const ALL_FILTER: &str = "all";

/// Account-filter values that pick every account with a label, e.g. `label:trade`.
pub const LABEL_FILTER_PREFIX: &str = "label:";

/// Below `sm` the controls sit in a two-column grid; from `sm` they flow in one wrapping row.
pub const CONTROLS_CLASS: &str =
    "grid w-full grid-cols-2 gap-2 sm:flex sm:w-auto sm:flex-wrap sm:items-center";
pub const SEARCH_CLASS: &str = "col-span-2 h-9 w-full rounded-md border border-input bg-card px-2.5 placeholder:text-muted-foreground focus-visible:border-accent-ink sm:h-8 sm:w-56";
/// Each picker takes one grid cell on phones and a fixed width from `sm`.
pub const SELECT_CLASS: &str = "min-w-0 sm:w-48";
/// The account filter only shows in the all-accounts view, where it gets a full row on phones.
pub const ACCOUNT_SELECT_CLASS: &str = "col-span-2 min-w-0 sm:col-span-1 sm:w-48";
pub const TOGGLES_CLASS: &str = "col-span-2 flex items-center gap-2";
pub const HIGHLIGHTS_TOGGLE_CLASS: &str = "gap-1.5 px-2.5 text-xs max-sm:h-9 aria-pressed:border-accent-strong/60 aria-pressed:bg-accent/15 aria-pressed:text-foreground";
pub const ICON_SIZE: u32 = 14;
/// With every account in view the location list also names each owner, so it opens wider.
pub const LOCATION_LIST_MIN_WIDTH: u32 = 264;
