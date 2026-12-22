pub const IMAGE_SIZE: u32 = 96;
pub const EARLIER_IMAGE_SIZE: u32 = 36;
/// The GC reports offer prices in US cents.
pub const PRICE_CURRENCY: &str = "USD";
pub const CENTS_PER_UNIT: f64 = 100.0;
pub const ICON_SIZE: u32 = 11;
pub const ICON_STROKE: f64 = 2.5;
pub const META_SEPARATOR: &str = " · ";

pub const CARD_CLASS: &str = "relative flex flex-wrap items-center justify-between gap-4 rounded-md border border-control bg-card p-4";
pub const RARITY_CLASS: &str = "absolute inset-y-3 left-0 w-0.5";
pub const WEAPON_CLASS: &str =
    "text-[10.5px] font-medium uppercase tracking-[0.08em] text-muted-foreground";
pub const SKIN_CLASS: &str = "text-base font-semibold leading-tight";
pub const META_CLASS: &str = "mt-1 font-mono text-[11px] tabular-nums text-muted-foreground";
pub const FACTS_CLASS: &str = "grid grid-cols-[auto_auto] gap-x-6 gap-y-1 text-[13px]";
pub const FACT_LABEL_CLASS: &str = "text-muted-foreground";
pub const FACT_VALUE_CLASS: &str = "text-right font-mono text-xs tabular-nums";
pub const EDGE_CLASS: &str = "inline-flex items-center justify-end gap-0.5";
pub const GAIN_CLASS: &str = "text-success";
pub const LOSS_CLASS: &str = "text-destructive";
pub const FINAL_CLASS: &str = "rounded-sm border border-border-strong px-1.5 font-mono text-[10px] leading-5 text-muted-foreground";
pub const EARLIER_TITLE_CLASS: &str = "kicker";
pub const EARLIER_ROW_CLASS: &str =
    "flex items-center justify-between gap-3 border-b py-1.5 text-sm";
pub const EARLIER_PRICE_CLASS: &str =
    "shrink-0 font-mono text-xs tabular-nums text-muted-foreground";
