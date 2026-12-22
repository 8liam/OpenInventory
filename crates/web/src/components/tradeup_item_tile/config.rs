/// The responsive grid the tiles sit in.
pub const GRID_CLASS: &str = "grid grid-cols-[repeat(auto-fill,minmax(min(100%,8rem),1fr))] gap-2 lg:grid-cols-[repeat(auto-fill,minmax(11rem,1fr))]";
pub const TILE_CLASS: &str =
    "relative min-w-0 overflow-hidden rounded-md border border-control bg-card";
/// Rarity is a 2px key down the left edge, as on the spec sheet's outcome card.
pub const RARITY_CLASS: &str = "absolute left-0 top-3 h-14 w-0.5";
pub const GAIN_CLASS: &str = "inline-flex items-center gap-0.5 font-mono text-success";
pub const LOSS_CLASS: &str = "inline-flex items-center gap-0.5 font-mono text-destructive";
pub const ICON_SIZE: u32 = 11;
pub const ICON_STROKE: f64 = 2.5;
pub const PERCENT_SCALE: f64 = 100.0;

pub fn quantity(count: u32) -> String {
    format!("×{count}")
}
