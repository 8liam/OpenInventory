pub const SLOT_THUMB_SIZE: u32 = 40;
/// Widest a slot may grow, so the visual scales with the slot count instead of filling the panel.
const SLOT_MAX_WIDTH_REM: u32 = 7;

/// The funnel under the slots: one line from each slot's foot to the outcome below.
pub mod funnel {
    pub const WIDTH: f64 = 1000.0;
    pub const HEIGHT: f64 = 56.0;
    /// How far from the middle the outermost lines may end.
    pub const APEX_HALF_WIDTH: f64 = 40.0;
}

pub const VISUAL_CLASS: &str = "w-full";
pub const SLOTS_CLASS: &str = "grid grid-cols-5 gap-1.5 sm:grid-cols-(--slot-cols)";
pub const SLOT_CLASS: &str = "relative flex aspect-[3/4] w-full min-w-0 flex-col justify-end rounded-sm p-1 text-left text-[10px] leading-tight";
pub const SLOT_FILLED_CLASS: &str =
    "border border-control bg-card transition-colors hover:bg-muted";
pub const SLOT_EMPTY_CLASS: &str = "border border-dashed border-control";
pub const SLOT_NUMBER_CLASS: &str =
    "absolute left-1 top-1 font-mono text-[9px] text-muted-foreground";
pub const SLOT_RARITY_CLASS: &str = "absolute inset-x-1 top-[18px] h-0.5";
pub const SLOT_THUMB_CLASS: &str = "mx-auto mb-auto mt-5 border-0";
pub const SLOT_FLOAT_CLASS: &str = "font-mono tabular-nums";
pub const SLOT_NAME_CLASS: &str = "w-full truncate text-muted-foreground";
pub const FUNNEL_CLASS: &str = "mb-3 block h-14 w-full";
pub const FUNNEL_LINE_CLASS: &str = "stroke-border-strong";
pub const FUNNEL_LINE_ON_CLASS: &str = "stroke-control";

pub const LIST_CLASS: &str = "flex flex-col overflow-y-auto max-h-80";
pub const ROW_CLASS: &str = "flex items-center gap-x-2 border-b px-2 hover:bg-muted lg:gap-x-3";
pub const ROW_SELECTED_CLASS: &str =
    "bg-accent/12 shadow-[inset_2px_0_0_var(--accent-ink)] hover:bg-accent/15";
pub const LABEL_CLASS: &str = "grid min-w-0 flex-1 cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-2 gap-y-1 py-1.5 lg:grid-cols-[auto_minmax(0,1fr)_4rem_7rem_5rem] lg:gap-x-3";
pub const LABEL_DISABLED_CLASS: &str = "cursor-not-allowed opacity-40";
pub const INSPECT_CLASS: &str = "flex w-6 shrink-0";
pub const DETAIL_CLASS: &str = "col-start-2 row-start-2 flex min-w-0 flex-wrap gap-x-2 text-xs text-muted-foreground lg:contents";
pub const LOCATION_CLASS: &str = "min-w-0 break-words lg:truncate lg:text-right";
pub const PRICE_CLASS: &str =
    "tabular col-start-3 row-span-2 shrink-0 text-right lg:col-auto lg:row-span-1";

/// "Inputs · 3/10".
pub fn panel_title(title: &str, selected: usize, input_count: usize) -> String {
    format!("{title} · {selected}/{input_count}")
}

/// A filled slot's name for the pointer and for assistive tech; the rarity is spelled out, not
/// just tinted.
pub fn slot_label(name: &str, rarity: Option<&str>, action: &str) -> String {
    match rarity.filter(|rarity| !rarity.is_empty()) {
        Some(rarity) => format!("{name} ({rarity}) · {action}"),
        None => format!("{name} · {action}"),
    }
}

/// Slot numbers print two digits, like a parts list.
pub fn slot_number(slot: usize) -> String {
    format!("{:02}", slot + 1)
}

/// The visual's widest size, and one column per slot.
pub fn visual_style(input_count: usize) -> String {
    let width = input_count * SLOT_MAX_WIDTH_REM as usize;
    format!("max-width: {width}rem; --slot-cols: repeat({input_count}, minmax(0, 1fr))")
}
