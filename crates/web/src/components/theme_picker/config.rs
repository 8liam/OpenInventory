/// Tilt of an idle grenade and of the chosen one, in degrees.
pub const ANGLE_IDLE: f64 = 12.0;
pub const ANGLE_CHOSEN: f64 = 8.0;

pub const GRID_CLASS: &str = "grid grid-cols-2 gap-3 @xl:grid-cols-3 @3xl:grid-cols-5";
pub const CELL_CLASS: &str = "group relative flex flex-col items-center overflow-hidden rounded-lg border bg-card text-center transition-colors hover:bg-muted";
pub const CELL_ON_CLASS: &str = "border-accent-ink outline outline-1 outline-accent-ink";
pub const STAGE_CLASS: &str = "relative flex h-[124px] w-full items-center justify-center pt-3";
pub const BURST_CLASS: &str = "pointer-events-none absolute left-1/2 top-1/2 size-[132px] -translate-x-1/2 -translate-y-1/2 opacity-0 transition-opacity duration-300";
pub const BURST_ON_CLASS: &str = "opacity-100";
pub const NADE_CLASS: &str =
    "relative z-10 h-[100px] w-auto transition-transform duration-200 group-hover:-translate-y-1";
pub const NADE_ON_CLASS: &str = "-translate-y-2 -rotate-3 group-hover:-translate-y-2";
pub const NAME_CLASS: &str = "w-full truncate px-2 pb-3 text-xs font-medium text-muted-foreground";
pub const NAME_ON_CLASS: &str = "font-semibold text-foreground";
