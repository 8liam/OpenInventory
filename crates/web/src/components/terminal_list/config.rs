use std::time::Duration;

pub const IMAGE_SIZE: u32 = 48;
pub const DAY_MS: i64 = 86_400_000;
pub const HOUR_MS: i64 = 3_600_000;
/// How often the expiry countdowns are recomputed.
pub const TICK: Duration = Duration::from_secs(60);

pub const ROOT_CLASS: &str = "flex flex-col gap-4";
pub const ACTIVE_LIST_CLASS: &str = "flex flex-col divide-y";
pub const ACTIVE_ITEM_CLASS: &str = "flex flex-col gap-3 py-4 first:pt-0 last:pb-0";
pub const ACTIVE_HEAD_CLASS: &str = "flex flex-wrap items-center justify-between gap-2";
/// An active Terminal is live: the accent dot, beside a mono countdown.
pub const EXPIRY_CLASS: &str =
    "inline-flex items-center gap-2 font-mono text-[11px] tabular-nums text-muted-foreground";
pub const SEALED_LIST_CLASS: &str = "flex flex-col divide-y";
pub const SEALED_ITEM_CLASS: &str =
    "flex flex-wrap items-center justify-between gap-2 py-2.5 first:pt-0 last:pb-0";
pub const IN_STORAGE_CLASS: &str = "text-xs text-muted-foreground";
