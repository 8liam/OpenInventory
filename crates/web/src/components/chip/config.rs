use super::ChipTone;

pub const ICON_SIZE: u32 = 11;
pub const REMOVE_ICON_SIZE: u32 = 10;

pub const BASE_CLASS: &str = "inline-flex min-w-0 items-center gap-1 rounded-sm border px-1.5 py-px font-mono text-[10.5px] leading-4 tabular-nums";
pub const TEXT_CLASS: &str = "truncate";
pub const ICON_CLASS: &str = "shrink-0";
/// Clickable chips keep their small look but get a 24px-tall hit area.
pub const INTERACTIVE_CLASS: &str = "relative cursor-pointer transition-colors before:absolute before:inset-x-0 before:-inset-y-1 before:content-[''] hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent-ink";
pub const REMOVE_BUTTON_CLASS: &str = "relative -mr-1 ml-0.5 grid size-4 shrink-0 place-items-center rounded-sm opacity-70 before:absolute before:-inset-1 before:content-[''] hover:bg-foreground/15 hover:opacity-100 focus-visible:outline-2 focus-visible:outline-accent-ink disabled:opacity-40";

/// Content labels: hairline outlines in greys. Colour only where it is a status.
pub const fn tone_class(tone: ChipTone) -> &'static str {
    match tone {
        ChipTone::Neutral => "border-border-strong text-muted-foreground",
        ChipTone::Accent => "border-control text-foreground",
        ChipTone::Success => "border-success/50 text-success",
        ChipTone::Warning => "border-warning/60 text-warning",
    }
}
